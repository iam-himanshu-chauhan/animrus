use crate::{
    core::input_manager::{InputAction, InputBinding, InputManager},
    dochandler::AnimRusDocument,
    rendering::compositor_cache::CompositorCache,
};

pub struct CanvasManager {
    canvas_zoom: f32,
    canvas_offset: egui::Vec2,
    pub canvas_texture: Option<egui::TextureHandle>,
    canvas_zoom_action: InputAction,
    canvas_background: egui::Color32,

    /// cache of composited tiles
    compositor_cache: CompositorCache,
}

impl CanvasManager {
    pub fn new(input_manager: &mut InputManager) -> Self {
        let canvas_zoom_action = InputAction::new("canvas.zoom");
        input_manager.bind(canvas_zoom_action.clone(), InputBinding::MouseWheel);

        Self {
            canvas_zoom: 1.0,
            canvas_offset: egui::Vec2::ZERO,
            canvas_texture: None,
            canvas_zoom_action,
            canvas_background: egui::Color32::from_rgb(45, 45, 45),
            compositor_cache: CompositorCache::new(),
        }
    }
    pub fn update_compositor(&mut self, document: &mut AnimRusDocument) -> bool {
        let drawing = &mut document.compositions[0].tracks[0].drawings[0];

        self.compositor_cache.update(drawing, &document.settings)
    }

    pub fn build_canvas_image(&self, document: &AnimRusDocument) -> egui::ColorImage {
        let width = document.settings.width;
        let height = document.settings.height;

        let mut pixels = vec![egui::Color32::TRANSPARENT; (width * height) as usize];
        let drawing = &document.compositions[0].tracks[0].drawings[0];

        for tile_y in 0..height.div_ceil(256) {
            for tile_x in 0..width.div_ceil(256) {
                let Some(tile) = self.compositor_cache.get_tile(drawing.id, tile_x, tile_y) else {
                    continue;
                };

                let tile_width = 256.min(width - tile_x * 256);
                let tile_height = 256.min(height - tile_y * 256);

                for y in 0..tile_height {
                    for x in 0..tile_width {
                        let tile_index = ((y * tile_width + x) * 4) as usize;

                        let canvas_index =
                            (((tile_y * 256 + y) * width) + (tile_x * 256 + x)) as usize;

                        pixels[canvas_index] = egui::Color32::from_rgba_unmultiplied(
                            tile[tile_index],
                            tile[tile_index + 1],
                            tile[tile_index + 2],
                            tile[tile_index + 3],
                        );
                    }
                }
            }
        }

        egui::ColorImage {
            size: [width as usize, height as usize],
            source_size: egui::vec2(width as f32, height as f32),
            pixels,
        }
    }

    pub fn update_canvas_texture(&mut self, ctx: &egui::Context, document: &AnimRusDocument) {
        let image = self.build_canvas_image(document);

        if let Some(texture) = &mut self.canvas_texture {
            texture.set(image, egui::TextureOptions::NEAREST);
        } else {
            self.canvas_texture =
                Some(ctx.load_texture("animrus_canvas", image, egui::TextureOptions::NEAREST));
        }
    }

    pub fn show_canvas(&mut self, ui: &mut egui::Ui, input_manager: &InputManager) {
        // Allocate canvas viewport
        let available_size = ui.available_size();

        let (viewport_rect, _response) =
            ui.allocate_exact_size(available_size, egui::Sense::hover());

        // Background
        ui.painter()
            .rect_filled(viewport_rect, 0.0, self.canvas_background);

        // Zoom using Input Manager
        let pointer_pos = ui.input(|i| i.pointer.hover_pos());

        let zoom_delta = input_manager.action_value(&self.canvas_zoom_action).y;

        if let Some(pointer_pos) = pointer_pos
            && viewport_rect.contains(pointer_pos)
            && zoom_delta != 0.0
        {
            let old_zoom = self.canvas_zoom;

            self.canvas_zoom = (old_zoom * (zoom_delta * 0.01).exp()).clamp(0.1, 8.0);

            let zoom_ratio = self.canvas_zoom / old_zoom;

            self.canvas_offset = pointer_pos
                - viewport_rect.center()
                - (pointer_pos - viewport_rect.center() - self.canvas_offset) * zoom_ratio;
        }

        // Draw canvas
        if let Some(texture) = &self.canvas_texture {
            let image_size = texture.size_vec2();

            let fit_scale = (viewport_rect.width() / image_size.x)
                .min(viewport_rect.height() / image_size.y)
                .min(1.0);

            let display_size = image_size * fit_scale * self.canvas_zoom;

            let image_rect = egui::Rect::from_center_size(
                viewport_rect.center() + self.canvas_offset,
                display_size,
            );

            let painter = ui.painter().with_clip_rect(viewport_rect);

            // Canvas surface
            painter.rect_filled(image_rect, 0.0, egui::Color32::WHITE);

            // Artwork
            painter.image(
                texture.id(),
                image_rect,
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );
        }
    }
}
