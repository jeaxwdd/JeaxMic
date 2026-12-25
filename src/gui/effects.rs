//! The microphone effects strip shares the same parameters with live and test audio.
use crate::i18n::tr;
use eframe::egui::{self, RichText};

use super::{ACCENT, AMBER, App, ICE, volume_slider};
use crate::dsp::effects::{Filter, Space, Voice, VoiceEffects};
use crate::widgets;

impl App {
    pub(super) fn draw_effects(&mut self, ui: &mut egui::Ui) {
        let before = self.settings.effects.bounded();
        let mut fx = before;
        let bypass = self.settings.bypass;
        let wide = ui.available_width() >= 874.;
        let visuals = ui.visuals();
        egui::Frame::new()
            .fill(visuals.faint_bg_color)
            .stroke(visuals.widgets.noninteractive.bg_stroke)
            .corner_radius(22)
            .inner_margin(egui::Margin::symmetric(if wide { 18 } else { 12 }, 12))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().interact_size.y = 27.;
                ui.horizontal(|ui| {
                    let (color, label) = match (bypass, before.active()) {
                        (true, _) => (AMBER, "Effects paused"),
                        (false, true) => (ACCENT, "Voice effects"),
                        (false, false) => (ICE, "Voice effects"),
                    };
                    let dot = ui.allocate_exact_size(egui::vec2(8., 16.), egui::Sense::hover());
                    ui.painter().circle_filled(dot.0.center(), 3.5, widgets::text_color(ui, color));
                    ui.label(RichText::new(tr(label)).font(widgets::heading(ui, if wide { 16. } else { 14. })))
                        .on_hover_text(tr("Effects change your microphone and Cleaned preview. Save a preset to keep a combination."));
                    mix_controls(ui, &mut fx);
                });
                ui.add_space(4.);
                {
                    choose(ui, "Voice", &mut fx.voice, 4, &[
                        (Voice::Natural, "Natural", "Keep your original voice"),
                        (Voice::Deep, "Deep", "Lower your pitch by about five semitones"),
                        (Voice::Helium, "Helium", "Raise your pitch by about seven semitones"),
                        (Voice::Robot, "Robot", "Add a metallic buzz to your speech"),
                    ]);
                    choose(ui, "Filter", &mut fx.filter, 3, &[
                        (Filter::Flat, "Flat", "Keep the original tone"),
                        (Filter::Warm, "Warm", "Add body and soften sharp consonants"),
                        (Filter::Bright, "Bright", "Bring out speech detail"),
                        (Filter::Radio, "Radio", "Narrow the frequency range and add compression"),
                        (Filter::Telephone, "Telephone", "Keep the midrange of a phone call"),
                        (Filter::Muffled, "Muffled", "Roll off high frequencies"),
                    ]);
                    choose(ui, "Space", &mut fx.space, 3, &[
                        (Space::Dry, "Dry", "No reflections"),
                        (Space::Room, "Room", "Add short room reflections"),
                        (Space::Echo, "Echo", "Repeat your voice every quarter second with fading volume"),
                    ]);
                }
            });
        if fx != before {
            self.settings.effects = fx;
            self.apply_live();
        }
    }
}

/// The shape of an effect, -1 to 1 across `x` from 0 to 1.
fn shape(name: &str, x: f32) -> f32 {
    use std::f32::consts::TAU;
    let wave = |turns: f32| (x * turns * TAU).sin();
    match name {
        "Deep" => wave(1.0),
        "Helium" => wave(5.0) * 0.8,
        "Robot" => wave(2.5).signum() * 0.7,
        // Filters: how much of the low (left) and high (right) sounds stays.
        "Flat" => 0.0,
        "Warm" => 0.6 - 1.2 * x,
        "Bright" => 1.2 * x - 0.6,
        "Radio" => 0.9 - (4.0 * x - 2.0).powi(2) * 0.6,
        "Telephone" => {
            if (0.25..0.75).contains(&x) {
                0.6
            } else {
                -0.7
            }
        }
        "Muffled" => 0.7 - 1.5 * ((x - 0.35) * 2.0).clamp(0.0, 1.0),
        // Spaces: how the sound dies away.
        "Dry" => {
            if x < 0.15 {
                wave(7.0)
            } else {
                0.0
            }
        }
        "Room" => wave(7.0) * (1.0 - x).powi(3),
        "Echo" => wave(9.0) * (1.0 - x) * (1.0 - (x * 3.0).fract()).powi(3),
        _ => wave(2.0) * 0.8,
    }
}

/// Every option of one effect as a card that draws what it does.
fn choose<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    value: &mut T,
    columns: usize,
    options: &[(T, &str, &str)],
) {
    const GAP: f32 = 8.;
    let tall = columns == 4;
    ui.add_space(3.);
    ui.label(RichText::new(tr(label)).size(12.).weak());
    let width = (ui.available_width() - GAP * (columns - 1) as f32) / columns as f32;
    let size = egui::vec2(width.floor(), if tall { 66. } else { 38. });
    ui.spacing_mut().item_spacing = egui::vec2(GAP, GAP);
    for line in options.chunks(columns) {
        ui.horizontal(|ui| {
            for &(setting, name, help) in line {
                if effect_card(ui, name, *value == setting, size, tall)
                    .on_hover_text(tr(help))
                    .clicked()
                {
                    *value = setting;
                }
            }
        });
    }
}

fn effect_card(
    ui: &mut egui::Ui,
    name: &str,
    on: bool,
    size: egui::Vec2,
    tall: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    let text = tr(name);
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::SelectableLabel,
            ui.is_enabled(),
            on,
            &text,
        )
    });
    widgets::scroll_on_focus(&response);
    let ctx = ui.ctx().clone();
    let slide = |part: &str, on: bool| {
        let target = if on { 1.0 } else { 0.0 };
        widgets::glide(&ctx, response.id.with(part), target, 16.0)
    };
    let (picked, hover) = (slide("on", on), slide("hover", response.hovered()));
    let v = ui.visuals();
    let rest = v.widgets.inactive.weak_bg_fill.gamma_multiply(0.55);
    let fill = rest
        .lerp_to_gamma(v.widgets.hovered.weak_bg_fill, hover)
        .lerp_to_gamma(ACCENT, picked);
    let ink = v
        .text_color()
        .lerp_to_gamma(egui::Color32::from_gray(15), picked);
    let p = ui.painter();
    p.rect_filled(rect, if tall { 18. } else { 14. }, fill);
    if response.has_focus() {
        p.rect_stroke(rect, 14., v.selection.stroke, egui::StrokeKind::Outside);
    }
    let picture = if tall {
        egui::Rect::from_center_size(
            rect.center_top() + egui::vec2(0., 24.),
            egui::vec2(46., 24.),
        )
    } else {
        egui::Rect::from_center_size(
            rect.left_center() + egui::vec2(23., 0.),
            egui::vec2(24., 14.),
        )
    };
    let line = (0..=48).map(|i| {
        let x = i as f32 / 48.;
        let y = shape(name, x) * picture.height() * 0.5;
        egui::pos2(picture.left() + x * picture.width(), picture.center().y - y)
    });
    let tone = widgets::text_color(ui, ICE).lerp_to_gamma(ink, picked);
    p.add(egui::Shape::line(
        line.collect(),
        egui::Stroke::new(1.8, tone),
    ));
    let room = if tall { size.x - 10. } else { size.x - 48. };
    let caption = widgets::fitted(ui, name, 13., room, ink);
    let at = if tall {
        egui::pos2(rect.center().x - caption.size().x * 0.5, rect.top() + 43.)
    } else {
        egui::pos2(rect.left() + 42., rect.center().y - caption.size().y * 0.5)
    };
    p.galley(at, caption, ink);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn mix_controls(ui: &mut egui::Ui, fx: &mut VoiceEffects) {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let reset = ui
            .button(tr("Reset FX"))
            .on_hover_text(tr("Return to Natural, Flat and Dry at 100% mix"));
        widgets::scroll_on_focus(&reset);
        if reset.clicked() {
            *fx = VoiceEffects::default();
        }
        let width = ui.available_width().clamp(150., 252.);
        ui.allocate_ui_with_layout(
            egui::vec2(width, 27.),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                let label = ui.label(tr("Mix"));
                // The value box and its gap take 62; the label varies by language.
                ui.spacing_mut().slider_width = (ui.available_width() - 62.).max(55.);
                let mix = volume_slider(ui, &mut fx.mix)
                    .labelled_by(label.id)
                    .on_hover_text(tr(
                        "0% keeps the clean mic. 100% uses the full effects chain.",
                    ));
                widgets::scroll_on_focus(&mix);
            },
        );
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Settings;

    #[test]
    fn effects_can_be_combined_and_reset_without_changing_the_cleanup() {
        for width in [440., 680., 875., 1100.] {
            let mut app = App::stopped(Settings {
                strength: 0.67,
                ..Default::default()
            });
            let original = app.settings.processing();
            let ctx = egui::Context::default();
            let draw = |app: &mut App, events| {
                ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 430.),
                        )),
                        time: Some(ctx.cumulative_frame_nr() as f64 * 0.2),
                        events,
                        ..Default::default()
                    },
                    |ui| app.draw_effects(ui),
                )
            };
            let click = |app: &mut App, label: &str| {
                draw(app, vec![]);
                let output = draw(app, vec![]);
                let rect = output
                    .shapes
                    .iter()
                    .find_map(|shape| match &shape.shape {
                        egui::Shape::Text(text) if text.galley.text() == label => {
                            Some(text.visual_bounding_rect())
                        }
                        _ => None,
                    })
                    .unwrap_or_else(|| panic!("Missing {label} at width {width}"));
                assert!(
                    rect.left() >= 0. && rect.right() <= width,
                    "{label} at {width}: {rect:?}"
                );
                let pos = rect.center();
                for pressed in [true, false] {
                    draw(
                        app,
                        vec![
                            egui::Event::PointerMoved(pos),
                            egui::Event::PointerButton {
                                pos,
                                button: egui::PointerButton::Primary,
                                pressed,
                                modifiers: egui::Modifiers::NONE,
                            },
                        ],
                    );
                }
            };
            for name in ["Natural", "Robot", "Flat", "Telephone", "Dry", "Echo"] {
                click(&mut app, name);
            }
            assert_eq!(
                app.params().effects,
                VoiceEffects {
                    voice: Voice::Robot,
                    filter: Filter::Telephone,
                    space: Space::Echo,
                    mix: 1.
                }
            );
            assert!(app.dirty_since.is_some());
            click(&mut app, "Reset FX");
            assert_eq!(app.settings.processing(), original);
        }
    }
}
