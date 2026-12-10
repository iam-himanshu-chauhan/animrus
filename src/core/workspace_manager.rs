use crate::{
    core::{canvas_manager::CanvasManager, input_manager::InputManager},
    dochandler::DocumentSettings,
    interface::elements::timeline::Timeline,
};

pub struct WorkSpace {
    pub input_manager: InputManager,
    pub canvas_manager: CanvasManager,
    pub timeline: Timeline,
}

impl WorkSpace {
    pub fn new(settings: Option<&DocumentSettings>) -> Self {
        let mut input_manager = InputManager::new();
        let canvas_manager = CanvasManager::new(&mut input_manager);

        let timeline = match settings {
            Some(settings) => Timeline::new(settings.total_frames, settings.frame_rate),
            None => Timeline::new(0, 24.0),
        };

        Self {
            input_manager,
            canvas_manager,
            timeline,
        }
    }
}
