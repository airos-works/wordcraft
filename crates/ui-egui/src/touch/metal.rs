//! The Mobile Kit's materials drawn with egui: brushed-metal bars, glossy buttons, segmented
//! controls, engraved titles and grouped table rows, after air/OS's `MobileKit.h` (the iPad's
//! iOS 5 look Amp, Summit and airCal use). The colours come from the host's current skin
//! ([`Skin`]), so a dark panel colour gives graphite bars.

use egui::{Color32, FontId, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, pos2, vec2};

use crate::icons;
use crate::theme::{medium, regular, semibold};

/// The material colours (`BMobileKit::Skin`), straight RGBA.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Skin {
    pub bar_top: Color32,
    pub bar_bottom: Color32,
    pub bar_highlight: Color32,
    pub bar_edge: Color32,
    pub control_top: Color32,
    pub control_bottom: Color32,
    pub control_border: Color32,
    pub control_text: Color32,
    pub control_emboss: Color32,
    pub pressed_top: Color32,
    pub pressed_bottom: Color32,
    pub selected_top: Color32,
    pub selected_bottom: Color32,
    pub selected_text: Color32,
    pub selected_emboss: Color32,
    pub field_background: Color32,
    pub field_border: Color32,
    pub field_text: Color32,
    pub field_placeholder: Color32,
    pub page_top: Color32,
    pub page_bottom: Color32,
    pub page_text: Color32,
    pub page_secondary: Color32,
    /// Graphite (a dark panel colour) rather than aluminium.
    pub dark: bool,
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

impl Skin {
    /// The order a host passes the colours in ([`Skin::from_rgba`]).
    pub const COLORS: usize = 23;

    /// Aluminium, the kit's light material.
    pub fn aluminium() -> Skin {
        Skin {
            bar_top: rgba(230, 231, 233, 255),
            bar_bottom: rgba(168, 170, 175, 255),
            bar_highlight: rgba(255, 255, 255, 210),
            bar_edge: rgba(82, 83, 87, 255),
            control_top: rgba(251, 251, 252, 255),
            control_bottom: rgba(207, 208, 212, 255),
            control_border: rgba(112, 113, 118, 255),
            control_text: rgba(62, 64, 69, 255),
            control_emboss: rgba(255, 255, 255, 190),
            pressed_top: rgba(160, 162, 168, 255),
            pressed_bottom: rgba(198, 200, 205, 255),
            selected_top: rgba(126, 128, 134, 255),
            selected_bottom: rgba(166, 168, 174, 255),
            selected_text: rgba(255, 255, 255, 255),
            selected_emboss: rgba(0, 0, 0, 120),
            field_background: rgba(255, 255, 255, 255),
            field_border: rgba(118, 119, 124, 255),
            field_text: rgba(20, 20, 22, 255),
            field_placeholder: rgba(150, 151, 155, 255),
            page_top: rgba(248, 248, 249, 255),
            page_bottom: rgba(224, 225, 228, 255),
            page_text: rgba(22, 22, 24, 255),
            page_secondary: rgba(108, 110, 115, 255),
            dark: false,
        }
    }

    /// Graphite, the kit's dark material.
    pub fn graphite() -> Skin {
        Skin {
            bar_top: rgba(82, 84, 89, 255),
            bar_bottom: rgba(38, 39, 42, 255),
            bar_highlight: rgba(255, 255, 255, 56),
            bar_edge: rgba(8, 8, 10, 255),
            control_top: rgba(100, 102, 108, 255),
            control_bottom: rgba(58, 60, 64, 255),
            control_border: rgba(16, 16, 18, 255),
            control_text: rgba(228, 229, 232, 255),
            control_emboss: rgba(0, 0, 0, 170),
            pressed_top: rgba(38, 39, 42, 255),
            pressed_bottom: rgba(60, 62, 66, 255),
            selected_top: rgba(26, 27, 30, 255),
            selected_bottom: rgba(48, 50, 54, 255),
            selected_text: rgba(255, 255, 255, 255),
            selected_emboss: rgba(0, 0, 0, 190),
            field_background: rgba(36, 37, 40, 255),
            field_border: rgba(8, 8, 10, 255),
            field_text: rgba(232, 232, 234, 255),
            field_placeholder: rgba(128, 130, 135, 255),
            page_top: rgba(46, 47, 50, 255),
            page_bottom: rgba(28, 29, 31, 255),
            page_text: rgba(236, 236, 238, 255),
            page_secondary: rgba(158, 160, 165, 255),
            dark: true,
        }
    }

    /// A skin from [`Skin::COLORS`] RGBA quadruples in field order (`dark` last, as a flag).
    pub fn from_rgba(c: &[[u8; 4]], dark: bool) -> Option<Skin> {
        let c = |i: usize| c.get(i).map(|[r, g, b, a]| rgba(*r, *g, *b, *a));
        Some(Skin {
            bar_top: c(0)?,
            bar_bottom: c(1)?,
            bar_highlight: c(2)?,
            bar_edge: c(3)?,
            control_top: c(4)?,
            control_bottom: c(5)?,
            control_border: c(6)?,
            control_text: c(7)?,
            control_emboss: c(8)?,
            pressed_top: c(9)?,
            pressed_bottom: c(10)?,
            selected_top: c(11)?,
            selected_bottom: c(12)?,
            selected_text: c(13)?,
            selected_emboss: c(14)?,
            field_background: c(15)?,
            field_border: c(16)?,
            field_text: c(17)?,
            field_placeholder: c(18)?,
            page_top: c(19)?,
            page_bottom: c(20)?,
            page_text: c(21)?,
            page_secondary: c(22)?,
            dark,
        })
    }

    /// The grouped table's background behind its rows (iOS's pinstripe grey, plainer).
    pub fn table_background(&self) -> Color32 {
        if self.dark { rgba(30, 31, 34, 255) } else { rgba(214, 217, 223, 255) }
    }

    /// A grouped table row's fill.
    pub fn row_fill(&self) -> Color32 {
        if self.dark { rgba(48, 49, 53, 255) } else { Color32::WHITE }
    }

    pub fn row_text(&self) -> Color32 {
        if self.dark { rgba(236, 236, 238, 255) } else { rgba(20, 20, 22, 255) }
    }

    pub fn row_detail(&self) -> Color32 {
        if self.dark { rgba(150, 153, 160, 255) } else { rgba(56, 84, 135, 255) }
    }

    pub fn row_separator(&self) -> Color32 {
        if self.dark { rgba(20, 20, 22, 255) } else { rgba(200, 202, 207, 255) }
    }

    /// The blue of a tapped row and of check marks.
    pub fn accent(&self) -> Color32 {
        if self.dark { rgba(96, 164, 255, 255) } else { rgba(36, 112, 226, 255) }
    }
}

impl Default for Skin {
    fn default() -> Skin {
        Skin::aluminium()
    }
}

/// Sizes from the host: the touch target and the visible height of a bar control, in points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Metrics {
    pub target: f32,
    pub control: f32,
}

impl Metrics {
    pub fn new(target: f32) -> Metrics {
        let target = if target.is_finite() { target.clamp(24.0, 160.0) } else { 45.0 };
        Metrics { target, control: (target * 0.693).round() }
    }

    /// The bars' height: a touch target and a little.
    pub fn bar(&self) -> f32 {
        (self.target * 1.1).round()
    }
}

impl Default for Metrics {
    fn default() -> Metrics {
        Metrics::new(45.0)
    }
}

fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let m = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgba_unmultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// Fills a convex outline with a vertical gradient from `top` at `rect`'s top to `bottom`.
fn fill_convex(ui: &Ui, points: &[Pos2], rect: Rect, top: Color32, bottom: Color32) {
    if points.len() < 3 {
        return;
    }
    let at = |y: f32| lerp(top, bottom, if rect.height() > 0.0 { (y - rect.top()) / rect.height() } else { 0.0 });
    let mut mesh = egui::Mesh::default();
    let n = points.len() as f32;
    let centre = points.iter().fold(Pos2::ZERO, |c, p| c + p.to_vec2() / n);
    mesh.colored_vertex(centre, at(centre.y));
    for p in points {
        mesh.colored_vertex(*p, at(p.y));
    }
    let count = points.len() as u32;
    for i in 0..count {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % count);
    }
    ui.painter().add(Shape::mesh(mesh));
}

/// A rounded rectangle's outline, clockwise from the top left.
fn rounded(r: Rect, radius: f32) -> Vec<Pos2> {
    let radius = radius.min(r.width() / 2.0).min(r.height() / 2.0).max(0.0);
    let mut pts = Vec::with_capacity(28);
    let corners = [
        (pos2(r.left() + radius, r.top() + radius), std::f32::consts::PI),
        (pos2(r.right() - radius, r.top() + radius), 1.5 * std::f32::consts::PI),
        (pos2(r.right() - radius, r.bottom() - radius), 0.0),
        (pos2(r.left() + radius, r.bottom() - radius), 0.5 * std::f32::consts::PI),
    ];
    for (c, start) in corners {
        for k in 0..=6 {
            let a = start + (k as f32 / 6.0) * 0.5 * std::f32::consts::PI;
            pts.push(pos2(c.x + radius * a.cos(), c.y + radius * a.sin()));
        }
    }
    pts
}

/// A back button's outline: pointed on the left, rounded on the right.
fn pointed(r: Rect, radius: f32) -> Vec<Pos2> {
    let point = r.height() * 0.36;
    let mut pts = vec![pos2(r.left(), r.center().y), pos2(r.left() + point, r.top())];
    let radius = radius.min(r.height() / 2.0);
    let corners = [(pos2(r.right() - radius, r.top() + radius), 1.5 * std::f32::consts::PI), (pos2(r.right() - radius, r.bottom() - radius), 0.0)];
    for (c, start) in corners {
        for k in 0..=6 {
            let a = start + (k as f32 / 6.0) * 0.5 * std::f32::consts::PI;
            pts.push(pos2(c.x + radius * a.cos(), c.y + radius * a.sin()));
        }
    }
    pts.push(pos2(r.left() + point, r.bottom()));
    pts
}

/// A bar's brushed metal: `top` bars have their dark edge at the bottom (towards the content).
pub fn bar(ui: &Ui, r: Rect, skin: &Skin, top: bool) {
    fill_convex(ui, &[r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom()], r, skin.bar_top, skin.bar_bottom);
    // Fine brushing: faint horizontal streaks.
    let streak = if skin.dark { Color32::from_white_alpha(5) } else { Color32::from_white_alpha(18) };
    let mut y = r.top() + 3.0;
    while y < r.bottom() - 2.0 {
        ui.painter().hline(r.x_range(), y, Stroke::new(1.0, streak));
        y += 4.0;
    }
    let p = ui.painter();
    if top {
        p.hline(r.x_range(), r.top() + 0.5, Stroke::new(1.0, skin.bar_highlight));
        p.hline(r.x_range(), r.bottom() - 0.5, Stroke::new(1.0, skin.bar_edge));
    } else {
        p.hline(r.x_range(), r.top() + 0.5, Stroke::new(1.0, skin.bar_edge));
        p.hline(r.x_range(), r.top() + 1.5, Stroke::new(1.0, skin.bar_highlight));
    }
}

/// Text cut into the material: a highlight (or shadow) a point below it.
pub fn engraved(ui: &Ui, at: Pos2, align: egui::Align2, text: &str, font: FontId, color: Color32, emboss: Color32) -> Rect {
    ui.painter().text(at + vec2(0.0, 1.0), align, text, font.clone(), emboss);
    ui.painter().text(at, align, text, font, color)
}

/// A title engraved into a bar, shortened with an ellipsis to fit `r`.
pub fn title(ui: &Ui, r: Rect, text: &str, skin: &Skin) {
    let font = semibold(15.0);
    let fitted = fit_text(ui, text, &font, r.width());
    engraved(ui, r.center(), egui::Align2::CENTER_CENTER, &fitted, font, skin.control_text, skin.control_emboss);
}

/// `text` shortened with "…" so it is at most `width` wide in `font`.
pub fn fit_text(ui: &Ui, text: &str, font: &FontId, width: f32) -> String {
    let w = |s: &str| ui.painter().layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE).size().x;
    if w(text) <= width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut n = chars.len();
    while n > 1 {
        n -= 1;
        let s: String = chars.iter().take(n).collect::<String>() + "…";
        if w(&s) <= width {
            return s;
        }
    }
    "…".into()
}

/// The shapes of [`button`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape2 {
    /// A rounded plate with a label.
    Rounded,
    /// Pointed on the left, labelled with the page it returns to.
    Back,
    /// A glyph cut into the bar with no plate, glowing while pressed or on.
    Plain,
}

/// What a button shows.
pub enum Face<'a> {
    Text(&'a str),
    Icon(&'a str),
}

/// The width a bar button needs for `face` in `shape`.
pub fn button_width(ui: &Ui, m: &Metrics, face: &Face, shape: Shape2) -> f32 {
    match face {
        Face::Icon(_) => m.target,
        Face::Text(t) => {
            let w = ui.painter().layout_no_wrap(t.to_string(), medium(13.0), Color32::WHITE).size().x;
            let pad = if shape == Shape2::Back { m.control * 0.9 } else { m.control * 0.7 };
            (w + pad).max(m.target).ceil()
        }
    }
}

/// A bar button in `slot` (a touch target tall); the visible plate is a control high.
#[allow(clippy::too_many_arguments)] // the Mobile Kit control's parts, as its C++ constructor takes them
pub fn button(ui: &mut Ui, slot: Rect, id: egui::Id, skin: &Skin, m: &Metrics, face: Face, shape: Shape2, enabled: bool, on: bool) -> Response {
    let resp = ui.interact(slot, id, if enabled { Sense::click() } else { Sense::hover() });
    let pressed = enabled && resp.is_pointer_button_down_on();
    let plate = Rect::from_center_size(slot.center(), vec2(slot.width() - 6.0, m.control.min(slot.height())));
    let dim = |c: Color32| if enabled { c } else { c.gamma_multiply(0.45) };
    let (fg, emboss) = match shape {
        Shape2::Plain => {
            if pressed || on {
                let glow = Rect::from_center_size(slot.center(), vec2(m.control * 1.1, m.control * 1.1));
                ui.painter().circle_filled(glow.center(), glow.width() / 2.0, Color32::from_white_alpha(if skin.dark { 36 } else { 90 }));
            }
            (if on { skin.accent() } else { dim(skin.control_text) }, skin.control_emboss)
        }
        _ => {
            let outline = if shape == Shape2::Back { pointed(plate, 5.0) } else { rounded(plate, 5.0) };
            let (a, b) = if pressed {
                (skin.pressed_top, skin.pressed_bottom)
            } else if on {
                (skin.selected_top, skin.selected_bottom)
            } else {
                (skin.control_top, skin.control_bottom)
            };
            fill_convex(ui, &outline, plate, a, b);
            ui.painter().add(Shape::closed_line(outline, Stroke::new(1.0, skin.control_border)));
            if on || pressed { (skin.selected_text, skin.selected_emboss) } else { (dim(skin.control_text), skin.control_emboss) }
        }
    };
    match face {
        Face::Text(t) => {
            let centre = if shape == Shape2::Back { plate.center() + vec2(plate.height() * 0.15, 0.0) } else { plate.center() };
            engraved(ui, centre, egui::Align2::CENTER_CENTER, t, medium(13.0), fg, emboss);
        }
        Face::Icon(name) => {
            let size = (m.control * 0.62).round();
            let r = Rect::from_center_size(slot.center(), vec2(size, size));
            icons::paint(ui.painter(), r.translate(vec2(0.0, 1.0)), name, emboss, emboss);
            icons::paint(ui.painter(), r, name, fg, if enabled { skin.accent() } else { fg });
        }
    }
    resp
}

/// A segment of [`segmented`].
pub struct Segment<'a> {
    pub label: Option<&'a str>,
    pub icon: Option<&'a str>,
    pub on: bool,
}

impl<'a> Segment<'a> {
    pub fn text(label: &'a str, on: bool) -> Segment<'a> {
        Segment { label: Some(label), icon: None, on }
    }
    pub fn icon(icon: &'a str, on: bool) -> Segment<'a> {
        Segment { label: None, icon: Some(icon), on }
    }
}

/// Glossy segments joined in one plate (`SegmentedControl`): lit segments are `on`; returns the
/// tapped one.
pub fn segmented(ui: &mut Ui, r: Rect, id: egui::Id, skin: &Skin, m: &Metrics, segments: &[Segment]) -> Option<usize> {
    if segments.is_empty() {
        return None;
    }
    let plate = Rect::from_center_size(r.center(), vec2(r.width() - 4.0, m.control.min(r.height())));
    let outline = rounded(plate, 6.0);
    fill_convex(ui, &outline, plate, skin.control_top, skin.control_bottom);
    let w = plate.width() / segments.len() as f32;
    let mut tapped = None;
    for (i, s) in segments.iter().enumerate() {
        let seg = Rect::from_min_size(pos2(plate.left() + w * i as f32, plate.top()), vec2(w, plate.height()));
        let touch = Rect::from_min_max(pos2(seg.left(), r.top()), pos2(seg.right(), r.bottom()));
        let resp = ui.interact(touch, id.with(i), Sense::click());
        let pressed = resp.is_pointer_button_down_on();
        if s.on || pressed {
            let inner = seg.shrink2(vec2(if i == 0 || i + 1 == segments.len() { 0.0 } else { 0.5 }, 0.5));
            let (a, b) = if pressed { (skin.pressed_top, skin.pressed_bottom) } else { (skin.selected_top, skin.selected_bottom) };
            // The end segments keep the plate's rounding.
            let shape = if segments.len() == 1 {
                rounded(inner, 6.0)
            } else if i == 0 {
                let mut p = rounded(inner, 6.0);
                for q in &mut p {
                    if q.x > inner.center().x {
                        q.x = inner.right();
                    }
                }
                p
            } else if i + 1 == segments.len() {
                let mut p = rounded(inner, 6.0);
                for q in &mut p {
                    if q.x < inner.center().x {
                        q.x = inner.left();
                    }
                }
                p
            } else {
                vec![inner.left_top(), inner.right_top(), inner.right_bottom(), inner.left_bottom()]
            };
            fill_convex(ui, &shape, inner, a, b);
        }
        if i > 0 {
            ui.painter().vline(seg.left(), plate.y_range(), Stroke::new(1.0, skin.control_border));
        }
        let (fg, emboss) = if s.on || pressed { (skin.selected_text, skin.selected_emboss) } else { (skin.control_text, skin.control_emboss) };
        if let Some(icon) = s.icon {
            let size = (m.control * 0.6).round();
            let ir = Rect::from_center_size(seg.center(), vec2(size, size));
            icons::paint(ui.painter(), ir, icon, fg, fg);
        }
        if let Some(label) = s.label {
            let font = medium(13.0);
            let text = fit_text(ui, label, &font, seg.width() - 6.0);
            engraved(ui, seg.center(), egui::Align2::CENTER_CENTER, &text, font, fg, emboss);
        }
        if resp.clicked() {
            tapped = Some(i);
        }
    }
    ui.painter().add(Shape::closed_line(outline, Stroke::new(1.0, skin.control_border)));
    tapped
}

/// What sits at the end of a [`row`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accessory {
    None,
    Chevron,
    Check,
}

/// One row of a grouped table (`TableRow`): an optional icon, a title, a value or detail on the
/// right and an accessory. Returns the row's response (a tap highlights it).
#[allow(clippy::too_many_arguments)] // a TableRow's parts
pub fn row(ui: &mut Ui, skin: &Skin, m: &Metrics, icon: Option<&str>, title: &str, value: &str, accessory: Accessory, enabled: bool) -> Response {
    let width = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(width, m.target), if enabled { Sense::click() } else { Sense::hover() });
    let fill = if enabled && resp.is_pointer_button_down_on() { skin.accent() } else { skin.row_fill() };
    ui.painter().rect_filled(r, 0.0, fill);
    let pressed = enabled && resp.is_pointer_button_down_on();
    let text = if !enabled {
        skin.row_text().gamma_multiply(0.4)
    } else if pressed {
        Color32::WHITE
    } else {
        skin.row_text()
    };
    let mut x = r.left() + 14.0;
    if let Some(icon) = icon {
        let size = (m.control * 0.66).round();
        let ir = Rect::from_min_size(pos2(x, r.center().y - size / 2.0), vec2(size, size));
        icons::paint(ui.painter(), ir, icon, text, if pressed { Color32::WHITE } else { skin.accent() });
        x += size + 12.0;
    }
    let mut right = r.right() - 14.0;
    match accessory {
        Accessory::Chevron => {
            let c = pos2(right - 4.0, r.center().y);
            let s = 5.0;
            ui.painter().add(Shape::line(
                vec![c + vec2(-s * 0.6, -s), c + vec2(s * 0.4, 0.0), c + vec2(-s * 0.6, s)],
                Stroke::new(2.0, if pressed { Color32::WHITE } else { skin.row_detail() }),
            ));
            right -= 18.0;
        }
        Accessory::Check => {
            let c = pos2(right - 7.0, r.center().y);
            ui.painter().add(Shape::line(
                vec![c + vec2(-7.0, 0.0), c + vec2(-2.0, 5.0), c + vec2(7.0, -6.0)],
                Stroke::new(2.5, if pressed { Color32::WHITE } else { skin.accent() }),
            ));
            right -= 24.0;
        }
        Accessory::None => {}
    }
    let mut value_w = 0.0;
    if !value.is_empty() {
        let font = regular(14.5);
        let max = ((right - x) * 0.55).max(40.0);
        let v = fit_text(ui, value, &font, max);
        let rect = ui.painter().text(
            pos2(right, r.center().y),
            egui::Align2::RIGHT_CENTER,
            v,
            font,
            if pressed { Color32::WHITE } else { skin.row_detail() },
        );
        value_w = rect.width() + 10.0;
    }
    let font = regular(15.5);
    let t = fit_text(ui, title, &font, (right - value_w - x).max(20.0));
    ui.painter().text(pos2(x, r.center().y), egui::Align2::LEFT_CENTER, t, font, text);
    resp
}

/// A two-line row: a title and a detail line below it (a recent document and its folder).
pub fn row2(ui: &mut Ui, skin: &Skin, m: &Metrics, icon: Option<&str>, title: &str, detail: &str) -> Response {
    let width = ui.available_width();
    let (r, resp) = ui.allocate_exact_size(vec2(width, (m.target * 1.25).round()), Sense::click());
    let pressed = resp.is_pointer_button_down_on();
    ui.painter().rect_filled(r, 0.0, if pressed { skin.accent() } else { skin.row_fill() });
    let fg = if pressed { Color32::WHITE } else { skin.row_text() };
    let dim = if pressed { Color32::WHITE } else { skin.row_detail() };
    let mut x = r.left() + 14.0;
    if let Some(icon) = icon {
        let size = (m.control * 0.8).round();
        let ir = Rect::from_min_size(pos2(x, r.center().y - size / 2.0), vec2(size, size));
        icons::paint(ui.painter(), ir, icon, fg, if pressed { Color32::WHITE } else { skin.accent() });
        x += size + 12.0;
    }
    let right = r.right() - 30.0;
    let c = pos2(r.right() - 18.0, r.center().y);
    ui.painter().add(Shape::line(
        vec![c + vec2(-3.0, -5.0), c + vec2(2.0, 0.0), c + vec2(-3.0, 5.0)],
        Stroke::new(2.0, if pressed { Color32::WHITE } else { skin.row_detail() }),
    ));
    let title_font = semibold(15.0);
    let detail_font = regular(12.5);
    let t = fit_text(ui, title, &title_font, right - x);
    let d = fit_text(ui, detail, &detail_font, right - x);
    ui.painter().text(pos2(x, r.center().y - 1.0), egui::Align2::LEFT_BOTTOM, t, title_font, fg);
    ui.painter().text(pos2(x, r.center().y + 2.0), egui::Align2::LEFT_TOP, d, detail_font, dim);
    resp
}

/// A grouped section: an optional heading, then rows in a rounded card with separators.
pub fn group<R>(ui: &mut Ui, skin: &Skin, heading: Option<&str>, add: impl FnOnce(&mut Ui) -> R) -> R {
    if let Some(h) = heading {
        ui.add_space(6.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
        let color = if skin.dark { Color32::from_gray(170) } else { rgba(76, 86, 108, 255) };
        engraved(ui, pos2(r.left() + 14.0, r.bottom() - 4.0), egui::Align2::LEFT_BOTTOM, h, semibold(13.5), color, skin.control_emboss);
    }
    let where_ = ui.painter().add(Shape::Noop);
    let inner = ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 1.0;
        add(ui)
    });
    let r = inner.response.rect;
    ui.painter().set(where_, Shape::rect_filled(r.expand(0.5), 9.0, skin.row_separator()));
    // Round the card's corners over the rows' square ones.
    let bg = skin.table_background();
    let corner = |c: Pos2, dx: f32, dy: f32| {
        let mut pts = vec![c];
        for k in 0..=6 {
            let a = (k as f32 / 6.0) * 0.5 * std::f32::consts::PI;
            pts.push(c + vec2(dx * (9.0 - 9.0 * a.sin()), dy * (9.0 - 9.0 * a.cos())));
        }
        pts
    };
    let r = r.expand(0.5);
    for (c, dx, dy) in [(r.left_top(), 1.0, 1.0), (r.right_top(), -1.0, 1.0), (r.left_bottom(), 1.0, -1.0), (r.right_bottom(), -1.0, -1.0)] {
        let pts = corner(c, dx, dy);
        let mut mesh = egui::Mesh::default();
        for p in &pts {
            mesh.colored_vertex(*p, bg);
        }
        for i in 1..pts.len() as u32 - 1 {
            mesh.add_triangle(0, i, i + 1);
        }
        ui.painter().add(Shape::mesh(mesh));
    }
    ui.painter().add(Shape::rect_stroke(r, 9.0, Stroke::new(1.0, skin.row_separator()), egui::StrokeKind::Inside));
    ui.add_space(10.0);
    inner.inner
}

/// A thin handle at the top of a bottom sheet.
pub fn grabber(ui: &Ui, top_centre: Pos2, skin: &Skin) {
    let r = Rect::from_center_size(top_centre + vec2(0.0, 7.0), vec2(38.0, 5.0));
    ui.painter().rect_filled(r, 2.5, if skin.dark { Color32::from_gray(110) } else { Color32::from_gray(150) });
}

/// The left and right edges still free in a bar, for placing buttons from both ends.
pub struct BarSlots {
    pub rect: Rect,
    left: f32,
    right: f32,
}

impl BarSlots {
    pub fn new(rect: Rect, inset: f32) -> BarSlots {
        BarSlots { rect, left: rect.left() + inset, right: rect.right() - inset }
    }
    pub fn left(&mut self, w: f32) -> Rect {
        let r = Rect::from_min_max(pos2(self.left, self.rect.top()), pos2(self.left + w, self.rect.bottom()));
        self.left += w + 2.0;
        r
    }
    pub fn right(&mut self, w: f32) -> Rect {
        let r = Rect::from_min_max(pos2(self.right - w, self.rect.top()), pos2(self.right, self.rect.bottom()));
        self.right -= w + 2.0;
        r
    }
    /// What is left between the two ends, kept centred on the bar when there is room.
    pub fn middle(&self) -> Rect {
        let half = (self.rect.center().x - self.left).min(self.right - self.rect.center().x);
        if half > 60.0 {
            Rect::from_min_max(pos2(self.rect.center().x - half, self.rect.top()), pos2(self.rect.center().x + half, self.rect.bottom()))
        } else {
            Rect::from_min_max(pos2(self.left, self.rect.top()), pos2(self.right.max(self.left), self.rect.bottom()))
        }
    }
}
