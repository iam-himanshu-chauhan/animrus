use egui::{Color32, Ui};

pub struct ThemeColors;

impl ThemeColors {
    pub fn background(ui: &Ui) -> Color32 {
        ui.visuals().extreme_bg_color
    }

    pub fn panel(ui: &Ui) -> Color32 {
        ui.visuals().panel_fill
    }

    pub fn surface(ui: &Ui) -> Color32 {
        ui.visuals().widgets.inactive.bg_fill
    }

    pub fn border(ui: &Ui) -> Color32 {
        ui.visuals().window_stroke.color
    }

    pub fn text_primary(ui: &Ui) -> Color32 {
        ui.visuals().text_color()
    }

    pub fn text_secondary(ui: &Ui) -> Color32 {
        ui.visuals().weak_text_color()
    }

    pub fn text_disabled(ui: &Ui) -> Color32 {
        ui.visuals().widgets.noninteractive.fg_stroke.color
    }

    pub fn accent(ui: &Ui) -> Color32 {
        ui.visuals().selection.stroke.color
    }

    pub fn selection(ui: &Ui) -> Color32 {
        ui.visuals().selection.bg_fill
    }

    pub fn hovered(ui: &Ui) -> Color32 {
        ui.visuals().widgets.hovered.bg_fill
    }
}
