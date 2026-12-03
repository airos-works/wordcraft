//! The touch layout's editor: the metal top bar, the page, and the tool groups (Text,
//! Paragraph, Insert) as a popover column on a tablet or as bottom sheets over a bar of
//! segments on a phone. Every control runs the same command a ribbon button runs.

use egui::{Rect, Ui, pos2, vec2};
use serde_json::{Value, json};

use super::metal::{self, Accessory, BarSlots, Face, Segment, Shape2};
use super::{Act, Panel};
use crate::{WordApp, canvas};

/// The paragraph styles offered, as `para.style` takes them.
const STYLES: [(&str, &str); 9] = [
    ("Title", "Title"),
    ("Subtitle", "Subtitle"),
    ("Heading 1", "Heading1"),
    ("Heading 2", "Heading2"),
    ("Heading 3", "Heading3"),
    ("Normal", "Normal"),
    ("Quote", "Quote"),
    ("Intense Quote", "IntenseQuote"),
    ("List Paragraph", "ListParagraph"),
];

const COLORS: [(&str, &str); 9] = [
    ("Automatic", "auto"),
    ("Black", "000000"),
    ("Gray", "7F7F7F"),
    ("Red", "C00000"),
    ("Orange", "E36C09"),
    ("Green", "00B050"),
    ("Blue", "0070C0"),
    ("Dark Blue", "1F3864"),
    ("Purple", "7030A0"),
];

/// Highlights: name, `format.highlight`'s colour and the colour `format.state` reports.
const HIGHLIGHTS: [(&str, &str, &str); 6] = [
    ("None", "none", ""),
    ("Yellow", "yellow", "FFFF00"),
    ("Bright Green", "green", "00FF00"),
    ("Turquoise", "cyan", "00FFFF"),
    ("Pink", "magenta", "FF00FF"),
    ("Gray", "lightGray", "C0C0C0"),
];

pub(super) fn show(app: &mut WordApp, ui: &mut Ui, phone: bool) {
    top_bar(app, ui, phone);
    if phone {
        bottom_bar(app, ui);
        if let Some(panel) = app.touch.panel {
            bottom_sheet(app, ui, panel);
        }
    } else if let Some(panel) = app.touch.panel {
        column(app, ui, panel);
    }
    let fill = crate::theme::Tokens::get(ui.ctx()).canvas;
    let page = egui::CentralPanel::default().frame(egui::Frame::NONE.fill(fill)).show(ui, |ui| {
        canvas::show(app, ui);
    });
    // The keyboard comes up once the page is tapped, as in Pages: a document just opened is
    // read first. A phone's bottom sheet and its keyboard don't fit together: the sheet puts it
    // away.
    let tapped = ui.input(|i| i.pointer.primary_pressed() && i.pointer.interact_pos().is_some_and(|p| page.response.rect.contains(p)));
    if tapped {
        app.touch.typing = true;
    }
    if !app.touch.typing || (phone && app.touch.panel.is_some()) {
        ui.ctx().output_mut(|o| o.ime = None);
    }
}

fn top_bar(app: &mut WordApp, ui: &mut Ui, phone: bool) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    egui::Panel::top("touch_bar").exact_size(m.bar()).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, true);
        let mut slots = BarSlots::new(r, 6.0);
        let label = "Documents";
        let w = metal::button_width(ui, &m, &Face::Text(label), Shape2::Back);
        if metal::button(ui, slots.left(w), egui::Id::unique("touch_documents"), &skin, &m, Face::Text(label), Shape2::Back, true, false).clicked() {
            super::act_on(app, Act::Close);
            return;
        }
        let undo = crate::widgets::enabled(app, "edit.undo");
        let redo = crate::widgets::enabled(app, "edit.redo");
        let id = |s: &str| egui::Id::unique(("touch_bar", s));
        // A tablet keeps Undo and Redo by Documents, the tools on the right; a phone's tools are
        // in its bottom bar.
        let (undo_slot, redo_slot) = if phone { (None, None) } else { (Some(slots.left(m.target)), Some(slots.left(m.target))) };
        let more = metal::button(ui, slots.right(m.target), id("more"), &skin, &m, Face::Icon("more"), Shape2::Plain, true, false);
        if !phone {
            let insert_on = app.touch.panel == Some(Panel::Insert);
            if metal::button(ui, slots.right(m.target), id("insert"), &skin, &m, Face::Icon("plus"), Shape2::Plain, true, insert_on).clicked() {
                app.touch.panel = if insert_on { None } else { Some(Panel::Insert) };
            }
            let format_on = matches!(app.touch.panel, Some(Panel::Text | Panel::Paragraph));
            if metal::button(ui, slots.right(m.target), id("format"), &skin, &m, Face::Icon("painter"), Shape2::Plain, true, format_on).clicked() {
                app.touch.panel = if format_on { None } else { Some(app.touch.format_panel) };
            }
        }
        let (undo_slot, redo_slot) = match (undo_slot, redo_slot) {
            (Some(u), Some(r)) => (u, r),
            _ => {
                let r = slots.right(m.target);
                (slots.right(m.target), r)
            }
        };
        if metal::button(ui, undo_slot, id("undo"), &skin, &m, Face::Icon("undo"), Shape2::Plain, undo, false).clicked() {
            let _ = app.run("edit.undo", json!({}));
        }
        if metal::button(ui, redo_slot, id("redo"), &skin, &m, Face::Icon("redo"), Shape2::Plain, redo, false).clicked() {
            let _ = app.run("edit.redo", json!({}));
        }
        let mut title = app.title_stem();
        if app.session.dirty {
            title.push_str(" •");
        }
        metal::title(ui, slots.middle(), &title, &skin);
        if more.clicked() {
            more_sheet(app, phone);
        }
    });
}

/// ⋯: the File menu's commands.
fn more_sheet(app: &mut WordApp, phone: bool) {
    let mut choices: Vec<(String, Act)> = vec![
        ("New Document".into(), Act::New),
        ("Open…".into(), Act::Open),
        ("Save".into(), Act::Save),
        ("Save As…".into(), Act::SaveAs),
        ("Export PDF…".into(), Act::ExportPdf),
        ("Print…".into(), Act::Print),
        ("Find and Replace…".into(), Act::Run("ui.dialog".into(), json!({"name": "replace"}))),
        ("Word Count".into(), Act::Run("review.wordCount".into(), json!({}))),
    ];
    if phone {
        let reflow = app.touch.reflow;
        choices.push((if reflow { "Page View" } else { "Reflow Text" }.into(), Act::Reflow(!reflow)));
    }
    choices.push(("Settings".into(), Act::Settings));
    choices.push(("Close Document".into(), Act::Close));
    let last = choices.len() - 1;
    let title = app.title_stem();
    app.touch.sheet(&title, choices, Some(last));
}

/// A phone's bottom bar: the tool groups as segments; a tap opens the group's sheet.
fn bottom_bar(app: &mut WordApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    egui::Panel::bottom("touch_bottom_bar").exact_size(m.bar()).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, false);
        let open = app.touch.panel;
        let segs: Vec<Segment> = Panel::ALL.iter().map(|p| Segment::text(p.label(), open == Some(*p))).collect();
        let seg_rect = Rect::from_center_size(r.center(), vec2((r.width() - 16.0).min(m.target * 9.0), m.target));
        if let Some(i) = metal::segmented(ui, seg_rect, egui::Id::unique("touch_groups"), &skin, &m, &segs) {
            let tapped = Panel::ALL[i];
            app.touch.panel = if open == Some(tapped) { None } else { Some(tapped) };
            if tapped != Panel::Insert {
                app.touch.format_panel = tapped;
            }
        }
    });
}

/// A phone's bottom sheet with a tool group, above the bottom bar.
fn bottom_sheet(app: &mut WordApp, ui: &mut Ui, panel: Panel) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let height = (ui.ctx().content_rect().height() * 0.42).max(m.target * 5.0);
    egui::Panel::bottom("touch_sheet").exact_size(height).show_separator_line(false).frame(egui::Frame::NONE.fill(skin.table_background())).show(
        ui,
        |ui| {
            let r = ui.max_rect();
            ui.painter().hline(r.x_range(), r.top() + 0.5, egui::Stroke::new(1.0, skin.bar_edge));
            metal::grabber(ui, pos2(r.center().x, r.top()), &skin);
            // Done, on the sheet's header line.
            let header = Rect::from_min_size(r.min + vec2(0.0, 14.0), vec2(r.width(), m.target));
            let done = Rect::from_min_size(pos2(header.right() - m.target * 2.0 - 6.0, header.top()), vec2(m.target * 2.0, m.target));
            metal::engraved(
                ui,
                pos2(header.left() + 16.0, header.center().y),
                egui::Align2::LEFT_CENTER,
                panel.label(),
                crate::theme::semibold(16.0),
                skin.row_text(),
                skin.control_emboss,
            );
            if metal::button(ui, done, egui::Id::unique("touch_sheet_done"), &skin, &m, Face::Text("Done"), Shape2::Rounded, true, false).clicked() {
                app.touch.panel = None;
            }
            let body = Rect::from_min_max(pos2(r.left(), header.bottom() + 4.0), r.max);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
            egui::ScrollArea::vertical().id_salt("touch_sheet_scroll").auto_shrink([false, false]).show(&mut child, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.set_width(body.width() - 20.0);
                        panel_contents(app, ui, panel, true);
                    });
                });
            });
        },
    );
}

/// A tablet's popover column on the right, with the groups as segments at its top.
fn column(app: &mut WordApp, ui: &mut Ui, panel: Panel) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let width = (m.target * 8.5).min(ui.ctx().content_rect().width() * 0.45);
    egui::Panel::right("touch_column").exact_size(width).show_separator_line(false).frame(egui::Frame::NONE.fill(skin.table_background())).show(
        ui,
        |ui| {
            let r = ui.max_rect();
            ui.painter().vline(r.left() + 0.5, r.y_range(), egui::Stroke::new(1.0, skin.bar_edge));
            let head = Rect::from_min_size(r.min + vec2(10.0, 6.0), vec2(r.width() - 20.0, m.target));
            let segs: Vec<Segment> = Panel::ALL.iter().map(|p| Segment::text(p.label(), *p == panel)).collect();
            if let Some(i) = metal::segmented(ui, head, egui::Id::unique("touch_column_groups"), &skin, &m, &segs) {
                app.touch.panel = Some(Panel::ALL[i]);
                if Panel::ALL[i] != Panel::Insert {
                    app.touch.format_panel = Panel::ALL[i];
                }
            }
            let body = Rect::from_min_max(pos2(r.left() + 1.0, head.bottom() + 8.0), r.max);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(body));
            egui::ScrollArea::vertical().id_salt("touch_column_scroll").auto_shrink([false, false]).show(&mut child, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.set_width(body.width() - 20.0);
                        panel_contents(app, ui, panel, false);
                    });
                });
            });
        },
    );
}

fn panel_contents(app: &mut WordApp, ui: &mut Ui, panel: Panel, phone: bool) {
    match panel {
        Panel::Text => text_panel(app, ui),
        Panel::Paragraph => paragraph_panel(app, ui),
        Panel::Insert => insert_panel(app, ui, phone),
    }
}

fn run(app: &mut WordApp, id: &str, params: Value) {
    if let Err(e) = app.run(id, params) {
        app.status(e);
    }
}

fn text_panel(app: &mut WordApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let st = app.session.run("format.state", &json!({})).unwrap_or_default();
    let flag = |k: &str| st.get(k).and_then(Value::as_bool).unwrap_or(false);
    let style = st.get("styleName").and_then(Value::as_str).unwrap_or("Normal").to_string();
    metal::group(ui, &skin, Some("Paragraph Style"), |ui| {
        if metal::row(ui, &skin, &m, Some("styles"), "Style", &style, Accessory::Chevron, true).clicked() {
            let choices = STYLES.iter().map(|(label, id)| (label.to_string(), Act::Run("para.style".into(), json!({"style": id})))).collect();
            app.touch.sheet("Paragraph Style", choices, None);
        }
    });
    let font = st.get("font").and_then(Value::as_str).unwrap_or("").to_string();
    let font_shown = app.previews.font_shown(&font);
    let size = st.get("size").and_then(Value::as_f64);
    let size_text = size.map(|s| if s.fract() == 0.0 { format!("{s:.0} pt") } else { format!("{s} pt") }).unwrap_or_default();
    metal::group(ui, &skin, Some("Font"), |ui| {
        if metal::row(ui, &skin, &m, Some("fonts"), "Font", &font_shown, Accessory::Chevron, true).clicked() {
            font_sheet(app);
        }
        // Size: a row with − and + plates.
        let resp = metal::row(ui, &skin, &m, None, "Size", "", Accessory::None, true);
        let r = resp.rect;
        let plus = Rect::from_min_size(pos2(r.right() - m.target - 8.0, r.top()), vec2(m.target, m.target));
        let minus = plus.translate(vec2(-m.target - 6.0, 0.0));
        ui.painter().text(
            pos2(minus.left() - 12.0, r.center().y),
            egui::Align2::RIGHT_CENTER,
            &size_text,
            crate::theme::regular(14.5),
            skin.row_detail(),
        );
        if metal::button(ui, minus, egui::Id::unique("touch_size_minus"), &skin, &m, Face::Icon("minus"), Shape2::Rounded, true, false).clicked() {
            run(app, "format.shrinkFont", json!({}));
        }
        if metal::button(ui, plus, egui::Id::unique("touch_size_plus"), &skin, &m, Face::Icon("plus"), Shape2::Rounded, true, false).clicked() {
            run(app, "format.growFont", json!({}));
        }
    });
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), m.target), egui::Sense::hover());
    let segs = [
        Segment::icon("bold", flag("bold")),
        Segment::icon("italic", flag("italic")),
        Segment::icon("underline", flag("underline")),
        Segment::icon("strike", flag("strike")),
    ];
    if let Some(i) = metal::segmented(ui, r, egui::Id::unique("touch_biu"), &skin, &m, &segs) {
        run(app, ["format.bold", "format.italic", "format.underline", "format.strike"][i], json!({}));
    }
    ui.add_space(10.0);
    let color = st.get("color").and_then(Value::as_str).unwrap_or("auto").to_string();
    let color_name = COLORS.iter().find(|(_, c)| c.eq_ignore_ascii_case(&color)).map_or("Custom", |(n, _)| n);
    let highlight = st.get("highlight").and_then(Value::as_str).map(str::to_string);
    let highlight_name = match &highlight {
        None => "",
        Some(h) => HIGHLIGHTS.iter().find(|(_, _, hex)| hex.eq_ignore_ascii_case(h)).map_or("None", |(n, _, _)| n),
    };
    metal::group(ui, &skin, Some("Color"), |ui| {
        if metal::row(ui, &skin, &m, Some("fontcolor"), "Text Color", color_name, Accessory::Chevron, true).clicked() {
            let choices = COLORS.iter().map(|(n, c)| (n.to_string(), Act::Run("format.color".into(), json!({"color": c})))).collect();
            app.touch.sheet("Text Color", choices, None);
        }
        if metal::row(ui, &skin, &m, Some("highlight"), "Highlight", highlight_name, Accessory::Chevron, true).clicked() {
            let choices = HIGHLIGHTS.iter().map(|(n, c, _)| (n.to_string(), Act::Run("format.highlight".into(), json!({"color": c})))).collect();
            app.touch.sheet("Highlight", choices, None);
        }
    });
}

/// Fonts: the recently used ones first, then every family.
fn font_sheet(app: &mut WordApp) {
    let mut names: Vec<String> = app.ui.recent_fonts.iter().map(|f| app.previews.font_shown(f)).collect();
    for f in app.previews.families() {
        if !names.contains(&f) {
            names.push(f);
        }
    }
    names.truncate(200);
    let choices = names
        .into_iter()
        .map(|f| {
            let stored = app.previews.font_stored(&f);
            (f, Act::Run("format.font".into(), json!({"name": stored})))
        })
        .collect();
    app.touch.sheet("Font", choices, None);
}

fn paragraph_panel(app: &mut WordApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let rp = app.session.doc.para_at(&app.session.sel.focus).map(|p| app.session.doc.styles.resolve_para(&p.props));
    let align = rp.as_ref().map(|r| r.align.visual(r.bidi)).unwrap_or_default();
    let lists = wordcraft_engine::cmd::para::list_buttons(&app.session.doc, rp.as_ref().and_then(|r| r.numbering));
    {
        use wordcraft_doc::Align as A;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), m.target), egui::Sense::hover());
        let segs = [
            Segment::icon("alignLeft", align == A::Left),
            Segment::icon("alignCenter", align == A::Center),
            Segment::icon("alignRight", align == A::Right),
            Segment::icon("justify", align == A::Justify),
        ];
        if let Some(i) = metal::segmented(ui, r, egui::Id::unique("touch_align"), &skin, &m, &segs) {
            run(app, ["para.alignLeft", "para.alignCenter", "para.alignRight", "para.justify"][i], json!({}));
        }
    }
    ui.add_space(10.0);
    let none = !lists.bullets && !lists.numbering && !lists.multilevel;
    metal::group(ui, &skin, Some("Lists"), |ui| {
        let check = |on: bool| if on { Accessory::Check } else { Accessory::None };
        if metal::row(ui, &skin, &m, None, "None", "", check(none), true).clicked() && !none {
            let id = if lists.numbering { "para.numbering" } else { "para.bullets" };
            run(app, id, json!({"off": true}));
        }
        if metal::row(ui, &skin, &m, Some("bullets"), "Bullets", "", check(lists.bullets), true).clicked() && !lists.bullets {
            run(app, "para.bullets", json!({}));
        }
        if metal::row(ui, &skin, &m, Some("numbering"), "Numbers", "", check(lists.numbering), true).clicked() && !lists.numbering {
            run(app, "para.numbering", json!({}));
        }
        if metal::row(ui, &skin, &m, Some("multilevel"), "Outline", "", check(lists.multilevel), true).clicked() && !lists.multilevel {
            run(app, "para.multilevel", json!({"kind": "legal"}));
        }
    });
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), m.target), egui::Sense::hover());
    let segs = [Segment::icon("outdent", false), Segment::icon("indent", false)];
    if let Some(i) = metal::segmented(ui, r, egui::Id::unique("touch_indent"), &skin, &m, &segs) {
        run(app, ["para.outdent", "para.indent"][i], json!({}));
    }
    ui.add_space(10.0);
    let spacing = match rp.as_ref().map(|r| r.line_spacing) {
        Some(wordcraft_doc::props::LineSpacing::Multiple(x)) => format!("{}", (x * 100.0).round() / 100.0),
        Some(wordcraft_doc::props::LineSpacing::AtLeast(p)) => format!("At least {p} pt"),
        Some(wordcraft_doc::props::LineSpacing::Exactly(p)) => format!("Exactly {p} pt"),
        None => String::new(),
    };
    metal::group(ui, &skin, Some("Spacing"), |ui| {
        if metal::row(ui, &skin, &m, Some("lineSpacing"), "Line Spacing", &spacing, Accessory::Chevron, true).clicked() {
            let choices = [1.0, 1.15, 1.5, 2.0, 2.5, 3.0]
                .iter()
                .map(|v| (format!("{v}"), Act::Run("para.lineSpacing".into(), json!({"value": v}))))
                .collect();
            app.touch.sheet("Line Spacing", choices, None);
        }
    });
}

fn insert_panel(app: &mut WordApp, ui: &mut Ui, phone: bool) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let mut done = false;
    metal::group(ui, &skin, None, |ui| {
        if metal::row(ui, &skin, &m, Some("table"), "Table", "", Accessory::Chevron, true).clicked() {
            let choices = [(2, 2), (3, 3), (4, 4), (2, 5), (3, 5), (4, 8)]
                .iter()
                .map(|(c, r)| (format!("{c} × {r}"), Act::Run("insert.table".into(), json!({"rows": r, "cols": c}))))
                .collect();
            app.touch.sheet("Table: columns × rows", choices, None);
            done = true;
        }
        if metal::row(ui, &skin, &m, Some("picture"), "Picture…", "", Accessory::Chevron, true).clicked() {
            super::act_on(app, Act::Picture);
            done = true;
        }
        if metal::row(ui, &skin, &m, Some("pageBreak"), "Page Break", "", Accessory::None, true).clicked() {
            run(app, "insert.pageBreak", json!({}));
            done = true;
        }
    });
    metal::group(ui, &skin, None, |ui| {
        if metal::row(ui, &skin, &m, Some("footnote"), "Footnote", "", Accessory::None, true).clicked() {
            run(app, "references.footnote", json!({}));
            done = true;
        }
        if metal::row(ui, &skin, &m, Some("newComment"), "Comment", "", Accessory::None, true).clicked() {
            run(app, "review.newComment", json!({}));
            done = true;
        }
        if metal::row(ui, &skin, &m, Some("link"), "Link…", "", Accessory::Chevron, true).clicked() {
            run(app, "insert.link", json!({}));
            done = true;
        }
        if metal::row(ui, &skin, &m, Some("dateTime"), "Date and Time…", "", Accessory::Chevron, true).clicked() {
            run(app, "insert.dateTime", json!({}));
            done = true;
        }
        if metal::row(ui, &skin, &m, Some("equation"), "Equation", "", Accessory::None, true).clicked() {
            run(app, "insert.equation", json!({}));
            done = true;
        }
    });
    // A phone's sheet covers the page: put it away to show what went in.
    if done && phone {
        app.touch.panel = None;
    }
}

/// A File page (Print, Settings, Recover…) under a metal bar with Done.
pub(super) fn backstage(app: &mut WordApp, ui: &mut Ui) {
    let skin = app.touch.skin();
    let m = app.touch.metrics();
    let page = match app.ui.backstage_page.as_str() {
        "print" => "Print",
        "options" => "Settings",
        "recover" => "Recover",
        "info" => "Info",
        "saveAs" => "Save As",
        "export" => "Export",
        "open" => "Open",
        "new" => "New",
        _ => "File",
    };
    egui::Panel::top("touch_backstage_bar").exact_size(m.bar()).show_separator_line(false).frame(egui::Frame::NONE).show(ui, |ui| {
        let r = ui.max_rect();
        metal::bar(ui, r, &skin, true);
        let mut slots = BarSlots::new(r, 6.0);
        let w = metal::button_width(ui, &m, &Face::Text("Done"), Shape2::Rounded);
        if metal::button(ui, slots.right(w), egui::Id::unique("touch_backstage_done"), &skin, &m, Face::Text("Done"), Shape2::Rounded, true, false).clicked() {
            app.ui.backstage = false;
            if !app.has_document() {
                app.ui.backstage_page = "home".into();
                app.ui.backstage = true;
            }
        }
        slots.left(w);
        metal::title(ui, slots.middle(), page, &skin);
    });
    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| {
        crate::backstage::show(app, ui);
    });
}
