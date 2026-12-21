//! The app's system services on air/OS: Open and Save panels (`BFilePanel`), the clipboard
//! (`BClipboard`: text, HTML, MathML, RTF, pictures), making WordCraft the preferred application
//! for Word documents (`BMimeType`) and printing (the print kit, `src/print.rs`).

use crate::{host, print};
use craft::platform::default_app::{DefaultApp, DefaultAppError};
use wordcraft_engine::cmd::paste::MAX_PASTE_BYTES;
use wordcraft_ui_egui::Services;

/// The application's signature (also in `WordCraft.rdef`).
pub const SIGNATURE: &str = "application/x-vnd.storytold-WordCraft";

/// The Word document types: WordCraft becomes their preferred application on first start where
/// none is set ([`claim_document_types`]), and for all of them through File › Options › Make
/// WordCraft the default.
const DOCUMENT_TYPES: &[&str] = &[
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.template",
    "application/vnd.ms-word.document.macroEnabled.12",
    "application/msword",
    "application/rtf",
    "text/rtf",
    "application/vnd.oasis.opendocument.text",
];

/// Makes WordCraft the preferred application of the Word document types that have none, so a
/// double-click in Tracker opens them (Tracker otherwise asks which program to use).
pub fn claim_document_types() {
    let claimed = host::claim_types(SIGNATURE, DOCUMENT_TYPES);
    if claimed > 0 {
        log::info!("preferred application for {claimed} document types that had none");
    }
}

fn clip_text(mime: &str) -> Option<String> {
    let bytes = host::clipboard_get(mime)?;
    if bytes.len() > MAX_PASTE_BYTES {
        return None;
    }
    let s = String::from_utf8_lossy(&bytes).trim_end_matches('\0').to_string();
    (!s.is_empty()).then_some(s)
}

/// The clipboard's plain text.
pub fn clipboard_text() -> Option<String> {
    clip_text("text/plain")
}

use craft::platform::clipboard::{BITMAP, ClipboardBackend, ClipboardError, ClipboardImage, Flavor, HTML, MATHML, TEXT};
pub struct NativeClipboard;

impl ClipboardBackend for NativeClipboard {
    fn write(&mut self, flavors: &[Flavor]) -> Result<usize, ClipboardError> {
        let text = |mime: &str| flavors.iter().find(|f| f.mime == mime).and_then(|f| std::str::from_utf8(&f.data).ok());
        for (i, f) in flavors.iter().enumerate() {
            if matches!(f.mime.as_ref(), TEXT | HTML | MATHML) && host::clipboard_set(text(TEXT).unwrap_or_default(), text(HTML), text(MATHML)) {
                return Ok(i);
            }
            if let Some(image) = f.rgba8_image() {
                use image::ImageEncoder;
                let mut png = Vec::new();
                image::codecs::png::PngEncoder::new(&mut png)
                    .write_image(&image.rgba, image.width, image.height, image::ExtendedColorType::Rgba8)
                    .map_err(|_| ClipboardError::Unavailable)?;
                if host::clipboard_set_picture("image/png", &png) {
                    return Ok(i);
                }
            } else if f.mime.starts_with("image/") && host::clipboard_set_picture(&f.mime, &f.data) {
                return Ok(i);
            }
        }
        if flavors.is_empty() && host::clipboard_set("", None, None) {
            return Ok(0);
        }
        Err(ClipboardError::Unavailable)
    }

    fn read(&mut self, mimes: &[&str], limit: u64) -> Result<Option<Flavor>, ClipboardError> {
        for &mime in mimes {
            if mime == BITMAP {
                if let Some(image) = self.read_image(limit)? {
                    return Ok(Some(Flavor::rgba8(&image)));
                }
            } else if let Some(bytes) = host::clipboard_get(mime) {
                if bytes.len() as u64 > limit {
                    return Err(ClipboardError::TooLarge { limit });
                }
                return Ok(Some(Flavor::new(mime.to_owned(), bytes)));
            }
        }
        Ok(None)
    }

    fn read_image(&mut self, limit: u64) -> Result<Option<ClipboardImage>, ClipboardError> {
        if let Some((width, height, rgba)) = host::clipboard_bitmap() {
            if rgba.len() as u64 > limit {
                return Err(ClipboardError::TooLarge { limit });
            }
            return Ok(Some(ClipboardImage { width: width as u32, height: height as u32, rgba }));
        }
        for mime in ["image/png", "image/jpeg", "image/gif", "image/webp", "image/bmp"] {
            if let Some(bytes) = host::clipboard_get(mime) {
                if bytes.len() as u64 > limit {
                    return Err(ClipboardError::TooLarge { limit });
                }
                let mut reader =
                    image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().map_err(|_| ClipboardError::Unavailable)?;
                let mut limits = image::Limits::default();
                limits.max_alloc = Some(limit);
                reader.limits(limits);
                if let Ok(img) = reader.decode() {
                    if u64::from(img.width()) * u64::from(img.height()) > limit / 4 {
                        return Err(ClipboardError::TooLarge { limit });
                    }
                    return Ok(Some(ClipboardImage { width: img.width(), height: img.height(), rgba: img.into_rgba8().into_raw() }));
                }
            }
        }
        Ok(None)
    }

    fn read_files(&mut self, limit: usize) -> Result<Option<Vec<std::path::PathBuf>>, ClipboardError> {
        let Some(bytes) = host::clipboard_get("text/uri-list") else { return Ok(None) };
        let paths: Vec<_> = String::from_utf8_lossy(&bytes)
            .lines()
            .filter_map(|line| line.strip_prefix("file://"))
            .filter(|p| p.starts_with('/'))
            .map(std::path::PathBuf::from)
            .collect();
        if paths.len() > limit {
            return Err(ClipboardError::TooLarge { limit: limit as u64 });
        }
        Ok(Some(paths))
    }

    fn has(&mut self, mimes: &[&str]) -> bool {
        let formats = host::clipboard_formats();
        mimes.iter().any(|&m| formats.iter().any(|f| f == m || (m == BITMAP && f.starts_with("image/"))))
    }
}

pub struct Printer;

impl craft::print::spool::SpoolBackend for Printer {
    fn printers(&self) -> Option<Vec<craft::print::Printer>> {
        Some(
            print::printers()
                .into_iter()
                .map(|p| craft::print::Printer { name: p.name, description: String::new(), default: p.default, two_sided: None })
                .collect(),
        )
    }

    fn prepare(&self, pdf: Vec<u8>, job: craft::print::Job) -> craft::print::spool::Pending {
        use craft::print::{Duplex, Error, spool::Pending};
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let claimed = Arc::new(AtomicBool::new(false));
        let cancel = claimed.clone();
        let setup = print::shift_down() || std::env::var_os("WORDCRAFT_PRINT_SETUP").is_some_and(|v| v != "0");
        Pending {
            cancel: Box::new(move || !cancel.swap(true, Ordering::SeqCst)),
            waits_after_cancel: false,
            run: Box::new(move || {
                if claimed.swap(true, Ordering::SeqCst) {
                    return Err(Error::Spool("Cancelled".into()));
                }
                let options = print::Options {
                    title: job.title,
                    copies: job.copies,
                    collate: job.collate,
                    duplex: job.duplex.map(|d| match d {
                        Duplex::Off => print::Duplex::Off,
                        Duplex::LongEdge => print::Duplex::LongEdge,
                        Duplex::ShortEdge => print::Duplex::ShortEdge,
                    }),
                    grayscale: job.grayscale,
                    color: true,
                    landscape: Some(job.options.iter().any(|(k, v)| k == "landscape" && v == "true")),
                    setup,
                    pages: None,
                };
                let store = print::Store::new(wordcraft_control_key::settings_dir().map(|d| d.join("printers")));
                print::print_pdf(job.printer.as_deref(), pdf, &options, &store).map_err(|e| Error::Spool(e.to_string()))
            }),
        }
    }
}

pub fn services(spool: craft::print::spool::Spool) -> Services {
    Services {
        print: Some(spool),
        templates_dir: wordcraft_control_key::settings_dir().map(|d| d.join("Templates")),
        make_default_app: Some(Box::new(|| {
            host::make_default(SIGNATURE, DOCUMENT_TYPES).map(|()| DefaultApp::MadeDefault).map_err(DefaultAppError::Failed)
        })),
        ..Default::default()
    }
}
