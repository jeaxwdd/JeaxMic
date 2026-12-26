//! Small custom widgets for the main window: cards, badges, toggle pills,
//! level meters and waveforms.

use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, FontId, Frame, Layout, Margin, Pos2, Rect,
    Response, Sense, Stroke, StrokeKind, Vec2,
};

use crate::gui::{ACCENT, AMBER, GREEN, ICE, MUTED, RED};
use crate::i18n::tr;

/// Text on a filled accent-colored background.
const ON_ACCENT: Color32 = Color32::from_gray(18);
const LIGHT_ACCENT: Color32 = Color32::from_rgb(0x3f, 0x62, 0x00);

pub fn heading(ui: &egui::Ui, size: f32) -> FontId {
    let mut id = egui::TextStyle::Heading.resolve(ui.style());
    id.size = size;
    id
}

/// Compact strip background.
pub fn strip_fill(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(11, 13, 15)
    } else {
        Color32::from_rgb(235, 239, 245)
    }
}

/// Hairline separator / card border color for the current theme.
pub fn hairline(dark_mode: bool) -> Color32 {
    if dark_mode {
        Color32::from_rgb(38, 44, 48)
    } else {
        Color32::from_rgb(212, 220, 227)
    }
}

/// egui makes the letter texture as wide as the graphics card allows, 16384
/// pixels on most, and keeps a copy of it in memory. The letters used here
/// fit a small one.
pub struct SmallAtlas;

impl egui::Plugin for SmallAtlas {
    fn debug_name(&self) -> &'static str {
        "small letter texture"
    }

    fn input_hook(&mut self, _ctx: &egui::Context, input: &mut egui::RawInput) {
        input.max_texture_side = Some(input.max_texture_side.unwrap_or(2048).min(2048));
    }
}

/// Set text in the technical face Windows ships, with a heavier cut for
/// headings. Keep egui's full glyph fallback chain, and its built-in face
/// when a platform has no matching system font.
fn install_fonts(ctx: &egui::Context) -> egui::FontFamily {
    use std::sync::{Arc, OnceLock};
    static FACES: OnceLock<Vec<(f32, Arc<egui::FontData>)>> = OnceLock::new();
    let faces = FACES.get_or_init(|| {
        #[cfg(windows)]
        let bytes = std::env::var_os("WINDIR").and_then(|dir| {
            let fonts = std::path::PathBuf::from(dir).join("Fonts");
            std::fs::read(fonts.join("bahnschrift.ttf")).ok()
        });
        #[cfg(not(windows))]
        let bytes = [
            "/usr/share/fonts/truetype/liberation2/LiberationSans-Bold.ttf",
            "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        ]
        .iter()
        .find_map(|path| std::fs::read(path).ok());
        let Some(bytes) = bytes else {
            return Vec::new();
        };
        // The Linux faces are one bold weight, so only headings use them.
        let weights: &[f32] = if cfg!(windows) {
            &[600., 380.]
        } else {
            &[600.]
        };
        weights
            .iter()
            .map(|&weight| {
                let mut face = egui::FontData::from_owned(bytes.clone());
                face.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight)]);
                // Its letters sit high in their line box.
                if cfg!(windows) {
                    face.tweak.y_offset_factor = 0.09;
                }
                (weight, Arc::new(face))
            })
            .collect()
    });
    let Some((_, bold)) = faces.first() else {
        return egui::FontFamily::Proportional;
    };
    let mut fonts = egui::FontDefinitions::default();
    let family = egui::FontFamily::Name("JeaxMic heading".into());
    let mut heading = fonts.families[&egui::FontFamily::Proportional].clone();
    fonts.font_data.insert("bold".into(), Arc::clone(bold));
    heading.insert(0, "bold".into());
    fonts.families.insert(family.clone(), heading);
    if let Some((_, body)) = faces.get(1) {
        fonts.font_data.insert("body".into(), Arc::clone(body));
        let text = fonts.families.get_mut(&egui::FontFamily::Proportional);
        text.unwrap().insert(0, "body".into());
    }
    ctx.set_fonts(fonts);
    family
}

/// `text` in the heading face at `size`, shrunk until it fits `room`.
/// Translated words can be much longer than the English ones.
pub fn fitted(
    ui: &egui::Ui,
    text: &str,
    mut size: f32,
    room: f32,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    loop {
        let font = heading(ui, size);
        let galley = ui.painter().layout_no_wrap(tr(text), font, color);
        if galley.size().x <= room || size <= 9.0 {
            return galley;
        }
        size -= 0.5;
    }
}

fn motion_id() -> egui::Id {
    egui::Id::new("interface-motion")
}

/// Whether states may move into place. Off until the app turns it on, so
/// tests see every state at once.
pub fn motion(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp(motion_id())).unwrap_or(false)
}

pub fn set_motion(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(motion_id(), on));
    ctx.all_styles_mut(|style| style.animation_time = if on { 0.16 } else { 0.0 });
}

/// Time between frames while another window is in use, perhaps a game: 15 fps
/// keeps the meters alive for a quarter of the drawing.
pub const BACKGROUND_FRAME_MS: u64 = 66;

/// Time between frames while the voice comes late: it goes before the picture.
pub const CALM_FRAME_MS: u64 = 100;

fn calm_id() -> egui::Id {
    egui::Id::new("interface-calm")
}

pub fn set_calm(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(calm_id(), on));
}

/// Time between frames of moving parts: 60 fps while the window is in hand,
/// half of that, and half the work, once the pointer rests.
pub fn frame_ms(ctx: &egui::Context) -> u64 {
    if ctx.data(|d| d.get_temp(calm_id())).unwrap_or(false) {
        return CALM_FRAME_MS;
    }
    ctx.input(|i| {
        if !i.focused {
            BACKGROUND_FRAME_MS
        } else if !i.events.is_empty() || i.pointer.time_since_last_movement() < 2.0 {
            16
        } else {
            33
        }
    })
}

/// Draw the next step of an animation. Asking for a frame at once would follow
/// the screen instead (200 fps on a gaming monitor).
pub fn next_frame(ctx: &egui::Context) {
    ctx.request_repaint_after(std::time::Duration::from_millis(frame_ms(ctx)));
}

/// `target`, approached smoothly: quick at first, then settling.
pub fn glide(ctx: &egui::Context, id: egui::Id, target: f32, speed: f32) -> f32 {
    let from = ctx.data(|d| d.get_temp::<f32>(id)).unwrap_or(target);
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    let mut now = from + (target - from) * (1.0 - (-dt * speed).exp());
    if !motion(ctx) || (target - now).abs() < 0.002 * target.abs().max(1.0) {
        now = target;
    } else {
        next_frame(ctx);
    }
    ctx.data_mut(|d| d.insert_temp(id, now));
    now
}

/// A soft round light: `color` at the center, nothing at `radius`.
pub fn glow(painter: &egui::Painter, center: Pos2, radius: f32, color: Color32) {
    const STEPS: u32 = 40;
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(center, color);
    for i in 0..=STEPS {
        let angle = i as f32 / STEPS as f32 * std::f32::consts::TAU;
        mesh.colored_vertex(center + Vec2::angled(angle) * radius, Color32::TRANSPARENT);
        if i > 0 {
            mesh.add_triangle(0, i, i + 1);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// The track and knob of every on/off switch. `t` runs from 0 (off) to 1.
pub fn paint_switch(ui: &egui::Ui, center: Pos2, id: egui::Id, on: bool, hovered: bool) {
    let t = glide(ui.ctx(), id.with("knob"), if on { 1.0 } else { 0.0 }, 22.0);
    let v = ui.visuals();
    let track = Rect::from_center_size(center, Vec2::new(32.0, 18.0));
    let fill = v.widgets.inactive.bg_fill.lerp_to_gamma(ACCENT, t);
    let edge = if hovered {
        v.widgets.hovered
    } else {
        v.widgets.inactive
    };
    ui.painter().rect(
        track,
        9.0,
        if hovered {
            fill.gamma_multiply(0.88)
        } else {
            fill
        },
        Stroke::new(1.0, edge.bg_stroke.color.lerp_to_gamma(ACCENT, t)),
        StrokeKind::Inside,
    );
    let x = egui::lerp(track.left() + 9.0..=track.right() - 9.0, t);
    let knob = v.weak_text_color().lerp_to_gamma(ON_ACCENT, t);
    ui.painter()
        .circle_filled(Pos2::new(x, center.y), 5.5, knob);
}

/// A labeled on/off switch. Replaces checkboxes throughout the app.
pub fn switch(ui: &mut egui::Ui, on: &mut bool, text: impl Into<String>) -> Response {
    const TRACK: f32 = 42.0;
    let text = text.into();
    let font = egui::TextStyle::Button.resolve(ui.style());
    let ink = if ui.is_enabled() {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    let room = (ui.max_rect().width() - TRACK).max(60.0);
    let label = ui.painter().layout(text.clone(), font, ink, room);
    let height = label.size().y.max(ui.spacing().interact_size.y).max(22.0);
    let size = Vec2::new(TRACK + label.size().x, height);
    let (rect, mut response) = ui.allocate_exact_size(size, Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, &text)
    });
    let center = Pos2::new(rect.left() + 17.0, rect.center().y);
    paint_switch(ui, center, response.id, *on, response.hovered());
    let at = Pos2::new(rect.left() + TRACK, rect.center().y - label.size().y * 0.5);
    ui.painter().galley(at, label, ink);
    if response.has_focus() {
        let ring = rect.expand2(Vec2::new(3.0, 1.0));
        let stroke = ui.visuals().selection.stroke;
        ui.painter()
            .rect_stroke(ring, 9.0, stroke, StrokeKind::Outside);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Shared surface, text, and interactive state colors for both themes.
pub fn configure_text_styles(ctx: &egui::Context) {
    let heading = install_fonts(ctx);
    ctx.all_styles_mut(|style| {
        style
            .text_styles
            .insert(egui::TextStyle::Heading, FontId::new(18.0, heading.clone()));
        for text in [egui::TextStyle::Body, egui::TextStyle::Button] {
            style.text_styles.insert(text, FontId::proportional(14.0));
        }
        style.spacing.combo_height = 280.0;
        let v = &mut style.visuals;
        let dark = v.dark_mode;
        let color = |night: [u8; 3], day: [u8; 3]| {
            let [r, g, b] = if dark { night } else { day };
            Color32::from_rgb(r, g, b)
        };
        let ink = color([238, 243, 240], [27, 38, 49]);
        let accent = if dark { ACCENT } else { LIGHT_ACCENT };
        let edge = hairline(dark);
        v.panel_fill = color([8, 10, 12], [241, 244, 249]);
        v.window_fill = color([24, 28, 31], [255, 255, 255]);
        v.faint_bg_color = color([17, 20, 23], [255, 255, 255]);
        v.extreme_bg_color = color([4, 6, 7], [231, 236, 244]);
        v.code_bg_color = v.extreme_bg_color;
        v.override_text_color = Some(ink);
        v.weak_text_color = Some(color([152, 163, 166], [76, 92, 107]));
        v.hyperlink_color = accent;
        v.window_corner_radius = CornerRadius::same(20);
        v.menu_corner_radius = CornerRadius::same(14);
        v.window_stroke = Stroke::new(1.0, edge);
        v.slider_trailing_fill = true;
        v.selection.bg_fill = color([46, 60, 18], [224, 242, 176]);
        v.selection.stroke = Stroke::new(1.5, accent);

        let normal = color([30, 35, 39], [244, 247, 251]);
        let hovered = color([43, 50, 55], [226, 234, 244]);
        let pressed = color([56, 72, 24], [212, 232, 160]);
        let w = &mut v.widgets;
        for (state, fill, border, weight) in [
            (&mut w.noninteractive, v.faint_bg_color, edge, 1.0),
            (
                &mut w.inactive,
                normal,
                color([46, 53, 58], [196, 207, 217]),
                1.0,
            ),
            (
                &mut w.hovered,
                hovered,
                color([110, 124, 120], [118, 141, 158]),
                1.5,
            ),
            (&mut w.active, pressed, accent, 1.5),
            (&mut w.open, hovered, accent, 1.0),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1.0, border);
            state.fg_stroke = Stroke::new(weight, ink);
            state.corner_radius = CornerRadius::same(10);
            state.expansion = 0.0;
        }
    });
}

#[derive(Clone, Copy)]
pub enum NavIcon {
    Voice,
    Soundboard,
    Record,
    Dictation,
    Settings,
}

pub fn paint_nav_icon(painter: &egui::Painter, center: Pos2, icon: NavIcon, color: Color32) {
    let stroke = Stroke::new(1.5, color);
    match icon {
        NavIcon::Voice => {
            let cap = Rect::from_center_size(center - Vec2::new(0.0, 2.0), Vec2::new(5.0, 8.0));
            painter.rect_filled(cap, CornerRadius::same(3), color);
            let cup = [
                center + Vec2::new(-4.5, -1.0),
                center + Vec2::new(-4.0, 2.5),
                center + Vec2::new(0.0, 4.5),
                center + Vec2::new(4.0, 2.5),
                center + Vec2::new(4.5, -1.0),
            ];
            painter.add(egui::Shape::line(cup.to_vec(), stroke));
            painter.line_segment(
                [center + Vec2::new(0.0, 4.5), center + Vec2::new(0.0, 6.8)],
                stroke,
            );
            painter.line_segment(
                [center + Vec2::new(-2.8, 6.8), center + Vec2::new(2.8, 6.8)],
                stroke,
            );
        }
        NavIcon::Soundboard => {
            for dx in [-3.4, 3.4] {
                for dy in [-3.4, 3.4] {
                    let cell = Rect::from_center_size(center + Vec2::new(dx, dy), Vec2::splat(4.6));
                    painter.rect_stroke(cell, CornerRadius::same(1), stroke, StrokeKind::Inside);
                }
            }
        }
        NavIcon::Record => {
            painter.circle_stroke(center, 6.0, stroke);
            painter.circle_filled(center, 2.8, color);
        }
        NavIcon::Dictation => {
            for (dx, h) in [(-5.0, 4.0), (-1.7, 9.0), (1.7, 6.5), (5.0, 3.5)] {
                painter.line_segment(
                    [
                        center + Vec2::new(dx, -h * 0.5),
                        center + Vec2::new(dx, h * 0.5),
                    ],
                    Stroke::new(1.8, color),
                );
            }
        }
        NavIcon::Settings => {
            for (dy, knob_x) in [(-4.0, -2.0), (0.0, 2.5), (4.0, -1.0)] {
                painter.line_segment(
                    [center + Vec2::new(-6.0, dy), center + Vec2::new(6.0, dy)],
                    Stroke::new(1.3, color.gamma_multiply(0.65)),
                );
                painter.circle_filled(center + Vec2::new(knob_x, dy), 2.1, color);
            }
        }
    }
}

/// The app's mark: the same J and sound bar as `icon.rs` draws.
pub fn paint_brand_mark(painter: &egui::Painter, rect: Rect, accent: Color32) {
    let w = rect.width();
    painter.rect_filled(rect, w * 0.26, accent);
    let at = |x: f32, y: f32| rect.min + Vec2::new(x, y) * w;
    let mut hook = vec![at(0.55, 0.24), at(0.55, 0.56)];
    hook.extend((1..=10).map(|i| {
        let angle = i as f32 / 10.0 * std::f32::consts::PI;
        at(0.39 + 0.16 * angle.cos(), 0.56 + 0.16 * angle.sin())
    }));
    painter.add(egui::Shape::line(hook, Stroke::new(w * 0.15, ON_ACCENT)));
    let bar = Rect::from_min_max(at(0.72, 0.33), at(0.82, 0.63));
    painter.rect_filled(bar, w * 0.05, ON_ACCENT);
}

/// Outline for unselected controls, visible in light and dark themes.
fn outline(visuals: &egui::Visuals) -> Color32 {
    visuals.weak_text_color().gamma_multiply(0.6)
}

/// Accent text needs darker shades on light panels and tinted badges.
pub fn text_color(ui: &egui::Ui, accent: Color32) -> Color32 {
    if ui.visuals().dark_mode {
        return accent;
    }
    match accent {
        ACCENT => LIGHT_ACCENT,
        GREEN => Color32::from_rgb(0x16, 0x65, 0x34),
        AMBER => Color32::from_rgb(0x92, 0x40, 0x0e),
        ICE => Color32::from_rgb(0x07, 0x59, 0x85),
        RED => Color32::from_rgb(0xb9, 0x1c, 0x1c),
        MUTED => Color32::from_rgb(0x47, 0x55, 0x69),
        _ => accent,
    }
}

/// Consume an action before focus moves to a replacement control.
pub fn finish_keyboard_activation(ctx: &egui::Context) {
    let id = egui::Id::new(("held-activation", ctx.viewport_id()));
    let (enter, space, space_pressed) = ctx.input(|input| {
        (
            input.key_down(egui::Key::Enter),
            input.key_down(egui::Key::Space),
            input.key_pressed(egui::Key::Space),
        )
    });
    ctx.input_mut(|input| {
        input.events.retain(|event| {
            !matches!(
                event,
                egui::Event::Key {
                    key: egui::Key::Enter | egui::Key::Space,
                    pressed: true,
                    ..
                }
            ) && !((space || space_pressed)
                && matches!(event, egui::Event::Text(text) if text == " "))
        })
    });
    ctx.data_mut(|data| {
        if enter || space {
            data.insert_temp(id, (enter, space));
        } else {
            data.remove::<(bool, bool)>(id);
        }
    });
}

/// Ignore repeats of a completed action until its activation keys are released.
pub fn consume_held_activation(ctx: &egui::Context) {
    let id = egui::Id::new(("held-activation", ctx.viewport_id()));
    let Some((mut enter, mut space)) = ctx.data(|data| data.get_temp::<(bool, bool)>(id)) else {
        return;
    };
    if ctx.input(|input| input.focused) {
        ctx.input_mut(|input| {
            input.events.retain(|event| match event {
                egui::Event::Key {
                    key: egui::Key::Enter,
                    pressed: false,
                    ..
                } => {
                    enter = false;
                    true
                }
                egui::Event::Key {
                    key: egui::Key::Space,
                    pressed: false,
                    ..
                } => {
                    space = false;
                    true
                }
                egui::Event::Key {
                    key: egui::Key::Enter,
                    pressed: true,
                    ..
                } => !enter,
                egui::Event::Key {
                    key: egui::Key::Space,
                    pressed: true,
                    ..
                } => !space,
                egui::Event::Text(text) if space && text == " " => false,
                _ => true,
            });
            // A release followed by a new press in this batch is a fresh action.
            enter &= input.key_down(egui::Key::Enter);
            space &= input.key_down(egui::Key::Space);
        });
    } else {
        enter = false;
        space = false;
    }
    ctx.data_mut(|data| {
        if enter || space {
            data.insert_temp(id, (enter, space));
        } else {
            data.remove::<(bool, bool)>(id);
        }
    });
}

/// Reveal focused controls when navigating or resizing the viewport.
pub fn scroll_on_focus(response: &Response) {
    let layout = (
        response.ctx.content_rect().size(),
        response.ctx.zoom_factor(),
    );
    let id = response
        .id
        .with(("focus-viewport", response.ctx.viewport_id()));
    let reflowed = response.ctx.data_mut(|data| {
        let previous = data.get_temp::<(Vec2, f32)>(id);
        data.insert_temp(id, layout);
        previous.is_some_and(|previous| previous != layout)
    });
    if response.has_focus()
        && (response.gained_focus() || reflowed)
        && response
            .ctx
            .input(|input| !input.pointer.any_down() && !input.pointer.any_released())
    {
        response.scroll_to_me(Some(Align::Center));
    }
}

/// Keep the same widget hierarchy and keyboard order when a workspace
/// changes from adjacent columns to stacked sections. `flip` puts the first
/// section on the right while both fit.
pub fn workspace<T>(
    ui: &mut egui::Ui,
    state: &mut T,
    left_width: f32,
    flip: bool,
    left: impl FnOnce(&mut T, &mut egui::Ui),
    right: impl FnOnce(&mut T, &mut egui::Ui),
) {
    let area = ui.available_rect_before_wrap();
    let split = area.width() >= 780.0;
    let gap = if split { 16.0 } else { 10.0 };
    let mut a = area;
    let mut b = area;
    if split {
        a.max.x = area.left() + left_width;
        b.min.x = a.right() + gap;
        if flip {
            b = b.translate(Vec2::new(-left_width - gap, 0.0));
            a = a.translate(Vec2::new(area.width() - left_width, 0.0));
        }
    }
    let mut first = ui.new_child(egui::UiBuilder::new().id_salt("first").max_rect(a));
    left(state, &mut first);
    if !split {
        b.min.y = first.min_rect().bottom() + gap;
    }
    let mut second = ui.new_child(egui::UiBuilder::new().id_salt("second").max_rect(b));
    right(state, &mut second);
    ui.advance_cursor_after_rect(first.min_rect().union(second.min_rect()));
}

/// Section header with trailing actions and a full-width body.
pub fn card<R>(
    ui: &mut egui::Ui,
    title: &str,
    accent: Color32,
    header_right: impl FnOnce(&mut egui::Ui),
    body: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let visuals = ui.visuals().clone();
    let roomy = ui.ctx().content_rect().width() >= 900.;
    Frame::new()
        .fill(visuals.faint_bg_color)
        .stroke(Stroke::new(
            1.0,
            visuals.widgets.noninteractive.bg_stroke.color,
        ))
        .corner_radius(CornerRadius::same(22))
        .inner_margin(if roomy {
            Margin::symmetric(18, 16)
        } else {
            Margin::symmetric(12, 10)
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let size = if roomy { 16.0 } else { 14.0 };
                let (dot, _) = ui.allocate_exact_size(Vec2::new(8.0, size), Sense::hover());
                let light = text_color(ui, accent);
                glow(ui.painter(), dot.center(), 11.0, light.gamma_multiply(0.35));
                ui.painter().circle_filled(dot.center(), 3.5, light);
                ui.label(egui::RichText::new(tr(title)).font(heading(ui, size)));
                ui.with_layout(Layout::right_to_left(Align::Center), header_right);
            });
            ui.add_space(if roomy { 9.0 } else { 5.0 });
            body(ui)
        })
        .inner
}

/// An inline status with a colored indicator and text.
pub fn badge(ui: &mut egui::Ui, text: &str, color: Color32) {
    let text = &tr(text);
    let foreground = text_color(ui, color);
    let mut job = egui::text::LayoutJob::simple_singleline(
        text.clone(),
        FontId::proportional(11.0),
        foreground,
    );
    if ui.layout().prefer_right_to_left() {
        // Beside a card's title: give way instead of covering it.
        let room = (ui.available_width() - 16.0).max(12.0);
        job.wrap = egui::text::TextWrapping::truncate_at_width(room);
    }
    let galley = ui.painter().layout_job(job);
    let size = galley.size() + Vec2::new(16.0, 6.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response
        .widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, ui.is_enabled(), text));
    let painter = ui.painter();
    painter.circle_filled(
        Pos2::new(rect.left() + 6.0, rect.center().y),
        3.0,
        foreground,
    );
    let elided = galley.elided;
    painter.galley(
        Pos2::new(rect.left() + 14.5, rect.center().y - galley.size().y / 2.0),
        galley,
        foreground,
    );
    if elided {
        response.on_hover_text(text);
    }
}

/// A toggle drawn as a pill: filled with `color` when on.
pub fn pill(ui: &mut egui::Ui, on: &mut bool, text: &str, color: Color32) -> Response {
    let text = &tr(text);
    let font = FontId::proportional(13.0);
    let text_width = ui
        .painter()
        .layout_no_wrap(text.to_owned(), font.clone(), Color32::WHITE)
        .size()
        .x;
    let (rect, mut response) =
        ui.allocate_exact_size(Vec2::new(text_width + 32.0, 26.0), Sense::click());
    if response.clicked() {
        *on = !*on;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *on, text)
    });
    let visuals = ui.visuals();
    let hovered = response.hovered();
    let (fill, stroke, text_color) = if *on {
        (
            if hovered {
                color.gamma_multiply(0.88)
            } else {
                color
            },
            color,
            ON_ACCENT,
        )
    } else {
        let fill = if hovered {
            visuals.widgets.hovered.weak_bg_fill
        } else {
            visuals.widgets.inactive.weak_bg_fill
        };
        let stroke = if hovered {
            color
        } else {
            visuals.widgets.inactive.bg_stroke.color
        };
        (fill, stroke, visuals.text_color())
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(13),
        fill,
        Stroke::new(1.0, stroke),
        StrokeKind::Inside,
    );
    if response.has_focus() {
        painter.rect_stroke(
            rect.expand(2.0),
            15,
            visuals.selection.stroke,
            StrokeKind::Outside,
        );
    }
    // Indicator dot: solid when on, hollow when off.
    let dot = Pos2::new(rect.left() + 12.5, rect.center().y);
    if *on {
        painter.circle_filled(dot, 3.2, ON_ACCENT);
    } else {
        painter.circle_stroke(dot, 3.2, Stroke::new(1.3, outline(visuals)));
    }
    painter.text(
        Pos2::new(rect.left() + 22.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        font,
        text_color,
    );
    response
}

/// Level meter over -60..0 dBFS with green/amber/red zones, a decaying
/// peak-hold tick (`hold`, dBFS) and a numeric readout.
pub fn level_meter(ui: &mut egui::Ui, label: &str, peak: Option<f32>, hold: &mut f32, width: f32) {
    const FLOOR: f32 = -60.0;
    let db = peak
        .map_or(FLOOR, |p| 20.0 * p.max(1e-6).log10())
        .clamp(FLOOR, 0.0);
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    *hold = if db >= *hold {
        db
    } else {
        (*hold - 20.0 * dt).max(db)
    }; // falls 20 dB/s

    let visuals = ui.visuals().clone();
    const LABEL: f32 = 48.0;
    const READOUT: f32 = 56.0;
    let gap = ui.spacing().item_spacing.x;
    ui.horizontal(|ui| {
        ui.set_width(width);
        ui.add_sized(
            [LABEL, 18.0],
            egui::Label::new(egui::RichText::new(tr(label)).weak()),
        );
        let bar = (width - LABEL - READOUT - 2.0 * gap).max(40.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(bar, 10.0), Sense::hover());
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(5),
            visuals.extreme_bg_color,
            Stroke::new(1.0, visuals.widgets.noninteractive.bg_stroke.color),
            StrokeKind::Inside,
        );
        let inner = rect.shrink(1.0);
        let x = |d: f32| inner.left() + (d - FLOOR) / -FLOOR * inner.width();
        for (idx, (from, to, color)) in [
            (FLOOR, -18.0, GREEN),
            (-18.0, -6.0, AMBER),
            (-6.0, 0.0, RED),
        ]
        .into_iter()
        .enumerate()
        {
            if db > from && peak.is_some() {
                let seg = Rect::from_x_y_ranges(x(from)..=x(db.min(to)), inner.y_range());
                let cr = CornerRadius {
                    nw: if idx == 0 { 4 } else { 0 },
                    sw: if idx == 0 { 4 } else { 0 },
                    ne: if db <= to { 4 } else { 0 },
                    se: if db <= to { 4 } else { 0 },
                };
                painter.rect_filled(seg, cr, color);
            }
        }
        // Subtle zone ticks.
        for d in [-18.0, -6.0] {
            painter.line_segment(
                [
                    Pos2::new(x(d), inner.top()),
                    Pos2::new(x(d), inner.bottom()),
                ],
                Stroke::new(1.0, visuals.panel_fill.gamma_multiply(0.8)),
            );
        }
        if peak.is_some() && *hold > FLOOR {
            let hx = x(*hold);
            let color = if *hold > -6.0 {
                RED
            } else if *hold > -18.0 {
                AMBER
            } else {
                GREEN
            };
            painter.line_segment(
                [
                    Pos2::new(hx, rect.top() - 1.5),
                    Pos2::new(hx, rect.bottom() + 1.5),
                ],
                Stroke::new(2.0, color),
            );
        }
        let text = if peak.is_some() && db > FLOOR {
            format!("{db:.0} dB")
        } else {
            "—".into()
        };
        ui.add_sized(
            [READOUT, 18.0],
            egui::Label::new(egui::RichText::new(text).weak().monospace()),
        );
    });
}

/// Peak waveform, mirrored around a center line, on a -48..0 dBFS scale so
/// quiet speech still shows. `peaks` holds one level per time block. With
/// `window` set, that many blocks span the width and the newest sits at the
/// right edge (a live, scrolling view); otherwise all of `peaks` is fitted.
pub fn waveform(
    ui: &mut egui::Ui,
    peaks: &[f32],
    window: Option<usize>,
    height: f32,
    color: Color32,
) -> Response {
    const FLOOR_DB: f32 = -48.0;
    let (rect, response) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), height), Sense::hover());
    let visuals = ui.visuals();
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(6), visuals.extreme_bg_color);
    let mid = rect.center().y;
    painter.line_segment(
        [
            Pos2::new(rect.left() + 4.0, mid),
            Pos2::new(rect.right() - 4.0, mid),
        ],
        Stroke::new(1.0, outline(visuals).gamma_multiply(0.5)),
    );

    let span = window.unwrap_or(peaks.len()).max(1);
    // Blocks before the first peak (an empty live window) draw nothing.
    let first = peaks.len() as isize - span as isize;
    let columns = ((rect.width() - 8.0) / 3.0).max(1.0) as usize;
    let half = height / 2.0 - 3.0;
    for column in 0..columns {
        let from = first + (column * span / columns) as isize;
        let to = first + ((column + 1) * span / columns).max(column * span / columns + 1) as isize;
        let level = (from.max(0)..to.max(0))
            .filter_map(|i| peaks.get(i as usize))
            .fold(None, |m: Option<f32>, &p| Some(m.map_or(p, |m| m.max(p))));
        let Some(level) = level else { continue };
        let db = 20.0 * level.max(1e-6).log10();
        let h = ((db - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0) * half;
        let x = rect.left() + 4.0 + column as f32 * 3.0 + 1.0;
        painter.line_segment(
            [
                Pos2::new(x, mid - h.max(0.5)),
                Pos2::new(x, mid + h.max(0.5)),
            ],
            Stroke::new(2.0, color),
        );
    }
    response
}
