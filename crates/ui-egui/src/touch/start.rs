//! The document start screen of the touch layout (Pages' document manager): a metal bar titled
//! Documents with New and Open, the templates to start from and the recent documents as a
//! grouped table. Shown while no document is open and for File › Home.

use egui::{Rect, Sense, Ui, vec2};
use serde_json::json;

use super::metal::{self, Accessory, BarSlots, Face, Shape2};
use crate::{WordApp, backstage};

pub(super) fn show(app: &mut WordApp, ui: &mut Ui, phone: bool) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    egui::Panel::top("touch_start_bar").exact_size(m.bar()).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, true);
        let mut slots = BarSlots::new(r, 6.0);
        // File › Home over an open document: back to it.
        if app.has_document() {
            let name = app.title_stem();
            let label = metal::fit_text(ui, &name, &crate::theme::medium(13.0), m.target * 3.0);
            let w = metal::button_width(ui, &m, &Face::Text(&label), Shape2::Back);
            if metal::button(ui, slots.left(w), egui::Id::unique("touch_start_back"), &skin, &m, Face::Text(&label), Shape2::Back, true, false)
                .clicked()
            {
                app.ui.backstage = false;
            }
        }
        let open = metal::button(
            ui,
            slots.right(m.target),
            egui::Id::unique("touch_start_open"),
            &skin,
            &m,
            Face::Icon("folder"),
            Shape2::Plain,
            true,
            false,
        );
        if open.clicked() {
            super::act_on(app, super::Act::Open);
        }
        let new =
            metal::button(ui, slots.right(m.target), egui::Id::unique("touch_start_new"), &skin, &m, Face::Icon("plus"), Shape2::Plain, true, false);
        if new.clicked() {
            super::act_on(app, super::Act::New);
        }
        metal::title(ui, slots.middle(), "Documents", &skin);
    });
    let bg = skin.table_background();
    egui::CentralPanel::default().frame(egui::Frame::NONE.fill(bg)).show(ui, |ui| {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let width = ui.available_width();
            let side = if phone { 10.0 } else { (width * 0.08).clamp(16.0, 120.0) };
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.add_space(side);
                ui.vertical(|ui| {
                    ui.set_width(width - 2.0 * side);
                    contents(app, ui, phone);
                });
            });
        });
    });
}

fn contents(app: &mut WordApp, ui: &mut Ui, phone: bool) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    // Recovered work first: it is what the person was doing.
    if app.session.recovery_ready() && !app.session.recovery_documents().is_empty() {
        metal::group(ui, &skin, Some("Recovered"), |ui| {
            if metal::row(ui, &skin, &m, Some("recover"), "Recover Unsaved Documents", "", Accessory::Chevron, true).clicked() {
                app.ui.backstage = true;
                app.ui.backstage_page = "recover".into();
            }
        });
    }
    // The templates, as Word's Home shows them: tiles that wrap.
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    heading(ui, r, "New Document", &skin);
    ui.add_space(4.0);
    let tiles: Vec<(&str, &str)> = backstage::TEMPLATES.iter().copied().take(if phone { 4 } else { 5 }).collect();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(if phone { 12.0 } else { 18.0 }, 14.0);
        ui.add_space(4.0);
        for (label, template) in tiles {
            template_tile(ui, app, label, template);
        }
    });
    ui.add_space(14.0);
    let recent: Vec<String> = app.ui.recent.iter().take(30).cloned().collect();
    metal::group(ui, &skin, Some("Recent"), |ui| {
        if recent.is_empty() {
            metal::row(ui, &skin, &m, None, "Documents you open will show up here.", "", Accessory::None, false);
        }
        for path in &recent {
            let p = std::path::Path::new(path);
            let name = p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| path.clone());
            let folder = p.parent().map(|d| d.to_string_lossy().to_string()).unwrap_or_default();
            if metal::row2(ui, &skin, &m, Some("file"), &name, &folder).clicked()
                && let Err(e) = backstage::open_recent(app, path)
            {
                app.touch.sheet(
                    &format!("Couldn't open {name}: {e}"),
                    vec![("OK".into(), super::Act::Run("ui.closeDialog".into(), json!({})))],
                    None,
                );
            }
        }
    });
    metal::group(ui, &skin, None, |ui| {
        if metal::row(ui, &skin, &m, Some("folder"), "Open Other Document…", "", Accessory::Chevron, true).clicked() {
            super::act_on(app, super::Act::Open);
        }
        if metal::row(ui, &skin, &m, Some("options"), "Settings", "", Accessory::Chevron, true).clicked() {
            super::act_on(app, super::Act::Settings);
        }
    });
}

fn heading(ui: &Ui, r: Rect, text: &str, skin: &metal::Skin) {
    let color = if skin.dark { egui::Color32::from_gray(170) } else { egui::Color32::from_rgb(76, 86, 108) };
    metal::engraved(
        ui,
        egui::pos2(r.left() + 14.0, r.bottom() - 4.0),
        egui::Align2::LEFT_BOTTOM,
        text,
        crate::theme::semibold(13.5),
        color,
        skin.control_emboss,
    );
}

pub(crate) fn template_tile(ui: &mut Ui, app: &mut WordApp, label: &str, template: &str) {
    use crate::theme::regular;
    use egui::{Stroke, pos2};
    ui.vertical(|ui| {
        // The thumbnail and its caption are one button named by the caption, so a screen reader
        // announces "Blank document, button" rather than unnamed text (#3176); the caption opens
        // the template too, as in Word.
        let caption = crate::i18n::tc("template", label);
        let galley = ui.painter().layout_no_wrap(caption.to_string(), regular(12.5), ui.visuals().text_color());
        let (tile, resp) = ui.allocate_exact_size(vec2(galley.size().x.max(150.0), 194.0 + galley.size().y), Sense::click());
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), caption));
        let r = Rect::from_min_size(tile.min, vec2(150.0, 194.0));
        ui.painter().rect(
            r,
            2.0,
            egui::Color32::WHITE,
            Stroke::new(
                if resp.hovered() { 2.0 } else { 1.0 },
                if resp.hovered() { ui.visuals().selection.stroke.color } else { ui.visuals().widgets.inactive.bg_stroke.color },
            ),
            egui::StrokeKind::Inside,
        );
        let ppp = ui.ctx().pixels_per_point();
        let key = format!("tpl:{template}:{ppp}");
        let region = app.session.region();
        let tex = ui.ctx().data(|d| d.get_temp::<egui::TextureHandle>(egui::Id::unique(&key))).or_else(|| {
            let mut s = wordcraft_engine::Session::new(wordcraft_doc::Document::new());
            // The blank tile shows the region's paper (#838).
            s.system_region = region;
            let _ = s.run("file.new", &json!({"template": template}));
            let l = s.export_layout();
            let page = l.pages.first()?;
            let img = wordcraft_render::render_page(&s.doc, page, 150.0 / page.w * ppp, &crate::canvas::screen_render_options());
            let px = img.to_straight();
            let h = ui.ctx().load_texture(
                &key,
                egui::ColorImage::from_rgba_unmultiplied([img.width as usize, img.height as usize], &px),
                egui::TextureOptions::LINEAR,
            );
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(&key), h.clone()));
            Some(h)
        });
        if let Some(h) = tex {
            ui.painter().image(h.id(), r.shrink(1.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
        }
        ui.painter().galley(pos2(r.min.x, r.max.y), galley, ui.visuals().text_color());
        if resp.clicked() {
            let _ = app.run("file.new", json!({"template": template}));
            app.ui.backstage = false;
        }
    });
}
