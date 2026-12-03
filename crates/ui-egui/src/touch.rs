//! The touch layout: WordCraft on a phone or a tablet, as air/OS Mobile presents it (and any
//! host that knows its window is a touch screen's). Pages on the iPad is the model: a document
//! start screen (recent documents, templates, Open), and an editor with a metal top bar
//! (Documents, the title, Undo and Redo, the format and insert buttons and ⋯ for the File
//! menu), the page fitted to the window's width and formatting in a popover column (tablet) or
//! in bottom sheets under a bar of tool groups (phone).
//!
//! The host turns it on ([`Touch::set_on`]) and gives it the touch target size, the system's
//! material colours ([`Skin`]) and native pickers ([`TouchHost`]: an action sheet whose answer
//! comes back through [`Touch::answer`], and a toast). Everything else is WordApp's: the same
//! session, commands, dialogs and file panels as the desktop layout, which comes back as it
//! was when the host turns the touch layout off. Kept in its own modules so merges from
//! upstream stay easy.

mod editor;
pub mod metal;
mod start;

use std::collections::HashMap;

use serde_json::{Value, json};
use wordcraft_layout::ViewMode;

pub use metal::{Metrics, Skin};

use crate::WordApp;

/// Shows a native action sheet: id, title, labels, the destructive choice.
pub type ActionSheetFn = Box<dyn Fn(u32, &str, &[String], Option<usize>)>;

/// What the host does for the touch layout.
pub struct TouchHost {
    /// Shows a native action sheet: its id, title, the choices' labels and which one (if any)
    /// is destructive. The tapped choice's index comes back through [`Touch::answer`]; a
    /// cancelled sheet may send nothing.
    pub action_sheet: ActionSheetFn,
    /// A short confirmation in the middle of the window.
    pub toast: Box<dyn Fn(&str)>,
}

/// The tool groups: a phone's bottom sheets, a tablet's column.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub(crate) enum Panel {
    #[default]
    Text,
    Paragraph,
    Insert,
}

impl Panel {
    pub(crate) const ALL: [Panel; 3] = [Panel::Text, Panel::Paragraph, Panel::Insert];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Panel::Text => "Text",
            Panel::Paragraph => "Paragraph",
            Panel::Insert => "Insert",
        }
    }
}

/// What a choice in an action sheet does.
#[derive(Clone, Debug)]
pub(crate) enum Act {
    /// A command, as a ribbon button runs it.
    Run(String, Value),
    New,
    Open,
    Save,
    SaveAs,
    ExportPdf,
    Print,
    Settings,
    Reflow(bool),
    Close,
    Picture,
}

/// A view the touch layout changed in a window, to put back for the desktop.
#[derive(Clone, Debug)]
struct SavedView {
    zoom: f32,
    fit: String,
    mode: ViewMode,
    multi_page: bool,
    single_column: bool,
    ruler: bool,
}

/// The touch layout's state.
#[derive(Default)]
pub struct Touch {
    on: bool,
    metrics: Metrics,
    skin: Skin,
    host: Option<TouchHost>,
    next_sheet: u32,
    /// The sheet shown and what its choices do.
    sheet: Option<(u32, Vec<Act>)>,
    /// Its answer, handled on the next frame.
    answer: Option<(u32, i32)>,
    /// A sheet drawn in egui when the host has none: title and labels.
    fallback: Option<(String, Vec<String>)>,
    /// The open tool group (a phone's bottom sheet, a tablet's column).
    pub(crate) panel: Option<Panel>,
    /// The text group last opened with the format button.
    pub(crate) format_panel: Panel,
    /// Phone: text reflowed to the window (Web Layout) rather than the page fitted to it.
    pub(crate) reflow: bool,
    /// The desktop views of the windows the touch layout changed, by window.
    views: HashMap<u64, SavedView>,
    /// egui's spacing before the touch layout changed it.
    desktop_spacing: Option<egui::style::Spacing>,
    /// The window's height in the last frame: when it shrinks (the on-screen keyboard came up)
    /// the caret is brought into view.
    last_height: f32,
    /// The caret goes into view when the finger lifts.
    reveal_caret: bool,
    /// The page was tapped since the document came up: its caret wants the keyboard.
    pub(crate) typing: bool,
}

impl Touch {
    /// Whether the touch layout is on.
    pub fn on(&self) -> bool {
        self.on
    }

    /// Turns the touch layout on or off (the host's presentation changed); repeats are harmless.
    pub fn set_on(&mut self, on: bool) {
        if on != self.on {
            self.on = on;
            self.typing = false;
            self.panel = None;
            self.sheet = None;
            self.answer = None;
            self.fallback = None;
        }
    }

    /// The touch target's size in points (`BMobileKit::TargetSize()` over the interface scale).
    pub fn set_target(&mut self, points: f32) {
        self.metrics = Metrics::new(points);
    }

    pub fn set_skin(&mut self, skin: Skin) {
        self.skin = skin;
    }

    pub fn set_host(&mut self, host: TouchHost) {
        self.host = Some(host);
    }

    /// The answer to action sheet `id`: the tapped choice, or -1 when it was cancelled.
    pub fn answer(&mut self, id: u32, index: i32) {
        self.answer = Some((id, index));
    }

    pub(crate) fn metrics(&self) -> Metrics {
        self.metrics
    }

    pub(crate) fn skin(&self) -> Skin {
        self.skin
    }

    /// Whether `width` points is a phone's window: narrower than 18 touch targets (810 points at
    /// the default font size, so a 720-pixel phone counts; the rule the air/OS apps share).
    pub(crate) fn phone(&self, width: f32) -> bool {
        width < self.metrics.target * 18.0
    }

    /// Shows an action sheet whose choices do `acts`.
    pub(crate) fn sheet(&mut self, title: &str, choices: Vec<(String, Act)>, destructive: Option<usize>) {
        self.next_sheet = self.next_sheet.wrapping_add(1);
        let id = self.next_sheet;
        let (labels, acts): (Vec<String>, Vec<Act>) = choices.into_iter().unzip();
        match &self.host {
            Some(host) => (host.action_sheet)(id, title, &labels, destructive),
            None => self.fallback = Some((title.to_string(), labels)),
        }
        self.sheet = Some((id, acts));
    }

    pub(crate) fn toast(&self, text: &str) {
        if let Some(host) = &self.host {
            (host.toast)(text);
        }
    }

    /// Touch spacing for every widget while the layout is on (dialogs included).
    fn apply_style(&mut self, ctx: &egui::Context) {
        let target = self.metrics.target;
        let want = (target * 0.8).round();
        if ctx.global_style().spacing.interact_size.y == want {
            return;
        }
        let saved = ctx.global_style().spacing.clone();
        self.desktop_spacing.get_or_insert(saved);
        ctx.all_styles_mut(|s| {
            s.spacing.interact_size.y = want;
            s.spacing.button_padding = egui::vec2((target * 0.25).round(), (target * 0.15).round());
            s.spacing.item_spacing = egui::vec2(10.0, 8.0);
            s.spacing.icon_width = (target * 0.45).round();
            s.spacing.icon_width_inner = (target * 0.3).round();
            s.spacing.scroll.bar_width = 8.0;
        });
    }

    fn restore_style(&mut self, ctx: &egui::Context) {
        if let Some(spacing) = self.desktop_spacing.take() {
            ctx.all_styles_mut(|s| s.spacing = spacing.clone());
        }
    }
}

/// Draws the drawn window in the touch layout; false when it is off (the desktop layout draws).
pub(crate) fn paint_window(app: &mut WordApp, ui: &mut egui::Ui) -> bool {
    let ctx = ui.ctx().clone();
    if !app.touch.on {
        app.touch.restore_style(&ctx);
        restore_view(app);
        return false;
    }
    app.touch.apply_style(&ctx);
    take_answer(app);
    // The keyboard came up (the window got shorter): bring the caret into view, once the finger
    // that tapped the page has lifted, or the page would scroll under it and select.
    let screen = ctx.content_rect();
    if screen.height() + 1.0 < app.touch.last_height && app.has_document() {
        app.touch.reveal_caret = true;
    }
    app.touch.last_height = screen.height();
    if app.touch.reveal_caret && !ctx.input(|i| i.pointer.any_down()) {
        app.touch.reveal_caret = false;
        app.canvas.scroll_to_caret = true;
    }
    let phone = app.touch.phone(screen.width());
    if app.ui.backstage && app.ui.backstage_page != "home" {
        editor::backstage(app, ui);
    } else if app.ui.backstage || !app.has_document() {
        app.touch.typing = false;
        start::show(app, ui, phone);
    } else {
        fit_view(app, phone);
        editor::show(app, ui, phone);
    }
    fallback_sheet(app, &ctx);
    true
}

/// The page fitted to the window (or, on a phone that asked, the text reflowed to it), without
/// the ruler; the window's desktop view is kept for later.
fn fit_view(app: &mut WordApp, phone: bool) {
    let key = app.windows.shown();
    let v = &app.session.view;
    app.touch.views.entry(key).or_insert_with(|| SavedView {
        zoom: v.zoom,
        fit: v.fit.clone(),
        mode: v.mode,
        multi_page: v.multi_page,
        single_column: v.single_column,
        ruler: v.ruler,
    });
    let reflow = phone && app.touch.reflow;
    let mode = if reflow { ViewMode::Web } else { ViewMode::Print };
    if app.session.view.mode != mode {
        let _ = app.session.run(if reflow { "view.webLayout" } else { "view.printLayout" }, &json!({}));
    }
    if !reflow && app.session.view.fit != "pageWidth" {
        let _ = app.session.run("view.zoom", &json!({"value": "pageWidth"}));
    }
    app.session.view.ruler = false;
}

/// Puts back the desktop view of the drawn window, if the touch layout changed it.
fn restore_view(app: &mut WordApp) {
    let key = app.windows.shown();
    let Some(saved) = app.touch.views.remove(&key) else { return };
    let v = &mut app.session.view;
    if v.mode != saved.mode {
        let id = if saved.mode == ViewMode::Web { "view.webLayout" } else { "view.printLayout" };
        let _ = app.session.run(id, &json!({}));
    }
    let v = &mut app.session.view;
    v.zoom = saved.zoom;
    v.fit = saved.fit;
    v.multi_page = saved.multi_page;
    v.single_column = saved.single_column;
    v.ruler = saved.ruler;
}

/// Does what the tapped choice of the last action sheet does.
fn take_answer(app: &mut WordApp) {
    let Some((id, index)) = app.touch.answer.take() else { return };
    let Some((sheet, _)) = &app.touch.sheet else { return };
    if *sheet != id {
        return;
    }
    let Some((_, acts)) = app.touch.sheet.take() else { return };
    let Some(act) = usize::try_from(index).ok().and_then(|i| acts.get(i)).cloned() else { return };
    act_on(app, act);
}

pub(crate) fn act_on(app: &mut WordApp, act: Act) {
    match act {
        Act::Run(id, params) => {
            if let Err(e) = app.run(&id, params) {
                app.status(e);
            }
        }
        Act::New => {
            let _ = app.run("file.new", json!({}));
            app.ui.backstage = false;
        }
        Act::Open => {
            let _ = app.run("file.open", json!({}));
        }
        Act::Save => {
            let untitled = app.session.path.is_none();
            match app.run("file.save", json!({})) {
                Ok(_) if !untitled && !app.session.dirty => app.touch.toast("Saved"),
                Ok(_) => {}
                Err(e) => app.status(e),
            }
        }
        Act::SaveAs => app.save_as_dialog(),
        Act::ExportPdf => app.export_dialog("pdf"),
        Act::Print => {
            app.ui.backstage = true;
            app.ui.backstage_page = "print".into();
        }
        Act::Settings => {
            app.ui.backstage = true;
            app.ui.backstage_page = "options".into();
        }
        Act::Reflow(on) => app.touch.reflow = on,
        Act::Close => {
            let _ = app.run("file.close", json!({}));
        }
        Act::Picture => app.pick_picture(),
    }
}

/// The action sheet drawn in egui when the host has no native one (tests, other hosts).
fn fallback_sheet(app: &mut WordApp, ctx: &egui::Context) {
    let Some((title, labels)) = app.touch.fallback.clone() else { return };
    let skin = app.touch.skin;
    let m = app.touch.metrics;
    let mut picked = None;
    let mut cancel = false;
    let screen = ctx.content_rect();
    egui::Area::new(egui::Id::unique("touch_fallback_sheet")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
        let shade = ui.allocate_rect(screen, egui::Sense::click());
        ui.painter().rect_filled(screen, 0.0, egui::Color32::from_black_alpha(110));
        if shade.clicked() {
            cancel = true;
        }
        let height = ((labels.len() as f32 + 2.5) * (m.target + 1.0)).min(screen.height() * 0.85);
        let r = egui::Rect::from_min_max(egui::pos2(screen.left(), screen.bottom() - height), screen.max);
        ui.painter().rect_filled(r, 0.0, skin.table_background());
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r.shrink(10.0)));
        child.label(egui::RichText::new(&title).strong());
        egui::ScrollArea::vertical().show(&mut child, |ui| {
            metal::group(ui, &skin, None, |ui| {
                for (i, l) in labels.iter().enumerate() {
                    if metal::row(ui, &skin, &m, None, l, "", metal::Accessory::None, true).clicked() {
                        picked = Some(i);
                    }
                }
            });
            if metal::row(ui, &skin, &m, None, "Cancel", "", metal::Accessory::None, true).clicked() {
                cancel = true;
            }
        });
    });
    if let Some(i) = picked {
        app.touch.fallback = None;
        if let Some((id, _)) = app.touch.sheet {
            app.touch.answer(id, i32::try_from(i).unwrap_or(-1));
            take_answer(app);
        }
    } else if cancel {
        app.touch.fallback = None;
        app.touch.sheet = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn harness(app: WordApp, size: egui::Vec2) -> egui_kittest::Harness<'static, WordApp> {
        egui_kittest::Harness::builder().with_size(size).build_ui_state(
            |ui, app: &mut WordApp| {
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        )
    }

    fn new_app() -> WordApp {
        WordApp::new(wordcraft_engine::Session::new(wordcraft_doc::Document::new()), crate::Services::default())
    }

    #[test]
    fn a_phone_is_narrower_than_eighteen_targets() {
        let mut t = Touch::default();
        t.set_target(45.0);
        assert!(t.phone(720.0));
        assert!(t.phone(800.0));
        assert!(!t.phone(810.0));
        assert!(!t.phone(1280.0));
    }

    #[test]
    fn every_group_draws_on_a_phone_and_a_tablet_and_the_desktop_comes_back() {
        for size in [egui::vec2(720.0, 1180.0), egui::vec2(1280.0, 700.0)] {
            let mut h = harness(new_app(), size);
            for _ in 0..3 {
                h.step();
            }
            let desktop = h.ctx.global_style().spacing.interact_size;
            let zoom = h.state().session.view.zoom;
            h.state_mut().touch.set_target(45.0);
            h.state_mut().touch.set_on(true);
            for panel in [None, Some(Panel::Text), Some(Panel::Paragraph), Some(Panel::Insert)] {
                h.state_mut().touch.panel = panel;
                for _ in 0..2 {
                    h.step();
                }
            }
            assert!(!h.state().session.view.ruler, "no ruler in the touch layout");
            assert_ne!(h.ctx.global_style().spacing.interact_size, desktop, "touch spacing while on");
            h.state_mut().touch.set_on(false);
            for _ in 0..2 {
                h.step();
            }
            assert_eq!(h.ctx.global_style().spacing.interact_size, desktop, "the desktop's spacing comes back");
            assert_eq!(h.state().session.view.zoom, zoom, "and its zoom");
        }
    }

    #[test]
    fn a_sheet_without_a_host_answers_through_the_fallback() {
        let mut app = new_app();
        app.touch.set_on(true);
        app.touch.sheet("Reflow", vec![("Reflow Text".into(), Act::Reflow(true))], None);
        assert!(app.touch.fallback.is_some());
        let id = app.touch.sheet.as_ref().map(|s| s.0).unwrap_or_default();
        app.touch.answer(id, 0);
        take_answer(&mut app);
        assert!(app.touch.reflow);
        assert!(app.touch.sheet.is_none());
    }
}
