/// contains the document settings
pub struct DocumentSettings {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub frame_rate: f32,
    pub total_frames: i32,
}

impl DocumentSettings {
    pub fn new(name: String, width: u32, height: u32, frame_rate: f32, total_frames: i32) -> Self {
        Self {
            name,
            width,
            height,
            frame_rate,
            total_frames,
        }
    }
}
