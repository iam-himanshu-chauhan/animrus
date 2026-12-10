use egui::Vec2;

pub struct ThemeSpacing;

impl ThemeSpacing {
    pub const PANEL_PADDING: f32 = 8.0;
    pub const ITEM_SPACING: f32 = 6.0;
    pub const ICON_SIZE: f32 = 18.0;
    pub const INTERACT_SIZE: Vec2 = Vec2::new(24.0, 24.0);
}
