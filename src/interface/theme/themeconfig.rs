use egui::{Color32, Stroke};

use super::ThemeMode;

pub struct AnimrusTheme;

impl AnimrusTheme {
    pub fn apply(ctx: &egui::Context, mode: ThemeMode) {
        let mut visuals = match mode {
            ThemeMode::Dark => Self::dark(),
            ThemeMode::Light => Self::light(),
        };

        // Keep other egui visual defaults from the selected preset.
        visuals.override_text_color = None;

        ctx.set_visuals(visuals);
    }

    fn dark() -> egui::Visuals {
        let mut v = egui::Visuals::dark();

        v.panel_fill = Color32::from_rgb(32, 33, 39);
        v.window_fill = Color32::from_rgb(32, 33, 39);
        v.extreme_bg_color = Color32::from_rgb(24, 25, 29);
        v.faint_bg_color = Color32::from_rgb(40, 42, 50);
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(53, 55, 65));

        v.widgets.noninteractive.bg_fill = v.panel_fill;
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(232, 234, 240));

        v.widgets.inactive.bg_fill = v.faint_bg_color;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(232, 234, 240));

        v.widgets.hovered.bg_fill = Color32::from_rgb(55, 58, 69);
        v.widgets.active.bg_fill = Color32::from_rgb(53, 71, 121);

        v.selection.bg_fill = Color32::from_rgb(53, 71, 121);
        v.selection.stroke = Stroke::new(1.0, Color32::from_rgb(130, 152, 255));

        v
    }

    fn light() -> egui::Visuals {
        let mut v = egui::Visuals::light();

        v.panel_fill = Color32::from_rgb(255, 255, 255);
        v.window_fill = Color32::from_rgb(255, 255, 255);
        v.extreme_bg_color = Color32::from_rgb(245, 246, 249);
        v.faint_bg_color = Color32::from_rgb(237, 239, 244);
        v.window_stroke = Stroke::new(1.0, Color32::from_rgb(218, 221, 229));

        v.widgets.noninteractive.bg_fill = v.panel_fill;
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(35, 37, 45));

        v.widgets.inactive.bg_fill = v.faint_bg_color;
        v.widgets.inactive.fg_stroke = Stroke::new(1.0, Color32::from_rgb(35, 37, 45));

        v.widgets.hovered.bg_fill = Color32::from_rgb(225, 228, 236);
        v.widgets.active.bg_fill = Color32::from_rgb(220, 227, 255);

        v.selection.bg_fill = Color32::from_rgb(220, 227, 255);
        v.selection.stroke = Stroke::new(1.0, Color32::from_rgb(75, 99, 210));

        v
    }
}
