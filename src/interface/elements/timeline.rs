use crate::interface::{
    components::{icon::Icon, panel::Panel},
    theme::{ThemeColors, ThemeSpacing},
};

pub struct Timeline {
    playing: bool,
    fps: f32,
    total_frames: i32,
    current_frame: f32,
    start_frame: i32,
    end_frame: i32,
    pixels_per_frame: f32,
    frame_accumulator: f32,
    window_drag: SlidingWindowDragMode,
    drag_anchor_frame: i32,
    drag_initial_start: i32,
    drag_initial_end: i32,
}

///determines the dragging state of the sliding window of timeline
#[derive(Clone, Copy, PartialEq, Eq)]
enum SlidingWindowDragMode {
    None,
    Move,
    ResizeStart,
    ResizeEnd,
}

struct TimelineGeometry {
    ///The full timeline canvas area allocated inside the horizontal scroll area
    rect: egui::Rect,

    ///The top box—the frame ruler where frame numbers, tick marks, and playhead scrubbing live
    track_rect: egui::Rect,

    ///The bottom box—the range window bar where the blue sliding range and its left/right resize handles live.
    win_rect: egui::Rect,
}

impl TimelineGeometry {
    fn new(rect: egui::Rect, track_height: f32, window_bar_height: f32) -> Self {
        let track_rect =
            egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), track_height));
        let win_rect = egui::Rect::from_min_size(
            egui::pos2(rect.min.x, track_rect.max.y + 8.0),
            egui::vec2(rect.width(), window_bar_height),
        );
        Self {
            rect,
            track_rect,
            win_rect,
        }
    }

    fn frame_to_x(&self, frame: f32, pixels_per_frame: f32) -> f32 {
        self.rect.min.x + frame * pixels_per_frame
    }

    fn x_to_frame(&self, x: f32, pixels_per_frame: f32, total_frames: i32) -> i32 {
        (((x - self.rect.min.x) / pixels_per_frame).round() as i32).clamp(0, total_frames - 1)
    }
}

impl Timeline {
    pub fn new(total_frames: i32, fps: f32) -> Self {
        let total = total_frames.max(2);
        Self {
            playing: false,
            fps: fps.max(1.0),
            total_frames: total,
            current_frame: 0.0,
            start_frame: 0,
            end_frame: total - 1,
            pixels_per_frame: 10.0,
            frame_accumulator: 0.0,
            window_drag: SlidingWindowDragMode::None,
            drag_anchor_frame: 0,
            drag_initial_start: 0,
            drag_initial_end: total - 1,
        }
    }

    fn advance(&mut self, dt: f32) {
        if !self.playing {
            return;
        }

        let span = (self.end_frame - self.start_frame).max(1) as f32;
        self.frame_accumulator += dt * self.fps;

        let step = self.frame_accumulator.floor();
        if step >= 1.0 {
            self.frame_accumulator -= step;
            self.current_frame += step;

            let max_f = self.end_frame as f32;
            let min_f = self.start_frame as f32;
            if self.current_frame > max_f {
                self.current_frame = min_f + ((self.current_frame - min_f) % span);
            }
        }
    }

    pub fn zoom_fit(&mut self, available_width: f32) {
        self.pixels_per_frame = (available_width / self.total_frames as f32).clamp(1.0, 48.0);
    }

    pub fn zoom_in(&mut self) {
        self.pixels_per_frame = (self.pixels_per_frame * 1.25).min(48.0);
    }

    pub fn zoom_out(&mut self, min_ppf: f32) {
        self.pixels_per_frame = (self.pixels_per_frame * 0.8).max(min_ppf.max(1.0));
    }

    fn draw_frame_ruler(&self, painter: &egui::Painter, geom: &TimelineGeometry) {
        painter.rect_filled(geom.track_rect, 4.0, egui::Color32::from_gray(32));

        let active_x0 = geom.frame_to_x(self.start_frame as f32, self.pixels_per_frame);
        let active_x1 = geom.frame_to_x((self.end_frame + 1) as f32, self.pixels_per_frame);
        painter.rect_filled(
            egui::Rect::from_x_y_ranges(active_x0..=active_x1, geom.track_rect.y_range()),
            0.0,
            egui::Color32::from_gray(46),
        );

        let label_step = ((70.0 / self.pixels_per_frame).ceil() as i32).max(1);
        for f in 0..self.total_frames {
            let x = geom.frame_to_x(f as f32 + 0.5, self.pixels_per_frame);
            let is_major = f % label_step == 0 || f == 0 || f == self.total_frames - 1;
            let tick_top = if is_major {
                geom.track_rect.max.y - 18.0
            } else {
                geom.track_rect.max.y - 8.0
            };

            painter.line_segment(
                [
                    egui::pos2(x, tick_top),
                    egui::pos2(x, geom.track_rect.max.y),
                ],
                egui::Stroke::new(
                    1.0,
                    if is_major {
                        egui::Color32::from_gray(150)
                    } else {
                        egui::Color32::from_gray(85)
                    },
                ),
            );

            if is_major && self.pixels_per_frame >= 3.0 {
                painter.text(
                    egui::pos2(x + 2.0, geom.track_rect.min.y + 4.0),
                    egui::Align2::LEFT_TOP,
                    format!("{f}"),
                    egui::FontId::proportional(11.0),
                    egui::Color32::from_gray(200),
                );
            }
        }
    }

    fn update_and_draw_playhead(
        &mut self,
        painter: &egui::Painter,
        geom: &TimelineGeometry,
        response: &egui::Response,
    ) {
        if self.window_drag == SlidingWindowDragMode::None
            && (response.dragged() || response.clicked())
            && let Some(pos) = response.interact_pointer_pos()
            && geom.track_rect.contains(pos)
        {
            self.playing = false;
            let raw_frame = ((pos.x - geom.rect.min.x) / self.pixels_per_frame)
                .clamp(0.0, (self.total_frames - 1) as f32);
            self.current_frame = raw_frame.round();
        }

        let head_x = geom.frame_to_x(self.current_frame + 0.5, self.pixels_per_frame);
        painter.line_segment(
            [
                egui::pos2(head_x, geom.track_rect.min.y),
                egui::pos2(head_x, geom.win_rect.max.y),
            ],
            egui::Stroke::new(2.0, egui::Color32::from_rgb(245, 95, 75)),
        );
        painter.circle_filled(
            egui::pos2(head_x, geom.track_rect.min.y + 6.0),
            5.0,
            egui::Color32::from_rgb(245, 95, 75),
        );
    }

    fn update_window_drag(
        &mut self,
        geom: &TimelineGeometry,
        response: &egui::Response,
        left_handle: egui::Rect,
        right_handle: egui::Rect,
        selected_rect: egui::Rect,
    ) {
        if response.drag_started()
            && let Some(pos) = response.interact_pointer_pos()
            && geom.win_rect.expand(4.0).contains(pos)
        {
            self.drag_anchor_frame =
                geom.x_to_frame(pos.x, self.pixels_per_frame, self.total_frames);
            self.drag_initial_start = self.start_frame;
            self.drag_initial_end = self.end_frame;

            self.window_drag = if left_handle.expand(3.0).contains(pos) {
                SlidingWindowDragMode::ResizeStart
            } else if right_handle.expand(3.0).contains(pos) {
                SlidingWindowDragMode::ResizeEnd
            } else if selected_rect.contains(pos) {
                SlidingWindowDragMode::Move
            } else {
                SlidingWindowDragMode::None
            };
        }

        if response.dragged()
            && self.window_drag != SlidingWindowDragMode::None
            && let Some(pos) = response.interact_pointer_pos()
        {
            let frame_now = geom.x_to_frame(pos.x, self.pixels_per_frame, self.total_frames);
            let delta = frame_now - self.drag_anchor_frame;

            match self.window_drag {
                SlidingWindowDragMode::Move => {
                    let span = self.drag_initial_end - self.drag_initial_start;
                    let new_start = (self.drag_initial_start + delta)
                        .clamp(0, (self.total_frames - 1 - span).max(0));
                    self.start_frame = new_start;
                    self.end_frame = (new_start + span).min(self.total_frames - 1);
                }
                SlidingWindowDragMode::ResizeStart => {
                    self.start_frame =
                        (self.drag_initial_start + delta).clamp(0, (self.end_frame - 1).max(0));
                }
                SlidingWindowDragMode::ResizeEnd => {
                    self.end_frame = (self.drag_initial_end + delta).clamp(
                        (self.start_frame + 1).min(self.total_frames - 1),
                        self.total_frames - 1,
                    );
                }
                SlidingWindowDragMode::None => {}
            }
        }

        if response.drag_stopped() {
            self.window_drag = SlidingWindowDragMode::None;
        }
    }

    // handle for the sliding window
    fn draw_handle_grip(painter: &egui::Painter, handle: egui::Rect, color: egui::Color32) {
        painter.rect_filled(handle, 3.0, color);
        painter.line_segment(
            [
                egui::pos2(handle.center().x, handle.top() + 4.0),
                egui::pos2(handle.center().x, handle.bottom() - 4.0),
            ],
            egui::Stroke::new(1.5, egui::Color32::from_rgb(20, 35, 55)),
        );
    }

    fn update_and_draw_range_window(
        &mut self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        geom: &TimelineGeometry,
        response: &egui::Response,
    ) {
        painter.rect_filled(geom.win_rect, 4.0, egui::Color32::from_gray(26));

        let handle_w = 8.0;
        let win_x0 = geom.frame_to_x(self.start_frame as f32, self.pixels_per_frame);
        let win_x1 = geom.frame_to_x((self.end_frame + 1) as f32, self.pixels_per_frame);
        let selected_rect = egui::Rect::from_x_y_ranges(
            win_x0..=win_x1.max(win_x0 + handle_w * 2.0),
            geom.win_rect.y_range(),
        );

        painter.rect_filled(selected_rect, 4.0, egui::Color32::from_rgb(70, 125, 195));

        let left_handle = egui::Rect::from_min_max(
            selected_rect.min,
            egui::pos2(
                (selected_rect.min.x + handle_w).min(selected_rect.max.x),
                selected_rect.max.y,
            ),
        );
        let right_handle = egui::Rect::from_min_max(
            egui::pos2(
                (selected_rect.max.x - handle_w).max(selected_rect.min.x),
                selected_rect.min.y,
            ),
            selected_rect.max,
        );

        let hover_pos = ui.input(|i| i.pointer.hover_pos());
        let over_left_handle = self.window_drag == SlidingWindowDragMode::ResizeStart
            || (self.window_drag == SlidingWindowDragMode::None
                && hover_pos.is_some_and(|p| left_handle.expand(3.0).contains(p)));
        let over_right_handle = self.window_drag == SlidingWindowDragMode::ResizeEnd
            || (self.window_drag == SlidingWindowDragMode::None
                && hover_pos.is_some_and(|p| right_handle.expand(3.0).contains(p)));

        if over_left_handle || over_right_handle {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }

        let left_color = if over_left_handle {
            egui::Color32::from_rgb(255, 210, 90)
        } else {
            egui::Color32::from_rgb(130, 215, 255)
        };
        let right_color = if over_right_handle {
            egui::Color32::from_rgb(255, 210, 90)
        } else {
            egui::Color32::from_rgb(130, 215, 255)
        };

        Self::draw_handle_grip(painter, left_handle, left_color);
        Self::draw_handle_grip(painter, right_handle, right_color);

        painter.text(
            selected_rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("{}..{}", self.start_frame, self.end_frame),
            egui::FontId::proportional(11.0),
            egui::Color32::WHITE,
        );

        self.update_window_drag(geom, response, left_handle, right_handle, selected_rect);
    }

    fn draw_timeline(&mut self, ui: &mut egui::Ui) {
        let track_height = 56.0;
        let window_bar_height = 22.0;
        let total_height = track_height + window_bar_height + 10.0;

        let min_ppf = (ui.available_width() / self.total_frames as f32).max(1.0);
        self.pixels_per_frame = self.pixels_per_frame.clamp(min_ppf, 48.0);

        let content_width =
            (self.total_frames as f32 * self.pixels_per_frame).max(ui.available_width());

        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(content_width, total_height),
            egui::Sense::click_and_drag(),
        );

        let visible_rect = rect.intersect(ui.clip_rect());
        let pointer_over_timeline = ui.input(|i| {
            i.pointer
                .hover_pos()
                .is_some_and(|pos| visible_rect.contains(pos))
        });

        if pointer_over_timeline {
            let zoom_delta = ui.input(|i| {
                if i.modifiers.command || i.modifiers.ctrl {
                    if i.smooth_scroll_delta.y != 0.0 {
                        i.smooth_scroll_delta.y
                    } else {
                        i.events
                            .iter()
                            .filter_map(|e| match e {
                                egui::Event::MouseWheel { delta, .. } => Some(delta.y),
                                _ => None,
                            })
                            .sum()
                    }
                } else {
                    0.0
                }
            });

            if zoom_delta != 0.0 {
                // zoom speed
                let factor = (zoom_delta * 0.020).exp();
                self.pixels_per_frame = (self.pixels_per_frame * factor).clamp(min_ppf, 48.0);
                ui.request_repaint();
            }
        }
        let painter = ui.painter_at(rect);
        let geom = TimelineGeometry::new(rect, track_height, window_bar_height);

        self.draw_frame_ruler(&painter, &geom);
        self.update_and_draw_playhead(&painter, &geom, &response);
        self.update_and_draw_range_window(ui, &painter, &geom, &response);
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let dt = ui.input(|i| i.unstable_dt).min(0.1);
        self.advance(dt);
        if self.playing {
            ui.request_repaint();
        }

        ui.vertical(|ui| {
            self.toolbar(ui);
            Panel::separator(ui);

            let zooming = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
            let scroll_source = if zooming {
                egui::scroll_area::ScrollSource::NONE
            } else {
                egui::scroll_area::ScrollSource::ALL
            };

            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .scroll_source(scroll_source)
                .show(ui, |ui| {
                    self.draw_timeline(ui);
                });
        });
    }

    fn toolbar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            ui.add_space(5.0);

            if Icon::new(
                "previous",
                ThemeColors::text_secondary(ui),
                ThemeColors::text_primary(ui),
            )
            .size(ThemeSpacing::ICON_SIZE)
            .hover_color(ThemeColors::text_primary(ui))
            .show(ui)
            .clicked()
            {
                self.playing = false;
                self.current_frame = self.start_frame as f32;
            }

            let play_icon = if self.playing { "pause" } else { "play" };
            if Icon::new(
                play_icon,
                ThemeColors::text_secondary(ui),
                ThemeColors::text_primary(ui),
            )
            .size(ThemeSpacing::ICON_SIZE)
            .hover_color(ThemeColors::text_primary(ui))
            .show(ui)
            .clicked()
            {
                self.playing = !self.playing;
            }

            if Icon::new(
                "next",
                ThemeColors::text_secondary(ui),
                ThemeColors::text_primary(ui),
            )
            .size(ThemeSpacing::ICON_SIZE)
            .hover_color(ThemeColors::text_primary(ui))
            .show(ui)
            .clicked()
            {
                self.playing = false;
                let max_f = self.end_frame as f32;
                self.current_frame = (self.current_frame + 1.0).min(max_f);
            }

            ui.separator();

            ui.label(
                egui::RichText::new(format!("{} FPS", self.fps as i32))
                    .color(ThemeColors::text_secondary(ui)),
            );

            let min_ppf = (ui.available_width() / self.total_frames as f32).max(1.0);

            if Icon::new(
                "zoom_out",
                ThemeColors::text_secondary(ui),
                ThemeColors::text_primary(ui),
            )
            .size(ThemeSpacing::ICON_SIZE + 3.0)
            .hover_color(ThemeColors::text_primary(ui))
            .show(ui)
            .clicked()
            {
                self.zoom_out(min_ppf);
            }

            if Icon::new(
                "zoom_in",
                ThemeColors::text_secondary(ui),
                ThemeColors::text_primary(ui),
            )
            .size(ThemeSpacing::ICON_SIZE + 3.0)
            .hover_color(ThemeColors::text_primary(ui))
            .show(ui)
            .clicked()
            {
                self.zoom_in();
            }

            if Icon::new(
                "fit_timeline",
                ThemeColors::text_secondary(ui),
                ThemeColors::text_primary(ui),
            )
            .size(ThemeSpacing::ICON_SIZE + 3.0)
            .hover_color(ThemeColors::text_primary(ui))
            .show(ui)
            .clicked()
            {
                self.zoom_fit(ui.available_width());
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("Frame {}", self.current_frame as i32 + 1))
                        .color(ThemeColors::text_secondary(ui)),
                );
            });
        });
        ui.add_space(10.0);
    }
}
