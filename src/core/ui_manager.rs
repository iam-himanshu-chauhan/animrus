use crate::{
    dochandler::Layer,
    interface::{
        components::appmenu::AppMenu,
        elements::{layerpanel::LayerPanel, timeline::Timeline},
    },
};

pub fn draw_sample_artwork(layer: &mut Layer) {
    let center_x = 256;
    let center_y = 256;
    let radius = 100;

    for y in 0..512 {
        for x in 0..512 {
            let dx = x as i32 - center_x;
            let dy = y as i32 - center_y;

            if dx * dx + dy * dy <= radius * radius {
                layer.raster.set_pixel(x, y, [50, 160, 255, 255]);
            }
        }
    }
}

pub fn show_interface(ui: &mut egui::Ui, timeline: &mut Timeline) {
    // Top menu
    egui::Panel::top("top_menu")
        .resizable(false)
        .default_size(48.0)
        .show(ui, |ui| {
            AppMenu::show(ui);
        });

    // Bottom timeline
    egui::Panel::bottom("timeline_panel")
        .resizable(true)
        .default_size(230.0)
        .min_size(110.0)
        .max_size(420.0)
        .show(ui, |ui| {
            //timeline
            timeline.show(ui);
        });

    // Right layers panel
    egui::Panel::right("layers_panel")
        .resizable(true)
        .default_size(250.0)
        .min_size(175.0)
        .max_size(420.0)
        .show(ui, |ui| {
            LayerPanel::show(ui);
        });
}
