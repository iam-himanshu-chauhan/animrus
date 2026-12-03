use crate::core::canvas_manager::CanvasManager;
use crate::core::layout_manager::{draw_sample_artwork, show_interface};
use crate::interface::elements::timeline::Timeline;

use super::input_manager::InputManager;

use super::super::dochandler::{
    AnimRusDocument, Composition, DocumentSettings, Drawing, Layer, Track,
};

pub struct AnimrusApp {
    /// original project data
    document: AnimRusDocument,
    input_manager: InputManager,
    canvas_manager: CanvasManager,
    timeline: Timeline,
}

impl AnimrusApp {
    pub fn new(name: String) -> Self {
        let settings = DocumentSettings::new(name, 512, 512, 24);

        let mut document = AnimRusDocument::new(settings);
        let mut composition = Composition::new(1, "Main Composition".to_string());
        let mut track = Track::new(1, "Main Track".to_string());
        let mut drawing = Drawing::new(1, "Drawing 1".to_string(), 0, 1);
        let mut layer = Layer::new(1, "Background".to_string(), &document.settings);

        draw_sample_artwork(&mut layer);

        // 8. Add everything to its parent
        drawing.add_layer(layer);
        track.add_drawing(drawing);
        composition.add_track(track);
        document.add_composition(composition);

        let mut input_manager = InputManager::new();
        let canvas_manager = CanvasManager::new(&mut input_manager);

        Self {
            document,
            input_manager,
            canvas_manager,
            timeline: Timeline::new(350, 24.0),
        }
    }
}

impl eframe::App for AnimrusApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.input_manager.update(ui.ctx());

        let ctx = ui.ctx().clone();
        let canvas_changed = self.canvas_manager.update_compositor(&mut self.document);

        if canvas_changed || self.canvas_manager.canvas_texture.is_none() {
            self.canvas_manager
                .update_canvas_texture(&ctx, &self.document);
        }

        show_interface(ui, &mut self.timeline);
        self.canvas_manager.show_canvas(ui, &self.input_manager);
    }
}
