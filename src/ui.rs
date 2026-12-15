//! Palette (from the original's design tokens, light and dark) and small reusable widgets.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Margin, Pos2, Rect, Response, RichText, Sense, Shape, Stroke, StrokeKind,
    Ui, Vec2,
};

pub fn hsl(h: f32, s: f32, l: f32) -> Color32 {
    let (s, l) = (s / 100.0, l / 100.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = (h % 360.0) / 60.0;
    let x = c * (1.0 - ((hp % 2.0) - 1.0).abs());
    let (r, g, b) = match hp as i32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let m = l - c / 2.0;
    let f = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(f(r), f(g), f(b))
}

#[derive(Clone, Copy)]
pub struct Pal {
    pub dark: bool,
    pub bg: Color32,
    pub bg2: Color32,
    pub sidebar: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub surface_active: Color32,
    pub hero: Color32,
    pub input: Color32,
    pub border: Color32,
    pub border_strong: Color32,
    pub text: Color32,
    pub text2: Color32,
    pub text3: Color32,
    pub disabled: Color32,
    pub primary: Color32,
    pub primary_hover: Color32,
    pub primary_subtle: Color32,
    pub primary_ink: Color32,
    pub success: Color32,
    pub success_subtle: Color32,
    pub success_ink: Color32,
    pub warning: Color32,
    pub warning_subtle: Color32,
    pub warning_ink: Color32,
    pub danger: Color32,
    pub danger_subtle: Color32,
    pub danger_ink: Color32,
    pub high: Color32,
    pub booster: Color32,
    pub chart3: Color32,
    pub chart5: Color32,
}

impl Pal {
    pub fn new(dark: bool) -> Self {
        if dark {
            Pal {
                dark,
                bg: hsl(210.0, 11.0, 7.0),
                bg2: hsl(220.0, 12.0, 10.0),
                sidebar: hsl(220.0, 11.0, 11.0),
                surface: hsl(218.0, 11.0, 15.0),
                surface_hover: hsl(218.0, 12.0, 18.0),
                surface_active: hsl(219.0, 13.0, 22.0),
                hero: hsl(219.0, 13.0, 22.0),
                input: hsl(218.0, 13.0, 12.0),
                border: hsl(217.0, 11.0, 20.0),
                border_strong: hsl(218.0, 10.0, 30.0),
                text: hsl(216.0, 24.0, 96.0),
                text2: hsl(218.0, 11.0, 73.0),
                text3: hsl(218.0, 8.0, 56.0),
                disabled: hsl(217.0, 9.0, 40.0),
                primary: hsl(217.0, 90.0, 61.0),
                primary_hover: hsl(216.0, 91.0, 66.0),
                primary_subtle: hsl(215.0, 50.0, 23.0),
                primary_ink: hsl(217.0, 90.0, 70.0),
                success: hsl(146.0, 58.0, 50.0),
                success_subtle: hsl(152.0, 44.0, 16.0),
                success_ink: hsl(146.0, 58.0, 50.0),
                warning: hsl(39.0, 87.0, 62.0),
                warning_subtle: hsl(36.0, 41.0, 19.0),
                warning_ink: hsl(39.0, 87.0, 62.0),
                danger: hsl(356.0, 83.0, 65.0),
                danger_subtle: hsl(349.0, 30.0, 21.0),
                danger_ink: hsl(356.0, 83.0, 72.0),
                high: hsl(24.0, 92.0, 62.0),
                booster: hsl(302.0, 100.0, 73.0),
                chart3: hsl(195.0, 85.0, 55.0),
                chart5: hsl(258.0, 78.0, 68.0),
            }
        } else {
            Pal {
                dark,
                bg: hsl(216.0, 29.0, 97.0),
                bg2: hsl(214.0, 24.0, 94.0),
                sidebar: Color32::WHITE,
                surface: Color32::WHITE,
                surface_hover: hsl(216.0, 45.0, 98.0),
                surface_active: hsl(219.0, 70.0, 96.0),
                hero: Color32::WHITE,
                input: Color32::WHITE,
                border: hsl(217.0, 20.0, 91.0),
                border_strong: hsl(216.0, 21.0, 82.0),
                text: hsl(220.0, 21.0, 11.0),
                text2: hsl(219.0, 13.0, 40.0),
                text3: hsl(217.0, 10.0, 53.0),
                disabled: hsl(217.0, 13.0, 68.0),
                primary: hsl(217.0, 90.0, 61.0),
                primary_hover: hsl(216.0, 91.0, 66.0),
                primary_subtle: hsl(218.0, 100.0, 95.0),
                primary_ink: hsl(217.0, 90.0, 48.0),
                success: hsl(146.0, 58.0, 50.0),
                success_subtle: hsl(142.0, 58.0, 94.0),
                success_ink: hsl(146.0, 58.0, 30.0),
                warning: hsl(39.0, 87.0, 62.0),
                warning_subtle: hsl(41.0, 100.0, 93.0),
                warning_ink: hsl(39.0, 87.0, 30.0),
                danger: hsl(356.0, 83.0, 65.0),
                danger_subtle: hsl(354.0, 83.0, 95.0),
                danger_ink: hsl(356.0, 83.0, 43.0),
                high: hsl(24.0, 92.0, 57.0),
                booster: hsl(302.0, 100.0, 73.0),
                chart3: hsl(199.0, 82.0, 45.0),
                chart5: hsl(262.0, 58.0, 56.0),
            }
        }
    }

    pub fn apply(&self, ctx: &egui::Context) {
        let mut v = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.panel_fill = self.bg;
        v.window_fill = self.surface;
        v.extreme_bg_color = self.input;
        v.faint_bg_color = self.bg2;
        v.override_text_color = Some(self.text);
        v.hyperlink_color = self.primary_ink;
        v.selection.bg_fill = self.primary.gamma_multiply(0.45);
        v.selection.stroke = Stroke::new(1.0, self.primary);
        v.window_corner_radius = CornerRadius::same(16);
        v.window_stroke = Stroke::new(1.0, self.border);
        v.menu_corner_radius = CornerRadius::same(10);
        let w = &mut v.widgets;
        w.noninteractive.bg_fill = self.surface;
        w.noninteractive.weak_bg_fill = self.surface;
        w.noninteractive.bg_stroke = Stroke::new(1.0, self.border);
        w.noninteractive.fg_stroke = Stroke::new(1.0, self.text2);
        for (st, fill) in [
            (&mut w.inactive, self.surface_hover),
            (&mut w.hovered, self.surface_active),
            (&mut w.active, self.surface_active),
            (&mut w.open, self.surface_active),
        ] {
            st.bg_fill = fill;
            st.weak_bg_fill = fill;
            st.bg_stroke = Stroke::new(1.0, self.border);
            st.fg_stroke = Stroke::new(1.0, self.text);
            st.corner_radius = CornerRadius::same(10);
        }
        w.hovered.bg_stroke = Stroke::new(1.0, self.border_strong);
        ctx.set_visuals(v);
        ctx.global_style_mut(|s| {
            s.spacing.item_spacing = Vec2::new(8.0, 8.0);
            s.spacing.button_padding = Vec2::new(12.0, 6.0);
            s.spacing.interact_size.y = 30.0;
            s.text_styles.insert(egui::TextStyle::Body, FontId::proportional(14.0));
            s.text_styles.insert(egui::TextStyle::Button, FontId::proportional(14.0));
            s.text_styles.insert(egui::TextStyle::Small, FontId::proportional(12.0));
            s.text_styles.insert(egui::TextStyle::Heading, FontId::proportional(26.0));
        });
    }
}

/// Card: 16px radius, 1px border, the original's soft card shadow.
pub fn card<R>(ui: &mut Ui, p: &Pal, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(16))
        .inner_margin(Margin::same(20))
        .shadow(card_shadow(p))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

pub fn card_shadow(p: &Pal) -> egui::epaint::Shadow {
    if p.dark {
        egui::epaint::Shadow { offset: [0, 8], blur: 18, spread: 0, color: Color32::from_black_alpha(70) }
    } else {
        egui::epaint::Shadow { offset: [0, 6], blur: 16, spread: 0, color: Color32::from_rgba_unmultiplied(15, 23, 42, 22) }
    }
}

pub fn card_tinted<R>(ui: &mut Ui, fill: Color32, stroke: Color32, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add(ui)
        })
        .inner
}

fn bold_font(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("bold".into()))
}

/// Page header as in the original: 24px semibold title, 13px muted subtitle, divider below.
pub fn page_header(ui: &mut Ui, p: &Pal, title: &str, subtitle: &str) {
    ui.add_space(2.0);
    ui.label(RichText::new(title).font(bold_font(24.0)).color(p.text));
    ui.add_space(2.0);
    ui.label(RichText::new(subtitle).size(13.0).color(p.text2));
    ui.add_space(18.0);
    let w = ui.available_width();
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, 1.0), Sense::hover());
    ui.painter().rect_filled(r, 0, p.border);
    ui.add_space(22.0);
}

/// 11px uppercase label with wide tracking ("label-micro").
pub fn section_label(ui: &mut Ui, p: &Pal, text: &str) {
    let spaced: String = text.to_uppercase().chars().flat_map(|c| [c, '\u{200A}']).collect();
    ui.label(RichText::new(spaced).font(bold_font(11.0)).color(p.text3));
}

pub fn title(ui: &mut Ui, p: &Pal, text: &str) {
    ui.label(RichText::new(text).font(bold_font(15.0)).color(p.text));
}

pub fn muted(ui: &mut Ui, p: &Pal, text: &str) -> Response {
    ui.label(RichText::new(text).size(13.0).color(p.text2))
}

pub fn faint(ui: &mut Ui, p: &Pal, text: &str) -> Response {
    ui.label(RichText::new(text).size(12.0).color(p.text3))
}

// ---------------------------------------------------------------- motion

/// A spring like the original's framer-motion springs (stiffness/damping, mass 1).
/// Returns the animated value; keeps repainting until it settles.
pub fn spring(ctx: &egui::Context, id: egui::Id, target: f32, stiffness: f32, damping: f32) -> f32 {
    let dt = ctx.input(|i| i.stable_dt).clamp(1.0 / 240.0, 1.0 / 30.0);
    let (mut x, mut v) = ctx.data(|d| d.get_temp::<(f32, f32)>(id)).unwrap_or((target, 0.0));
    // a few sub-steps keep the integration stable
    let steps = 4;
    let h = dt / steps as f32;
    for _ in 0..steps {
        let a = -stiffness * (x - target) - damping * v;
        v += a * h;
        x += v * h;
    }
    if (x - target).abs() < 0.05 && v.abs() < 0.5 {
        x = target;
        v = 0.0;
    } else {
        ctx.request_repaint();
    }
    ctx.data_mut(|d| d.insert_temp(id, (x, v)));
    x
}

/// cubic-bezier(.16,1,.3,1)-like ease-out used for the page entrance.
pub fn ease_out_expo(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t).powi(4)
}

/// Gradient-free version of the original's `bg-gradient-primary` (action-primary).
pub fn action_primary() -> Color32 {
    hsl(217.0, 80.0, 48.0)
}

#[derive(Clone, Copy, PartialEq)]
pub enum Tone {
    Primary,
    Outline,
    Danger,
}

/// Animated button: lifts 2px on hover, brightens, glows; presses down to 97%.
pub fn button(ui: &mut Ui, p: &Pal, text: &str, tone: Tone, enabled: bool, height: f32, pill: bool) -> Response {
    let fg = match tone {
        Tone::Outline => p.text,
        _ => Color32::WHITE,
    };
    let galley = ui.painter().layout_no_wrap(text.to_string(), bold_font(13.5), fg);
    let pad = if pill { 24.0 } else { 14.0 };
    let size = Vec2::new(galley.size().x + pad * 2.0, height);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let ctx = ui.ctx().clone();
    let hov = ctx.animate_bool_with_time(resp.id.with("hov"), enabled && resp.hovered(), 0.2);
    let press = ctx.animate_bool_with_time(resp.id.with("press"), enabled && resp.is_pointer_button_down_on(), 0.08);
    let lift = if tone == Tone::Outline { 0.0 } else { -2.0 * hov * (1.0 - press) };
    let scale = 1.0 - 0.03 * press;
    let r = egui::Rect::from_center_size(rect.center() + Vec2::new(0.0, lift), rect.size() * scale);
    let radius = if pill { CornerRadius::same(255) } else { CornerRadius::same(8) };
    let painter = ui.painter();
    let alpha = if enabled { 1.0 } else { 0.45 };
    match tone {
        Tone::Primary | Tone::Danger => {
            let base = if tone == Tone::Primary { action_primary() } else { p.danger };
            let glow = if tone == Tone::Primary { p.primary } else { p.danger };
            if enabled {
                let sh = egui::epaint::Shadow { offset: [0, (6.0 + 6.0 * hov) as i8], blur: (14.0 + 10.0 * hov) as u8, spread: 0, color: glow.gamma_multiply(0.35 + 0.3 * hov) };
                painter.add(sh.as_shape(r.shrink(4.0), radius));
            }
            let fill = lerp_color(base, Color32::WHITE, 0.10 * hov).gamma_multiply(alpha);
            painter.rect_filled(r, radius, fill);
        }
        Tone::Outline => {
            let fill = lerp_color(p.surface_hover, p.surface_active, hov).gamma_multiply(alpha);
            painter.rect_filled(r, radius, fill);
            painter.rect_stroke(r, radius, Stroke::new(1.0, lerp_color(p.border, p.border_strong, hov)), StrokeKind::Inside);
        }
    }
    let gsize = galley.size();
    painter.galley(r.center() - gsize / 2.0, galley, fg.gamma_multiply(alpha));
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Primary call-to-action (rounded, lifts on hover).
pub fn primary_btn(ui: &mut Ui, p: &Pal, text: &str, enabled: bool) -> Response {
    button(ui, p, text, Tone::Primary, enabled, 36.0, false)
}

/// Big pill CTA (the original's PillButton: 44px, fully rounded).
pub fn pill_btn(ui: &mut Ui, p: &Pal, text: &str, enabled: bool) -> Response {
    button(ui, p, text, Tone::Primary, enabled, 44.0, true)
}

pub fn ghost_btn(ui: &mut Ui, p: &Pal, text: &str, enabled: bool) -> Response {
    button(ui, p, text, Tone::Outline, enabled, 34.0, false)
}

pub fn danger_btn(ui: &mut Ui, p: &Pal, text: &str, enabled: bool) -> Response {
    button(ui, p, text, Tone::Danger, enabled, 34.0, false)
}

pub fn pill(ui: &mut Ui, text: &str, fg: Color32, bg: Color32) -> Response {
    let galley = ui.painter().layout_no_wrap(text.to_string(), bold_font(11.0), fg);
    let size = galley.size() + Vec2::new(14.0, 6.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(6), bg);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp
}

/// Switch as in the original: 36x20 track, 16px thumb, primary when on, 150ms.
pub fn switch(ui: &mut Ui, p: &Pal, on: bool, enabled: bool) -> Response {
    let size = Vec2::new(36.0, 20.0);
    let (rect, resp) = ui.allocate_exact_size(size, if enabled { Sense::click() } else { Sense::hover() });
    let t = ui.ctx().animate_bool_with_time(resp.id, on, 0.15);
    let hov = ui.ctx().animate_bool_with_time(resp.id.with("h"), resp.hovered() && enabled, 0.15);
    let on_col = lerp_color(p.primary, p.primary_hover, hov);
    let mut bg = lerp_color(p.surface_active, on_col, t);
    if !enabled {
        bg = bg.gamma_multiply(0.45);
    }
    ui.painter().rect_filled(rect, CornerRadius::same(10), bg);
    let x = egui::lerp(rect.left() + 10.0..=rect.right() - 10.0, t);
    ui.painter().circle_filled(Pos2::new(x, rect.center().y + 0.5), 8.0, Color32::from_black_alpha(40));
    ui.painter().circle_filled(Pos2::new(x, rect.center().y), 8.0, Color32::WHITE);
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgb(f(a.r(), b.r()), f(a.g(), b.g()), f(a.b(), b.b()))
}

/// `n` panels side by side when each can be at least `min_w` wide; otherwise in rows of as many as
/// fit (4 panels become 2 x 2, then one per row). `add(ui, i)` fills panel `i`.
pub fn responsive_columns(ui: &mut Ui, n: usize, min_w: f32, mut add: impl FnMut(&mut Ui, usize)) {
    let gap = ui.spacing().item_spacing.x;
    let w = ui.available_width();
    let mut per_row = (((w + gap) / (min_w + gap)).floor() as usize).clamp(1, n);
    // even rows: never 3 + 1
    while n % per_row != 0 {
        per_row -= 1;
    }
    let mut i = 0;
    while i < n {
        ui.columns(per_row, |cols| {
            for (j, col) in cols.iter_mut().enumerate() {
                add(col, i + j);
            }
        });
        i += per_row;
        if i < n {
            ui.add_space(gap.max(10.0));
        }
    }
}

/// The two ends of a gauge's gradient. The brand blue gets the logo's own gradient (light cyan to
/// deep blue); other colors (green, amber, red...) go from a lighter to a deeper shade of themselves.
pub fn gauge_colors(p: &Pal, color: Color32) -> (Color32, Color32) {
    if color == p.primary {
        (Color32::from_rgb(56, 200, 255), Color32::from_rgb(29, 78, 216))
    } else {
        (lerp_color(color, Color32::WHITE, 0.32), lerp_color(color, Color32::BLACK, 0.16))
    }
}

/// Color at `pos` of a diagonal gradient over `area` (top-left `a` to bottom-right `b`), as in the logo.
fn diagonal(area: Rect, a: Color32, b: Color32, pos: Pos2) -> Color32 {
    let t = ((pos.x - area.left()) + (pos.y - area.top())) / (area.width() + area.height()).max(1.0);
    lerp_color(a, b, t.clamp(0.0, 1.0))
}

/// A band along the centerline `pts` (each with its unit normal), `width` wide, with round ends
/// and the logo's diagonal gradient over `area`. It is tessellated as one shape with its own
/// soft edge, so the round ends join the band without any seam.
fn gradient_stroke(painter: &egui::Painter, pts: &[Pos2], normals: &[Vec2], width: f32, area: Rect, a: Color32, b: Color32) {
    let n = pts.len();
    if n == 0 {
        return;
    }
    let h = width / 2.0;
    let col = |q: Pos2| diagonal(area, a, b, q);
    if n < 2 || (pts[n - 1] - pts[0]).length() < 0.01 {
        painter.circle_filled(pts[0], h, col(pts[0]));
        return;
    }
    let feather = 1.0 / painter.ctx().pixels_per_point();
    // the outline, walked once around: outer side, end cap, inner side backwards, start cap
    let mut ring: Vec<(Pos2, Vec2)> = Vec::new();
    let cap = |center: Pos2, from: Vec2, toward: Vec2, out: &mut Vec<(Pos2, Vec2)>| {
        let m = 14;
        for k in 1..m {
            let f = std::f32::consts::PI * k as f32 / m as f32;
            let u = from * f.cos() + toward * f.sin();
            out.push((center + u * h, u));
        }
    };
    for i in 0..n {
        ring.push((pts[i] + normals[i] * h, normals[i]));
    }
    let t_end = (pts[n - 1] - pts[n - 2]).normalized();
    cap(pts[n - 1], normals[n - 1], t_end, &mut ring);
    for i in (0..n).rev() {
        ring.push((pts[i] - normals[i] * h, -normals[i]));
    }
    let t0 = (pts[1] - pts[0]).normalized();
    cap(pts[0], -normals[0], -t0, &mut ring);

    let mut mesh = egui::Mesh::default();
    // solid body: the band as quads, each cap as a fan around its center
    for i in 0..n {
        mesh.colored_vertex(pts[i] + normals[i] * (h - feather / 2.0), col(pts[i] + normals[i] * h));
        mesh.colored_vertex(pts[i] - normals[i] * (h - feather / 2.0), col(pts[i] - normals[i] * h));
    }
    for i in 0..n as u32 - 1 {
        let (o0, i0, o1, i1) = (2 * i, 2 * i + 1, 2 * i + 2, 2 * i + 3);
        mesh.add_triangle(o0, o1, i1);
        mesh.add_triangle(o0, i1, i0);
    }
    for (center, from, toward) in [(pts[n - 1], normals[n - 1], t_end), (pts[0], -normals[0], -t0)] {
        let c_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(center, col(center));
        let m = 14;
        for k in 0..=m {
            let f = std::f32::consts::PI * k as f32 / m as f32;
            let u = from * f.cos() + toward * f.sin();
            mesh.colored_vertex(center + u * (h - feather / 2.0), col(center + u * h));
        }
        for k in 0..m as u32 {
            mesh.add_triangle(c_idx, c_idx + 1 + k, c_idx + 2 + k);
        }
    }
    // soft edge all around: from the solid color to transparent over one pixel
    let base = mesh.vertices.len() as u32;
    for (q, nrm) in &ring {
        let c = col(*q);
        mesh.colored_vertex(*q - *nrm * (feather / 2.0), c);
        mesh.colored_vertex(*q + *nrm * (feather / 2.0), Color32::TRANSPARENT);
    }
    let len = ring.len() as u32;
    for j in 0..len {
        let k = (j + 1) % len;
        let (a0, a1, b0, b1) = (base + 2 * j, base + 2 * j + 1, base + 2 * k, base + 2 * k + 1);
        mesh.add_triangle(a0, b0, b1);
        mesh.add_triangle(a0, b1, a1);
    }
    painter.add(Shape::mesh(mesh));
}

/// Strength of the soft shadow under gauges (stronger on the dark theme, where it must show).
fn shadow_alpha(p: &Pal) -> f32 {
    if p.dark { 0.55 } else { 0.16 }
}

/// A soft, blurred shadow along a circle, in place of a solid track: darkest along the circle
/// and fading out on both sides, slightly below it like a real shadow.
fn soft_ring(painter: &egui::Painter, p: &Pal, c: Pos2, r: f32, th: f32) {
    let c = c + Vec2::new(0.0, th * 0.22);
    let sigma = th * 0.75;
    let reach = th * 1.7;
    let rows = 14;
    let segs = 160;
    let peak = shadow_alpha(p);
    let mut mesh = egui::Mesh::default();
    for s in 0..=segs {
        let ang = std::f32::consts::TAU * s as f32 / segs as f32;
        let d = Vec2::new(ang.cos(), ang.sin());
        for k in 0..=rows {
            let off = -reach + 2.0 * reach * k as f32 / rows as f32;
            let a = peak * (-(off / sigma).powi(2)).exp();
            mesh.colored_vertex(c + d * (r + off), Color32::from_black_alpha((a * 255.0) as u8));
        }
    }
    let w = rows as u32 + 1;
    for s in 0..segs as u32 {
        for k in 0..rows as u32 {
            let (a0, a1, b0, b1) = (s * w + k, s * w + k + 1, (s + 1) * w + k, (s + 1) * w + k + 1);
            mesh.add_triangle(a0, b0, b1);
            mesh.add_triangle(a0, b1, a1);
        }
    }
    painter.add(Shape::mesh(mesh));
}

/// Progress bar: a soft shadow for the track and a rounded fill in the logo's gradient.
pub fn progress(ui: &mut Ui, p: &Pal, frac: f32, color: Color32, height: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    let r = (height / 2.0).round() as u8;
    let painter = ui.painter();
    let shadow = egui::epaint::Shadow {
        offset: [0, (height * 0.25).round() as i8],
        blur: (height * 1.6).round().clamp(4.0, 30.0) as u8,
        spread: 0,
        color: Color32::from_black_alpha((shadow_alpha(p) * 255.0) as u8),
    };
    painter.add(shadow.as_shape(rect.shrink2(Vec2::new(height * 0.2, 0.0)), CornerRadius::same(r)));
    let frac = frac.clamp(0.0, 1.0);
    if frac > 0.0 {
        let (a, b) = gauge_colors(p, color);
        let y = rect.center().y;
        let x0 = rect.left() + height / 2.0;
        let x1 = (rect.left() + w * frac - height / 2.0).max(x0);
        let pts = [Pos2::new(x0, y), Pos2::new(x1, y)];
        let up = Vec2::new(0.0, -1.0);
        gradient_stroke(painter, &pts, &[up, up], height, rect, a, b);
    }
}

/// Ring gauge with a big number in the middle, drawn like the logo: a soft track and an arc with
/// round ends in a diagonal gradient.
pub fn ring(ui: &mut Ui, p: &Pal, size: f32, frac: f32, color: Color32, big: &str, small: &str) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    let c = rect.center();
    let th = (size * 0.085).max(6.0);
    let r = size / 2.0 - th / 2.0 - 2.0;
    let painter = ui.painter();
    soft_ring(painter, p, c, r, th);
    let frac = frac.clamp(0.0, 1.0);
    if frac > 0.002 {
        let (a, b) = gauge_colors(p, color);
        let n = ((frac * 160.0) as usize).max(2);
        let dirs: Vec<Vec2> = (0..=n)
            .map(|i| {
                let ang = -std::f32::consts::FRAC_PI_2 + frac * std::f32::consts::TAU * i as f32 / n as f32;
                Vec2::new(ang.cos(), ang.sin())
            })
            .collect();
        let pts: Vec<Pos2> = dirs.iter().map(|d| c + *d * r).collect();
        let area = Rect::from_center_size(c, Vec2::splat(2.0 * r));
        gradient_stroke(painter, &pts, &dirs, th, area, a, b);
    }
    painter.text(c - Vec2::new(0.0, 8.0), Align2::CENTER_CENTER, big, FontId::proportional(size * 0.26), p.text);
    painter.text(c + Vec2::new(0.0, size * 0.17), Align2::CENTER_CENTER, small, FontId::proportional(12.0), p.text3);
}

/// Sparkline of values in 0..=max.
pub fn sparkline(ui: &mut Ui, p: &Pal, values: &[f32], max: f32, color: Color32, height: f32) {
    let w = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    let painter = ui.painter();
    // no box behind it: a faint baseline, and the line in the logo's gradient over a soft fill
    painter.hline(rect.x_range(), rect.bottom() - 0.5, Stroke::new(1.0, p.border.gamma_multiply(0.6)));
    if values.len() < 2 {
        return;
    }
    let (ga, gb) = gauge_colors(p, color);
    let n = values.len();
    let pts: Vec<Pos2> = values
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let x = rect.left() + rect.width() * i as f32 / (n - 1) as f32;
            let y = rect.bottom() - 4.0 - (rect.height() - 8.0) * (v / max).clamp(0.0, 1.0);
            Pos2::new(x, y)
        })
        .collect();
    let mut fill = pts.clone();
    fill.push(Pos2::new(rect.right(), rect.bottom()));
    fill.push(Pos2::new(rect.left(), rect.bottom()));
    // simple vertical strips for the area (convex-safe)
    for win in pts.windows(2) {
        let quad = vec![win[0], win[1], Pos2::new(win[1].x, rect.bottom()), Pos2::new(win[0].x, rect.bottom())];
        let mut m = egui::Mesh::default();
        let top = |q: Pos2| diagonal(rect, ga, gb, q).gamma_multiply(0.22);
        m.colored_vertex(quad[0], top(quad[0]));
        m.colored_vertex(quad[1], top(quad[1]));
        m.colored_vertex(quad[2], Color32::TRANSPARENT);
        m.colored_vertex(quad[3], Color32::TRANSPARENT);
        m.add_triangle(0, 1, 2);
        m.add_triangle(0, 2, 3);
        painter.add(Shape::mesh(m));
    }
    let stroke = egui::epaint::PathStroke::new_uv(2.2, move |_, q| diagonal(rect, ga, gb, q));
    painter.add(Shape::line(pts, stroke));
}

/// Radar chart for the score profile.
pub fn radar(ui: &mut Ui, p: &Pal, size: f32, labels: &[&str], values: &[f32]) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(size + 120.0, size), Sense::hover());
    let c = rect.center();
    let r = size / 2.0 - 22.0;
    let n = labels.len().max(3);
    let painter = ui.painter();
    let ang = |i: usize| -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::TAU / n as f32;
    for ring in 1..=4 {
        let rr = r * ring as f32 / 4.0;
        let pts: Vec<Pos2> = (0..n).map(|i| c + Vec2::angled(ang(i)) * rr).collect();
        painter.add(Shape::closed_line(pts, Stroke::new(1.0, p.border)));
    }
    for i in 0..n {
        painter.line_segment([c, c + Vec2::angled(ang(i)) * r], Stroke::new(1.0, p.border));
    }
    let pts: Vec<Pos2> = (0..n).map(|i| c + Vec2::angled(ang(i)) * r * (values.get(i).copied().unwrap_or(0.0) / 100.0).clamp(0.05, 1.0)).collect();
    for i in 0..n {
        let tri = vec![c, pts[i], pts[(i + 1) % n]];
        painter.add(Shape::convex_polygon(tri, p.primary.gamma_multiply(0.22), Stroke::NONE));
    }
    painter.add(Shape::closed_line(pts.clone(), Stroke::new(2.0, p.primary)));
    for pt in &pts {
        painter.circle_filled(*pt, 3.0, p.primary);
    }
    for (i, l) in labels.iter().enumerate() {
        let pos = c + Vec2::angled(ang(i)) * (r + 14.0);
        let align = if (pos.x - c.x).abs() < 8.0 {
            if pos.y < c.y { Align2::CENTER_BOTTOM } else { Align2::CENTER_TOP }
        } else if pos.x < c.x {
            Align2::RIGHT_CENTER
        } else {
            Align2::LEFT_CENTER
        };
        painter.text(pos, align, *l, FontId::proportional(11.5), p.text2);
    }
}

/// Square icon tile with a glyph.
pub fn icon_tile(ui: &mut Ui, glyph: &str, fg: Color32, bg: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same((size / 4.0) as u8), bg);
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, glyph, FontId::proportional(size * 0.5), fg);
}

/// Our own mark: the octagon with the arrow and the blue square, white on the dark theme and
/// black on the light one (assets/logo.png and assets/logo-claro.png), loaded once per run.
pub fn logo(ui: &mut Ui, p: &Pal, size: f32) -> egui::Rect {
    let id = egui::Id::new(if p.dark { "open_optimizer_logo" } else { "open_optimizer_logo_claro" });
    let tex = ui.ctx().data_mut(|d| d.get_temp::<egui::TextureHandle>(id)).unwrap_or_else(|| {
        let bytes: &[u8] = if p.dark { include_bytes!("../assets/logo.png") } else { include_bytes!("../assets/logo-claro.png") };
        let img = image::load_from_memory(bytes).expect("assets/logo.png").to_rgba8();
        let (w, h) = img.dimensions();
        let color = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], img.as_raw());
        let t = ui.ctx().load_texture("logo", color, egui::TextureOptions::LINEAR);
        ui.ctx().data_mut(|d| d.insert_temp(id, t.clone()));
        t
    });
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    ui.painter().image(tex.id(), rect, egui::Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
    rect
}

/// A small "number + label" tile. Laid out on its own (top-down, no wrapping), so it keeps its
/// shape inside right-to-left rows too.
pub fn stat_tile(ui: &mut Ui, p: &Pal, label: &str, value: &str, color: Color32) {
    let value_g = ui.painter().layout_no_wrap(value.to_string(), FontId::new(22.0, egui::FontFamily::Name("bold".into())), color);
    let label_g = ui.painter().layout_no_wrap(label.to_string(), FontId::proportional(12.0), p.text2);
    let w = value_g.size().x.max(label_g.size().x).max(64.0) + 28.0;
    let h = value_g.size().y + label_g.size().y + 22.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(12), p.bg2);
    let x = rect.left() + 14.0;
    let y = rect.top() + 9.0;
    let vh = value_g.size().y;
    ui.painter().galley(Pos2::new(x, y), value_g, color);
    ui.painter().galley(Pos2::new(x, y + vh + 2.0), label_g, p.text2);
}

pub fn fmt_bytes(b: u64) -> String {
    let b = b as f64;
    if b >= 1024.0 * 1024.0 * 1024.0 {
        format!("{:.1} GB", b / 1024.0 / 1024.0 / 1024.0)
    } else if b >= 1024.0 * 1024.0 {
        format!("{:.0} MB", b / 1024.0 / 1024.0)
    } else if b >= 1024.0 {
        format!("{:.0} KB", b / 1024.0)
    } else {
        format!("{b:.0} B")
    }
}

pub fn search_box(ui: &mut Ui, p: &Pal, text: &mut String, hint: &str, width: f32) -> Response {
    egui::Frame::new()
        .fill(p.input)
        .stroke(Stroke::new(1.0, p.border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("🔍").color(p.text3));
                ui.add(
                    egui::TextEdit::singleline(text)
                        .hint_text(hint)
                        .frame(egui::Frame::NONE)
                        .desired_width(width),
                )
            })
            .inner
        })
        .inner
}

/// Page tabs as in the original: text tabs on a bottom border, with a 2px primary underline
/// that slides to the selected tab on a spring (stiffness 480, damping 40).
pub fn segmented(ui: &mut Ui, p: &Pal, current: &mut usize, labels: &[&str]) -> bool {
    let mut changed = false;
    let id = ui.next_auto_id().with("tabs");
    let start = ui.cursor().min;
    let mut rects = vec![];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (i, l) in labels.iter().enumerate() {
            let sel = *current == i;
            let g = ui.painter().layout_no_wrap(l.to_string(), bold_font(13.5), p.text);
            let size = Vec2::new(g.size().x + 32.0, 38.0);
            let (r, resp) = ui.allocate_exact_size(size, Sense::click());
            let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered() && !sel, 0.15);
            if hov > 0.0 {
                ui.painter().rect_filled(r, CornerRadius { nw: 6, ne: 6, sw: 0, se: 0 }, p.primary_subtle.gamma_multiply(0.5 * hov));
            }
            let col = if sel { p.text } else { lerp_color(p.text2, p.text, hov) };
            let gs = g.size();
            ui.painter().galley(Pos2::new(r.center().x - gs.x / 2.0, r.top() + 8.0), g, col);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !sel {
                *current = i;
                changed = true;
            }
            rects.push(r);
        }
    });
    let w = ui.available_width().max(rects.last().map(|r| r.right() - start.x).unwrap_or(0.0));
    let base_y = rects.first().map(|r| r.bottom()).unwrap_or(start.y);
    ui.painter().rect_filled(Rect::from_min_size(Pos2::new(start.x, base_y - 1.0), Vec2::new(w, 1.0)), 0, p.border);
    if let Some(r) = rects.get(*current) {
        let ctx = ui.ctx().clone();
        let x = spring(&ctx, id.with("x"), r.left() + 4.0, 480.0, 40.0);
        let wd = spring(&ctx, id.with("w"), r.width() - 8.0, 480.0, 40.0);
        ui.painter().rect_filled(Rect::from_min_size(Pos2::new(x, base_y - 2.0), Vec2::new(wd, 2.0)), CornerRadius::same(1), p.primary);
    }
    ui.add_space(4.0);
    changed
}

/// Filter chips (rounded-full, 12px text), the original's filter style.
pub fn chips(ui: &mut Ui, p: &Pal, current: &mut usize, labels: &[&str]) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (i, l) in labels.iter().enumerate() {
            let sel = *current == i;
            let (fg, bg, st) = if sel { (p.primary_ink, p.primary_subtle, p.primary.gamma_multiply(0.6)) } else { (p.text2, Color32::TRANSPARENT, p.border) };
            let g = ui.painter().layout_no_wrap(l.to_string(), bold_font(12.0), fg);
            let size = g.size() + Vec2::new(26.0, 12.0);
            let (r, resp) = ui.allocate_exact_size(size, Sense::click());
            let hov = ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.15);
            let press = ui.ctx().animate_bool_with_time(resp.id.with("p"), resp.is_pointer_button_down_on(), 0.08);
            let rr = Rect::from_center_size(r.center(), r.size() * (1.0 - 0.03 * press));
            ui.painter().rect_filled(rr, CornerRadius::same(255), if sel { bg } else { p.surface_hover.gamma_multiply(hov) });
            ui.painter().rect_stroke(rr, CornerRadius::same(255), Stroke::new(1.0, st), StrokeKind::Inside);
            let gs = g.size();
            ui.painter().galley(rr.center() - gs / 2.0, g, fg);
            if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() && !sel {
                *current = i;
                changed = true;
            }
        }
    });
    changed
}

pub fn draw_rect_outline(ui: &Ui, rect: Rect, color: Color32) {
    ui.painter().rect_stroke(rect, CornerRadius::same(12), Stroke::new(1.0, color), StrokeKind::Inside);
}
