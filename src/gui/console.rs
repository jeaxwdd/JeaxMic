//! Fixed transport, metering and navigation shared by every workspace.
use super::{ACCENT, AMBER, App, GREEN, ICE, MUTED, Page, RED};
use crate::i18n::tr;
use crate::{engine::StatsSnapshot, widgets};
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Id, Layout, Rect, RichText, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, pos2, vec2,
};

const MAX_WIDTH: f32 = 1340.0;
const FLOOR: f32 = -60.0;
/// Width of the core beside the workspace: power, state, levels and mute.
pub(super) const CORE: f32 = 272.0;
/// Height of the lane that holds the navigation dock under the workspace.
pub(super) const DOCK: f32 = 78.0;

/// Height is independent of status text. Never displace a focused control
/// or a pressed pointer target when the audio state changes.
pub(super) fn nav_height(size: egui::Vec2) -> f32 {
    if size.y < 480.0 || size.x < 620.0 {
        38.0
    } else {
        56.0
    }
}

fn row(ui: &mut Ui, h: f32, fill: Color32) -> Rect {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
    ui.painter().rect_filled(rect, 0, fill);
    ui.painter().hline(
        rect.x_range(),
        rect.bottom() - 0.5,
        Stroke::new(1.0, widgets::hairline(ui.visuals().dark_mode)),
    );
    inset(rect)
}

/// The part of a full-width row that lines up with the page content.
fn inset(rect: Rect) -> Rect {
    let pad: f32 = if rect.width() < 620.0 {
        8.0
    } else if rect.width() < 900.0 {
        14.0
    } else {
        22.0
    };
    rect.shrink2(vec2(pad.max((rect.width() - MAX_WIDTH) * 0.5), 0.0))
}

impl App {
    pub(super) fn draw_console(&mut self, ui: &mut Ui) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(ui.visuals().panel_fill))
            .show(ui, |ui| {
                let size = ui.available_size();
                let compact = size.y < 480.0 || size.x < 620.0;
                let surface = ui.visuals().faint_bg_color;
                let spacing = ui.spacing().item_spacing;
                // Roomy windows get the core on the left and the dock below;
                // small ones use two rows along the top.
                let roomy = size.x >= 900.0 && size.y >= 480.0;
                let (core, rest) = ui
                    .available_rect_before_wrap()
                    .split_left_right_at_x(ui.max_rect().left() + if roomy { CORE } else { 0.0 });
                let (rest, dock) =
                    rest.split_top_bottom_at_y(rest.bottom() - if roomy { DOCK } else { 0.0 });
                let mut main = ui.new_child(
                    UiBuilder::new()
                        .id(Id::new("console-main"))
                        .max_rect(rest)
                        .layout(Layout::top_down(Align::Min)),
                );
                if roomy {
                    self.draw_core(ui, core);
                    self.draw_dock(ui, dock);
                }
                let ui = &mut main;
                ui.spacing_mut().item_spacing.y = 0.0;
                let nav = if roomy {
                    inset(Rect::from_min_size(rest.min, vec2(rest.width(), 0.0)))
                } else {
                    let nav = row(ui, nav_height(size), surface);
                    self.top_navigation(ui, nav);
                    nav
                };
                // Keep updates in a separate, persistent lane only while there
                // is something to act on. Still run focus restoration at idle.
                let mut updates = ui.new_child(
                    UiBuilder::new()
                        .id(Id::new("console-updates"))
                        .max_rect(Rect::from_min_size(
                            pos2(nav.left(), ui.cursor().top() + 3.0),
                            vec2(nav.width(), 22.0),
                        ))
                        .layout(Layout::right_to_left(Align::Center)),
                );
                self.draw_update_status(&mut updates);
                if updates.min_rect().height() > 0.0 {
                    ui.add_space(updates.min_rect().height() + 6.0);
                }
                if roomy {
                    let (title, _) =
                        ui.allocate_exact_size(vec2(rest.width(), 58.0), Sense::hover());
                    ui.painter().text(
                        pos2(nav.left() + 2.0, title.center().y + 6.0),
                        Align2::LEFT_CENTER,
                        tr(self.page.heading()),
                        widgets::heading(ui, 25.0),
                        ui.visuals().text_color(),
                    );
                } else {
                    let master = row(ui, if compact { 54.0 } else { 82.0 }, surface);
                    self.transport(ui, master, compact);
                }
                ui.spacing_mut().item_spacing = spacing;

                let pad = if compact {
                    7.0
                } else if size.x < 900.0 {
                    14.0
                } else {
                    20.0
                };
                let content = ui.available_rect_before_wrap();
                let layer = ui.layer_id();
                let first = ui.ctx().graphics_mut(|g| g.entry(layer).next_idx());
                let (enter, slide) = self.page_entrance(ui.ctx());
                let mut body = ui.new_child(
                    UiBuilder::new()
                        .id(Id::new("console-body"))
                        .max_rect(content),
                );
                body.set_clip_rect(content.intersect(ui.clip_rect()));
                body.multiply_opacity(enter);
                let scroll = &mut body.spacing_mut().scroll;
                scroll.floating = true;
                scroll.floating_width = 3.0;
                scroll.dormant_handle_opacity = 0.65;
                let max_width = match self.page {
                    Page::Record | Page::Dictation => 860.0,
                    _ => MAX_WIDTH,
                };
                egui::ScrollArea::vertical()
                    .id_salt(self.page.title())
                    .auto_shrink([false; 2])
                    .show(&mut body, |ui| {
                        let side = ((ui.available_width() - max_width) * 0.5)
                            .max(nav.left() - content.left());

                        // Use a child rect, not a frame margin (limited to 127 points)
                        // so ultrawide windows still center the working area.
                        let mut rect = ui.available_rect_before_wrap();
                        rect.min += vec2(side, pad);
                        rect.max.x -= side;
                        let mut page = ui.new_child(
                            UiBuilder::new()
                                .id(Id::new(("workspace", self.page.title())))
                                .max_rect(rect),
                        );
                        page.set_width(rect.width());
                        if size.x >= 900. {
                            page.spacing_mut().interact_size.y = 24.;
                            page.spacing_mut().button_padding = vec2(8., 4.);
                        }
                        match self.page {
                            Page::Voice => self.draw_mic_tab(&mut page),
                            Page::Soundboard => self.draw_sound_tab(&mut page),
                            Page::Record => self.draw_record_page(&mut page),
                            Page::Dictation => self.draw_dictation_page(&mut page),
                            Page::Settings => self.draw_settings_tab(&mut page),
                        }
                        ui.advance_cursor_after_rect(page.min_rect());
                        ui.add_space(pad);
                    });
                // Move only the picture: every control already answers where
                // it will come to rest.
                if slide != 0.0 {
                    let shift = egui::emath::TSTransform::from_translation(vec2(slide, 0.0));
                    ui.ctx().graphics_mut(|g| {
                        let list = g.entry(layer);
                        let last = list.next_idx();
                        list.transform_range(first, last, shift);
                    });
                }
            });
    }

    /// Opacity and sideways offset of a page that was just opened. It comes
    /// from the side its dock button is on.
    fn page_entrance(&self, ctx: &egui::Context) -> (f32, f32) {
        const SECONDS: f64 = 0.28;
        let id = Id::new("page-entrance");
        let index = Page::ALL.iter().position(|p| *p == self.page).unwrap_or(0);
        let now = ctx.input(|i| i.time);
        let (page, side, since) = ctx
            .data(|d| d.get_temp::<(usize, f32, f64)>(id))
            .unwrap_or((index, 0.0, now - SECONDS));
        let state = if page == index {
            (page, side, since)
        } else {
            (index, if index > page { 1.0 } else { -1.0 }, now)
        };
        ctx.data_mut(|d| d.insert_temp(id, state));
        let t = ((now - state.2) / SECONDS).clamp(0.0, 1.0) as f32;
        if t >= 1.0 || !widgets::motion(ctx) {
            return (1.0, 0.0);
        }
        widgets::next_frame(ctx);
        let eased = 1.0 - (1.0 - t).powi(3);
        (eased, state.1 * 36.0 * (1.0 - eased))
    }

    /// Recent mic loudness, newest first, 0 (silent) to 1 (full scale).
    fn voice_trail(&mut self, points: usize) -> Vec<f32> {
        if let Some(engine) = &self.engine {
            engine.scope_into(&mut self.scope_buf);
        } else {
            self.scope_buf.clear();
        }
        let frames = &self.scope_buf;
        #[cfg(test)]
        let frames = if frames.is_empty() {
            &self.demo_frames
        } else {
            frames
        };
        // Two history frames a point: about a second runs around the ring.
        (0..points)
            .map(|i| {
                let newest = frames.iter().rev().skip(i * 2).take(2);
                let db = newest.map(|f| f.output_db).fold(-60.0, f32::max);
                ((db + 60.0) / 54.0).clamp(0.0, 1.0)
            })
            .collect()
    }

    /// Power, state, levels and mute, in the same place on every page.
    fn draw_core(&mut self, ui: &mut Ui, area: Rect) {
        let v = ui.visuals().clone();
        let panel = Rect::from_min_max(area.min + vec2(14.0, 14.0), area.max - vec2(0.0, 14.0));
        let p = ui.painter().clone();
        p.rect(
            panel,
            26.0,
            v.faint_bg_color,
            v.widgets.noninteractive.bg_stroke,
            StrokeKind::Inside,
        );
        let inner = panel.shrink2(vec2(20.0, 18.0));
        let brand = Rect::from_min_size(inner.min, vec2(30.0, 30.0));
        widgets::paint_brand_mark(&p, brand, ACCENT);
        p.text(
            pos2(brand.right() + 10.0, brand.center().y),
            Align2::LEFT_CENTER,
            "JeaxMic",
            widgets::heading(ui, 19.0),
            v.text_color(),
        );

        let foot = Rect::from_min_max(pos2(inner.left(), inner.bottom() - 20.0), inner.max);
        let mute = Rect::from_min_max(
            pos2(inner.left(), foot.top() - 60.0),
            pos2(inner.right(), foot.top() - 14.0),
        );
        let levels = Rect::from_min_max(
            pos2(inner.left(), mute.top() - 86.0),
            pos2(inner.right(), mute.top() - 14.0),
        );
        let state = Rect::from_min_max(
            pos2(inner.left(), levels.top() - 78.0),
            pos2(inner.right(), levels.top() - 8.0),
        );
        let space = Rect::from_min_max(
            pos2(inner.left(), brand.bottom() + 8.0),
            pos2(inner.right(), state.top() - 4.0),
        );
        let size = space.height().min(space.width()).min(232.0);
        let orb = Rect::from_center_size(space.center(), vec2(size, size));
        self.power_orb(ui, orb);
        self.signal_status(ui, state, false, Align::Center);
        let stats = self.engine.as_ref().map(|e| e.stats());
        meters(ui, levels, stats, Meters::Stacked, &mut self.hold);
        self.mute_control(ui, mute);

        let mut row = ui.new_child(
            UiBuilder::new()
                .id(Id::new("console-foot"))
                .max_rect(foot)
                .layout(Layout::right_to_left(Align::Center)),
        );
        self.draw_version(&mut row);
        row.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let credit = ui
                .add(
                    egui::Label::new(RichText::new(tr("Made by jeaxwd")).size(12.0).weak())
                        .truncate()
                        .sense(Sense::click()),
                )
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text("jeaxtech.org");
            credit.widget_info(|| {
                egui::WidgetInfo::labeled(egui::WidgetType::Link, true, tr("Made by jeaxwd"))
            });
            if credit.clicked() {
                super::open_url(ui.ctx(), super::SITE);
            }
        });
    }

    /// The power button inside a ring that shows the last second of your
    /// voice, running down both sides from the top.
    fn power_orb(&mut self, ui: &mut Ui, rect: Rect) {
        const BARS: usize = 36;
        let running = self.running();
        let label = if running { "Stop" } else { "Start" };
        let radius = rect.width() * 0.5;
        let button = Rect::from_center_size(rect.center(), vec2(radius, radius) * 1.24);
        let response = control_response(ui, button, true, label);
        self.restore_settings_retry_focus(&response, true);
        if response.clicked() {
            widgets::finish_keyboard_activation(ui.ctx());
            self.toggle_running();
            ui.ctx().request_repaint();
        }
        let live = self.engine.is_some();
        let trail = self.voice_trail(BARS);
        let v = ui.visuals().clone();
        let ctx = ui.ctx().clone();
        let id = Id::new("power-orb");
        let fade = |name: &str, on: bool| {
            widgets::glide(&ctx, id.with(name), if on { 1.0 } else { 0.0 }, 12.0)
        };
        let on = fade("live", live);
        let muted = fade("muted", self.settings.mute);
        let hover = fade("hover", response.hovered());
        let press = fade("press", response.is_pointer_button_down_on());
        let level = widgets::glide(&ctx, id.with("level"), trail[0], 16.0);
        let tone =
            widgets::text_color(ui, ACCENT).lerp_to_gamma(widgets::text_color(ui, RED), muted);
        let p = ui.painter();
        let c = rect.center();
        let strength = on * (0.10 + 0.22 * level) + hover * 0.06;
        widgets::glow(p, c, radius * 1.18, tone.gamma_multiply(strength));

        let base = radius * 0.72;
        let reach = radius * 0.25;
        let quiet = v.weak_text_color().gamma_multiply(0.45);
        for (i, sample) in trail.iter().enumerate() {
            let height = widgets::glide(&ctx, id.with(i), *sample, 24.0) * on;
            // Older sound is fainter, so the newest reads first.
            let age = 1.0 - 0.6 * i as f32 / BARS as f32;
            let color = quiet.lerp_to_gamma(tone.gamma_multiply(age), on);
            let angle = (i as f32 + 0.5) / BARS as f32 * std::f32::consts::PI;
            for side in [-1.0, 1.0] {
                let way = vec2(side * angle.sin(), -angle.cos());
                let line = [c + way * base, c + way * (base + 3.0 + reach * height)];
                p.line_segment(line, Stroke::new(2.6, color));
            }
        }

        let disc = radius * (0.60 + 0.02 * hover - 0.03 * press);
        let idle = ACCENT.lerp_to_gamma(Color32::WHITE, hover * 0.2);
        let fill = idle.lerp_to_gamma(v.extreme_bg_color, on);
        p.circle(
            c,
            disc,
            fill,
            Stroke::new(1.5, tone.gamma_multiply(0.35 + 0.4 * on)),
        );
        if response.has_focus() {
            p.circle_stroke(c, disc + 4.0, Stroke::new(2.0, v.selection.stroke.color));
        }
        let ink = Color32::from_gray(15).lerp_to_gamma(tone, on);
        let icon = c - vec2(0.0, disc * 0.18);
        let r = disc * 0.27;
        let arc = (0..=24).map(|i| {
            let angle = (-50.0 + 280.0 * i as f32 / 24.0_f32).to_radians();
            icon + egui::Vec2::angled(angle) * r
        });
        p.add(egui::Shape::line(arc.collect(), Stroke::new(3.4, ink)));
        p.line_segment(
            [icon - vec2(0.0, r * 1.25), icon - vec2(0.0, r * 0.2)],
            Stroke::new(3.4, ink),
        );
        let text = widgets::fitted(ui, label, 16.0, disc * 1.5, ink);
        p.galley(
            pos2(c.x - text.size().x * 0.5, c.y + disc * 0.28),
            text,
            ink,
        );
    }

    fn mute_control(&mut self, ui: &mut Ui, rect: Rect) {
        if transport_button(ui, rect, false, self.settings.mute)
            .on_hover_text(tr("Silence your voice. Soundboard clips keep playing."))
            .clicked()
        {
            widgets::finish_keyboard_activation(ui.ctx());
            self.settings.mute = !self.settings.mute;
            self.apply_live();
            ui.ctx().request_repaint();
        }
    }

    /// The pages, on a floating dock whose highlight slides to the open one.
    fn draw_dock(&mut self, ui: &mut Ui, lane: Rect) {
        let v = ui.visuals().clone();
        let item = vec2(((lane.width() - 60.0) / 5.0).min(140.0), 54.0);
        let size = vec2(item.x * 5.0 + 12.0, item.y + 10.0);
        let dock = Rect::from_center_size(lane.center() - vec2(0.0, 7.0), size);
        let p = ui.painter().clone();
        p.rect(
            dock,
            22.0,
            v.window_fill,
            v.widgets.noninteractive.bg_stroke,
            StrokeKind::Inside,
        );
        let selected = Page::ALL.iter().position(|q| *q == self.page).unwrap_or(0);
        let at = widgets::glide(ui.ctx(), Id::new("dock-highlight"), selected as f32, 16.0);
        let first = dock.min + vec2(6.0, 5.0);
        let mark = Rect::from_min_size(first + vec2(at * item.x, 0.0), item);
        p.rect_filled(mark, 17.0, ACCENT);
        for (i, page) in Page::ALL.into_iter().enumerate() {
            let target = Rect::from_min_size(first + vec2(i as f32 * item.x, 0.0), item);
            let (caption, dot, response) = self.navigation_item(ui, page, target);
            // Ink follows the highlight, so it stays readable on the way.
            let near = 1.0 - (at - i as f32).abs().min(1.0);
            let hover = widgets::glide(
                ui.ctx(),
                response.id.with("hover"),
                if response.hovered() { 1.0 } else { 0.0 },
                18.0,
            );
            let fg = v
                .weak_text_color()
                .lerp_to_gamma(v.text_color(), hover)
                .lerp_to_gamma(Color32::from_gray(15), near);
            if response.has_focus() {
                p.rect_stroke(target, 17.0, v.selection.stroke, StrokeKind::Outside);
            }
            let icon = pos2(
                target.center().x,
                target.top() + 18.0 - 2.0 * hover * (1.0 - near),
            );
            widgets::paint_nav_icon(&p, icon, page.icon(), fg);
            let text = widgets::fitted(ui, page.title(), 12.5, item.x - 10.0, fg);
            p.galley(
                pos2(target.center().x - text.size().x * 0.5, target.top() + 32.0),
                text,
                fg,
            );
            if let Some(color) = dot {
                p.circle(
                    icon + vec2(13.0, -6.0),
                    4.0,
                    color,
                    Stroke::new(1.5, v.window_fill),
                );
                response.on_hover_text(tr(caption));
            }
        }
    }

    fn top_navigation(&mut self, ui: &mut Ui, bar: Rect) {
        let narrow = bar.width() < 560.0;
        let icons = bar.width() >= 628.0;
        let mark = if narrow { 22.0 } else { 27.0 };
        let center = bar.center().y;
        let brand = Rect::from_center_size(pos2(bar.left() + mark * 0.5, center), vec2(mark, mark));
        widgets::paint_brand_mark(ui.painter(), brand, ACCENT);
        if !narrow {
            ui.painter().text(
                pos2(brand.right() + 9.0, center),
                Align2::LEFT_CENTER,
                tr("JeaxMic"),
                widgets::heading(ui, 18.0),
                ui.visuals().text_color(),
            );
        }
        let version_width = if cfg!(debug_assertions) && bar.width() > 830.0 {
            125.0
        } else {
            63.0
        };
        let version = Rect::from_min_max(pos2(bar.right() - version_width, bar.top()), bar.max);
        let mut v = ui.new_child(
            UiBuilder::new()
                .id(Id::new("console-version"))
                .max_rect(version)
                .layout(Layout::right_to_left(Align::Center)),
        );
        self.draw_version(&mut v);
        if version_width > 90.0 {
            v.label(
                RichText::new(tr("dev build"))
                    .size(11.0)
                    .color(widgets::text_color(ui, AMBER)),
            )
            .on_hover_text(tr("Development build with automatic updates disabled"));
        }
        let start = bar.left() + if narrow { 28.0 } else { 132.0 };
        let available = version.left() - start;
        let font = widgets::heading(ui, if narrow { 12.0 } else { 13.5 });
        let widths = Page::ALL.map(|p| {
            ui.painter()
                .layout_no_wrap(tr(p.title()), font.clone(), Color32::WHITE)
                .size()
                .x
        });
        let total = widths.iter().sum::<f32>();
        let icon_space = if icons && available >= total + 150.0 {
            22.0
        } else {
            0.0
        };
        let gutter = ((available - total) / 5.0 - icon_space).clamp(0.0, 40.0);
        let mut x = start + (available - total - 5.0 * (icon_space + gutter)).max(0.0) * 0.5;
        for (page, width) in Page::ALL.into_iter().zip(widths) {
            let width = width + icon_space + gutter;
            let rect = Rect::from_min_size(pos2(x, bar.top()), vec2(width, bar.height()));
            x += width;
            let target = rect.shrink2(vec2(1.0, 3.0));
            let (caption, dot, response) = self.navigation_item(ui, page, target);
            let selected = self.page == page;
            let paint = ui.painter();
            let fg = if selected {
                Color32::from_gray(15)
            } else if response.hovered() {
                ui.visuals().text_color()
            } else {
                ui.visuals().weak_text_color()
            };
            if response.hovered() && !selected {
                paint.rect_filled(
                    target.shrink2(vec2(0.0, 2.0)),
                    12.0,
                    ui.visuals().widgets.hovered.weak_bg_fill,
                );
            }
            if selected {
                paint.rect_filled(target.shrink2(vec2(0.0, 2.0)), 12.0, ACCENT);
            }
            if response.has_focus() {
                paint.rect_stroke(
                    target,
                    5.0,
                    ui.visuals().selection.stroke,
                    StrokeKind::Inside,
                );
            }
            if icon_space > 0.0 {
                widgets::paint_nav_icon(
                    paint,
                    pos2(rect.left() + gutter * 0.5 + 7.0, center),
                    page.icon(),
                    fg,
                );
            }
            paint.text(
                pos2(rect.center().x + icon_space * 0.5, center),
                Align2::CENTER_CENTER,
                tr(page.title()),
                font.clone(),
                fg,
            );
            if let Some(c) = dot {
                paint.circle_filled(
                    pos2(rect.right() - gutter * 0.25 - 2.0, center - 9.0),
                    3.0,
                    c,
                );
                response.on_hover_text(tr(caption));
            }
        }
    }

    /// One page button: what it announces, its activity dot, and its response.
    fn navigation_item(
        &mut self,
        ui: &mut Ui,
        page: Page,
        target: Rect,
    ) -> (&'static str, Option<Color32>, egui::Response) {
        let (caption, dot) = match page {
            Page::Record if self.recorder.is_some() => {
                if self.recorder.as_ref().is_some_and(|r| r.is_stopping()) {
                    ("Record  • finishing", Some(ACCENT))
                } else {
                    ("Record  ⏺ REC", Some(RED))
                }
            }
            Page::Dictation if self.dictating.is_some() => {
                if self
                    .dictating
                    .as_ref()
                    .is_some_and(|r| r.recorder.is_stopping())
                {
                    ("Speech to text  • finishing", Some(ACCENT))
                } else {
                    ("Speech to text  • listening", Some(AMBER))
                }
            }
            _ => (page.title(), None),
        };
        let response = ui
            .interact(
                target,
                Id::new(("jeaxmic-tab", page.title())),
                Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand);
        if response.clicked() {
            self.finish_pad_rename(true);
            if self.page != page {
                self.cancel_capture();
            }
            self.page = page;
        }
        let selected = self.page == page;
        response.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tr(caption))
        });
        ui.ctx()
            .accesskit_node_builder(response.id, |node| node.set_selected(selected));
        (caption, dot, response)
    }

    fn transport(&mut self, ui: &mut Ui, bar: Rect, compact: bool) {
        let wide = bar.width() > 825.0;
        let action_width = if compact {
            if bar.width() < 520.0 { 62.0 } else { 78.0 }
        } else if wide {
            124.0
        } else {
            88.0
        };
        let gap = if compact { 6.0 } else { 10.0 };
        let h = if compact { 32.0 } else { 46.0 };
        let right = Rect::from_center_size(
            pos2(bar.right() - action_width * 0.5, bar.center().y),
            vec2(action_width, h),
        );
        let left = right.translate(vec2(-action_width - gap, 0.0));
        let running = self.running();
        let start = transport_button(ui, left, true, running);
        self.restore_settings_retry_focus(&start, true);
        if start.clicked() {
            widgets::finish_keyboard_activation(ui.ctx());
            self.toggle_running();
            ui.ctx().request_repaint();
        }
        self.mute_control(ui, right);
        let state_width = if compact {
            (bar.width() * 0.29).clamp(116.0, 220.0)
        } else {
            (bar.width() * 0.247).min(300.0)
        };
        let state_rect = Rect::from_min_size(bar.min, vec2(state_width, bar.height()));
        self.signal_status(ui, state_rect, compact, Align::Min);
        let spacing = if compact {
            10.0
        } else if wide {
            30.0
        } else {
            18.0
        };
        let meter = Rect::from_min_max(
            pos2(state_rect.right() + spacing, bar.top()),
            pos2(left.left() - spacing, bar.bottom()),
        );
        if !compact {
            for x in [meter.left() - spacing * 0.5, meter.right() + spacing * 0.5] {
                ui.painter().vline(
                    x,
                    bar.top() + 17.0..=bar.bottom() - 17.0,
                    Stroke::new(1.0, widgets::hairline(ui.visuals().dark_mode)),
                );
            }
        }
        let stats = self.engine.as_ref().map(|e| e.stats());
        let style = if compact {
            Meters::Compact
        } else {
            Meters::Row
        };
        meters(ui, meter, stats, style, &mut self.hold);
    }

    fn signal_status(&self, ui: &mut Ui, rect: Rect, compact: bool, align: Align) {
        let (state, color) = match (self.engine.is_some(), self.settings.mute) {
            (true, true) => ("Muted", RED),
            (true, false) => ("Live", GREEN),
            (false, _) if self.waiting_for_device => ("Waiting for a device", AMBER),
            (false, _) => ("Stopped", MUTED),
        };
        let output = self.settings.output.trim();
        let route = if output.is_empty() {
            "Choose an output".to_owned()
        } else {
            format!("To {output}")
        };
        let mut details = Vec::new();
        if self.save_error.is_some() {
            details.push("Settings not saved · retrying…");
        }
        if self.default_mic_sync.attempted.is_some() {
            details.push("Default mic change pending");
        }
        let voice = self.status.0.strip_prefix("Running · voice ");
        if self.status.0 != "Stopped" && voice.is_none() {
            details.push(self.status.0.as_str());
        }
        if self.waiting_for_device {
            details.push("Stop cancels the wait");
        }
        let tone = if self.save_error.is_some() {
            RED
        } else if self.default_mic_sync.attempted.is_some() {
            AMBER
        } else {
            self.status.1
        };
        let warning = details.first().copied();
        if !output.is_empty() || !self.waiting_for_device {
            details.push(&route);
        }
        let probability = voice.map(|value| format!("Speech probability  {value}"));
        if let Some(value) = &probability {
            details.push(value);
        }
        if let Some(error) = &self.save_error {
            details.push(error);
        }
        let mut s = ui.new_child(
            UiBuilder::new()
                .id(Id::new("signal-state"))
                .max_rect(rect)
                .layout(Layout::top_down(align)),
        );
        s.spacing_mut().item_spacing.y = if compact { 1.0 } else { 3.0 };
        // The core has room to say what is wrong in full.
        let whole = align == Align::Center && warning.is_some();
        let extra = !compact && !whole && details.len() > 1;
        let height = if compact {
            34.0
        } else if extra || whole {
            64.0
        } else {
            46.0
        };
        s.add_space(((rect.height() - height) * 0.5).max(0.0));
        let size = if compact {
            12.0
        } else if self.waiting_for_device {
            15.0
        } else {
            19.0
        };
        s.add(
            egui::Label::new(
                RichText::new(format!("• {}", tr(state)))
                    .font(widgets::heading(ui, size))
                    .color(widgets::text_color(ui, color)),
            )
            .truncate(),
        );
        let line = warning.unwrap_or(&route);
        let fg = if warning.is_some() {
            widgets::text_color(ui, tone)
        } else {
            ui.visuals().weak_text_color()
        };
        let line = RichText::new(tr(line)).size(if compact { 11.0 } else { 12.5 });
        let line = egui::Label::new(line.color(fg));
        s.add(if whole { line.wrap() } else { line.truncate() });
        if extra {
            s.add(egui::Label::new(RichText::new(tr(details[1])).size(11.5).weak()).truncate());
        }
        ui.interact(rect, Id::new("output-route"), Sense::hover())
            .on_hover_ui(|ui| {
                ui.label(tr(state));
                for text in details {
                    ui.label(tr(text));
                }
            });
    }
}

fn control_response(ui: &Ui, rect: Rect, power: bool, label: &str) -> egui::Response {
    let response = ui
        .interact(rect, Id::new(("console-transport", power)), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    response.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), tr(label))
    });
    response
}

fn transport_button(ui: &mut Ui, rect: Rect, power: bool, active: bool) -> egui::Response {
    let (label, fill) = match (power, active) {
        (true, false) => ("Start", Some(ACCENT)),
        (true, true) => ("Stop", None),
        (false, true) => ("Unmute", Some(RED)),
        (false, false) => ("Mute", None),
    };
    let response = control_response(ui, rect, power, label);
    let v = ui.visuals();
    let style = ui.style().interact(&response);
    let bg = fill.map(|c| {
        if response.is_pointer_button_down_on() {
            c.gamma_multiply(0.8)
        } else if response.hovered() {
            c.lerp_to_gamma(Color32::WHITE, 0.18)
        } else {
            c
        }
    });
    let fg = if bg.is_some() {
        Color32::from_gray(15)
    } else {
        v.text_color()
    };
    let p = ui.painter();
    p.rect(
        rect,
        rect.height() * 0.34,
        bg.unwrap_or(style.weak_bg_fill),
        if bg.is_some() {
            Stroke::NONE
        } else {
            style.bg_stroke
        },
        StrokeKind::Inside,
    );
    if response.has_focus() {
        p.rect_stroke(
            rect.expand(2.0),
            rect.height() * 0.34 + 2.0,
            v.selection.stroke,
            StrokeKind::Inside,
        );
    }
    let icon = rect.width() >= 90.0;
    let room = rect.width() - if icon { 38.0 } else { 8.0 };
    let size = if rect.width() < 70.0 { 12.0 } else { 15.0 };
    let text = widgets::fitted(ui, label, size, room, fg);
    let at = rect.center() - text.size() * 0.5 + vec2(if icon { 10.0 } else { 0.0 }, 0.0);
    p.galley(at, text, fg);
    if icon {
        let c = pos2(at.x - 14.0, rect.center().y);
        if power && active {
            p.rect_filled(Rect::from_center_size(c, vec2(10.0, 10.0)), 2.0, fg);
        } else if power {
            p.add(egui::Shape::convex_polygon(
                vec![
                    c + vec2(-4.0, -6.0),
                    c + vec2(6.0, 0.0),
                    c + vec2(-4.0, 6.0),
                ],
                fg,
                Stroke::NONE,
            ));
        } else {
            widgets::paint_nav_icon(p, c, widgets::NavIcon::Voice, fg);
            if !active {
                p.line_segment(
                    [c + vec2(-6.0, 6.0), c + vec2(6.0, -6.0)],
                    Stroke::new(1.7, fg),
                );
            }
        }
    }
    response
}

fn db(peak: f32) -> f32 {
    if peak.is_finite() {
        (20.0 * peak.max(1e-6).log10()).clamp(FLOOR, 0.0)
    } else {
        FLOOR
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Meters {
    /// One line each, small.
    Compact,
    /// One line each, with a scale below.
    Row,
    /// Name and value above each bar.
    Stacked,
}

fn meters(ui: &Ui, rect: Rect, stats: Option<StatsSnapshot>, style: Meters, hold: &mut [f32; 2]) {
    // Mic is pre-mix. Clips can still raise the output while the mic is muted.
    let levels = stats
        .as_ref()
        .map(|s| [db(s.mic_peak), db(s.out_peak)])
        .unwrap_or([FLOOR; 2]);
    let p = ui.painter_at(rect);
    let v = ui.visuals();
    let weak = v.weak_text_color();
    let stacked = style == Meters::Stacked;
    let readout = stacked || rect.width() >= 254.0;
    let names = ["MIC", "MIX"].map(|name| widgets::fitted(ui, name, 11.5, 90.0, weak));
    let x = rect.left()
        + if stacked {
            0.0
        } else {
            names[0].size().x.max(names[1].size().x) + 8.0
        };
    let w = (rect.right() - x - if readout && !stacked { 63.0 } else { 0.0 }).max(8.0);
    let h = if style == Meters::Compact { 6.0 } else { 8.0 };
    let step = match style {
        Meters::Compact => 9.0,
        Meters::Row => 13.0,
        Meters::Stacked => rect.height() * 0.25,
    };
    let y = rect.center().y - if style == Meters::Row { 7.0 } else { 0.0 };
    for (idx, level) in levels.into_iter().enumerate() {
        let center = y + if idx == 0 { -step } else { step };
        let (text_y, bar_y) = if stacked {
            (center - 7.0, center + 9.0)
        } else {
            (center, center)
        };
        let name = names[idx].clone();
        p.galley(pos2(rect.left(), text_y - name.size().y * 0.5), name, weak);
        let text = if level <= FLOOR {
            "—".to_owned()
        } else {
            format!("{level:.1}")
        };
        if readout {
            p.text(
                pos2(rect.right(), text_y),
                Align2::RIGHT_CENTER,
                format!("{text} dB"),
                FontId::monospace(11.5),
                v.text_color(),
            );
        }
        let track = Rect::from_min_size(pos2(x, bar_y - h * 0.5), vec2(w, h));
        p.rect_filled(track, h * 0.5, v.extreme_bg_color);
        let shown = widgets::glide(ui.ctx(), Id::new(("console-level", idx)), level, 30.0);
        let at = |db: f32| x + w * (1.0 - db / FLOOR);
        let tone = if level > -6.0 {
            RED
        } else if level > -12.0 {
            AMBER
        } else if idx == 0 {
            ACCENT
        } else {
            ICE
        };
        if shown > FLOOR {
            let color = if v.dark_mode {
                tone
            } else {
                widgets::text_color(ui, tone).lerp_to_gamma(tone, 0.25)
            };
            let fill = Rect::from_x_y_ranges(x..=at(shown).max(x + h), track.y_range());
            p.rect_filled(fill, h * 0.5, color);
        }
        // Where loud (-12) and too loud (-6) begin.
        for mark in [-12.0, -6.0] {
            p.vline(
                at(mark),
                track.y_range(),
                Stroke::new(1.0, v.faint_bg_color),
            );
        }
        // Let a transient remain visible while the next frame is quieter.
        let dt = ui.input(|i| i.stable_dt).min(0.1);
        hold[idx] = level.max(hold[idx] - 20.0 * dt);
        if hold[idx] > level && stats.is_some() {
            p.vline(
                at(hold[idx]),
                track.y_range(),
                Stroke::new(2., v.text_color()),
            );
        }
        let area = Rect::from_min_size(
            pos2(rect.left(), center - step),
            vec2(rect.width(), step * 2.0),
        );
        let response = ui.interact(area, Id::new(("console-meter", idx)), Sense::hover());
        let name = tr(if idx == 0 {
            "Processed mic before clips"
        } else {
            "Output including clips"
        });
        response.widget_info(|| {
            egui::WidgetInfo::labeled(
                egui::WidgetType::Label,
                ui.is_enabled(),
                format!("{name} · {text} dB"),
            )
        });
        response.on_hover_text(name);
    }
    if style == Meters::Row {
        for mark in [-60, -48, -36, -24, -12, -6, 0] {
            if w < 240.0 && matches!(mark, -6 | -48 | -24) {
                continue;
            }
            p.text(
                pos2(x + w * (1.0 + mark as f32 / 60.0), y + step + 12.0),
                Align2::CENTER_TOP,
                mark.to_string(),
                FontId::monospace(10.0),
                weak,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn meter_scale_limits_and_invalid_samples() {
        for value in [0., -1., 1e-6, f32::NAN, f32::INFINITY] {
            assert_eq!(db(value), FLOOR);
        }
        assert!((db(0.1) + 20.).abs() < 0.001);
        assert!((db(0.5) + 6.0206).abs() < 0.001);
        assert_eq!(db(1.5), 0.);
    }
}
