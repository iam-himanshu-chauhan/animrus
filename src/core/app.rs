use crate::core::canvas_manager::CanvasManager;
use crate::core::layout_manager::{
    draw_sample_artwork, show_drawing_page, show_under_construction_page,
};
use crate::core::page_manager::Page;
use crate::interface::elements::timeline::Timeline;

use super::input_manager::InputManager;

use super::super::dochandler::{
    AnimRusDocument, Composition, DocumentSettings, Drawing, Layer, Track,
};

pub struct AnimrusApp {
    /// original project data
    pub document: AnimRusDocument,
    pub input_manager: InputManager,
    pub canvas_manager: CanvasManager,
    pub timeline: Timeline,
    pub current_page: Page,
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
            current_page: Page::ProjectWindow,
        }
    }

    // update the page
    pub fn change_page(&mut self, page: Page) {
        self.current_page = page;
    }
}

impl eframe::App for AnimrusApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.input_manager.update(ui.ctx());

        let ctx = ui.ctx().clone();
        match self.current_page {
            Page::DrawingApp => {
                let canvas_changed = self.canvas_manager.update_compositor(&mut self.document);

                if canvas_changed || self.canvas_manager.canvas_texture.is_none() {
                    self.canvas_manager
                        .update_canvas_texture(&ctx, &self.document);
                }

                show_drawing_page(ui, self);
                self.canvas_manager.show_canvas(ui, &self.input_manager);
            }
            Page::About => {}
            _ => {
                show_under_construction_page(ui, "hello", || {
                    self.change_page(Page::DrawingApp);
                });
            }
        }
    }
}
