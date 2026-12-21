//! Run Haiku's native file panels and alerts without blocking the UI thread.
//! filepanel has no extension filter. Callers still validate the selected paths.
use super::*;
use crate::{FileDialog, MessageButtons, MessageDialog, MessageLevel};
use std::process::Command;

fn panel(dialog: FileDialog, kind: &str, many: bool, save: bool) -> Option<Vec<PathBuf>> {
    let mut cmd = Command::new("/boot/system/bin/filepanel");
    cmd.args(["--kind", kind]);
    if save {
        cmd.arg("--save");
        if let Some(name) = dialog.file_name {
            cmd.arg("--name").arg(name);
        }
    }
    if !many {
        cmd.arg("--single");
    }
    if let Some(dir) = dialog.starting_directory {
        cmd.arg("--directory").arg(dir);
    }
    if let Some(title) = dialog.title {
        cmd.arg("--title").arg(title);
    }
    let output = cmd.output().ok()?;
    if !output.status.success() {
        return None;
    }
    let paths: Vec<_> = std::str::from_utf8(&output.stdout)
        .ok()?
        .lines()
        .map(PathBuf::from)
        .collect();
    if paths.is_empty()
        || (!many && paths.len() != 1)
        || paths.iter().any(|path| !path.is_absolute())
    {
        return None;
    }
    Some(paths)
}

impl FilePickerDialogImpl for FileDialog {
    fn pick_file(self) -> Option<PathBuf> {
        panel(self, "f", false, false)?.pop()
    }
    fn pick_files(self) -> Option<Vec<PathBuf>> {
        panel(self, "f", true, false)
    }
}
impl FolderPickerDialogImpl for FileDialog {
    fn pick_folder(self) -> Option<PathBuf> {
        panel(self, "d", false, false)?.pop()
    }
    fn pick_folders(self) -> Option<Vec<PathBuf>> {
        panel(self, "d", true, false)
    }
}
impl FileSaveDialogImpl for FileDialog {
    fn save_file(self) -> Option<PathBuf> {
        panel(self, "f", false, true)?.pop()
    }
}
impl MessageDialogImpl for MessageDialog {
    fn show(self) -> MessageDialogResult {
        use MessageButtons as B;
        use MessageDialogResult as R;
        let mut command = Command::new("/boot/system/bin/alert");
        command.arg(match self.level {
            MessageLevel::Info => "--info",
            MessageLevel::Warning => "--warning",
            MessageLevel::Error => "--stop",
        });
        command.arg(format!(" {}\n\n{}", self.title, self.description));
        let choices = match self.buttons {
            B::Ok => vec![R::Ok],
            B::OkCancel => vec![R::Cancel, R::Ok],
            B::YesNo => vec![R::No, R::Yes],
            B::YesNoCancel => vec![R::Cancel, R::No, R::Yes],
            B::OkCustom(ok) => vec![R::Custom(ok)],
            B::OkCancelCustom(ok, cancel) => vec![R::Custom(cancel), R::Custom(ok)],
            B::YesNoCancelCustom(yes, no, cancel) => {
                vec![R::Custom(cancel), R::Custom(no), R::Custom(yes)]
            }
        };
        for choice in &choices {
            command.arg(match choice {
                R::Custom(label) => label.as_str(),
                R::Yes => "Yes",
                R::No => "No",
                R::Cancel => "Cancel",
                R::Ok => "OK",
            });
        }
        command
            .output()
            .ok()
            .and_then(|o| o.status.code())
            .and_then(|i| choices.get(i as usize).cloned())
            .unwrap_or_default()
    }
}

fn background<T: Send + Default + 'static>(
    f: impl FnOnce() -> T + Send + 'static,
) -> DialogFutureType<T> {
    let (tx, rx) = futures_channel::oneshot::channel();
    let _ = std::thread::Builder::new()
        .name("native panel".into())
        .spawn(move || {
            let _ = tx.send(f());
        });
    Box::pin(async move { rx.await.unwrap_or_default() })
}

fn handles(paths: Vec<PathBuf>) -> Vec<FileHandle> {
    paths.into_iter().map(FileHandle::from).collect()
}
impl AsyncFilePickerDialogImpl for FileDialog {
    fn pick_file_async(self) -> DialogFutureType<Option<FileHandle>> {
        background(move || self.pick_file().map(FileHandle::from))
    }
    fn pick_files_async(self) -> DialogFutureType<Option<Vec<FileHandle>>> {
        background(move || self.pick_files().map(handles))
    }
}
impl AsyncFolderPickerDialogImpl for FileDialog {
    fn pick_folder_async(self) -> DialogFutureType<Option<FileHandle>> {
        background(move || self.pick_folder().map(FileHandle::from))
    }
    fn pick_folders_async(self) -> DialogFutureType<Option<Vec<FileHandle>>> {
        background(move || self.pick_folders().map(handles))
    }
}
impl AsyncFileSaveDialogImpl for FileDialog {
    fn save_file_async(self) -> DialogFutureType<Option<FileHandle>> {
        background(move || self.save_file().map(FileHandle::from))
    }
}
impl AsyncMessageDialogImpl for MessageDialog {
    fn show_async(self) -> DialogFutureType<MessageDialogResult> {
        background(move || self.show())
    }
}
