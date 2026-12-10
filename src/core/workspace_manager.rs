use crate::{
    core::{canvas_manager::CanvasManager, input_manager::InputManager},
    interface::elements::timeline::Timeline,
};

pub struct DrawingWorkSpace {
    pub input_manager: InputManager,
    pub canvas_manager: CanvasManager,
    pub timeline: Timeline,
}
