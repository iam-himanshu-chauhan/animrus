use egui::{RichText, Ui};

use crate::interface::{
    components::{icon::Icon, panel::Panel},
    theme::AnimrusTheme,
};

pub struct LayerPanel;

impl LayerPanel {
    pub fn show(ui: &mut Ui) {
        Self::header(ui);
        Panel::separator(ui);
        ui.add_space(10.0);

        egui::ScrollArea::vertical()
            .auto_shrink(egui::Vec2b::new(false, false))
            .show(ui, |ui| {
                Panel::frame().show(ui, |ui| {
                    ui.vertical(|ui| {
                        Self::layer_item(ui, "Sketch", true);
                        Self::layer_item(ui, "Color", false);
                        Self::layer_item(ui, "Background", false);

                        Self::layer_item(ui, "Sketch", true);
                        Self::layer_item(ui, "Color", false);
                        Self::layer_item(ui, "Background", false);

                        Self::layer_item(ui, "Sketch", true);
                        Self::layer_item(ui, "Color", false);
                        Self::layer_item(ui, "Background", false);

                        Self::layer_item(ui, "Sketch", true);
                        Self::layer_item(ui, "Color", false);
                        Self::layer_item(ui, "Background", false);

                        Self::layer_item(ui, "Sketch", true);
                        Self::layer_item(ui, "Color", false);
                        Self::layer_item(ui, "Background", false);

                        ui.add_space(8.0);
                    });
                });
            });
    }

    fn header(ui: &mut Ui) {
        ui.horizontal(|ui| {
            Panel::heading(ui, "Layers");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("⋯").clicked() {}

                let resp = Icon::new("settings")
                    .size(18.0)
                    .hover_color(AnimrusTheme::TEXT_PRIMARY)
                    .show(ui);

                if resp.clicked() {
                    println!("settings triggered");
                }
            });
        });
    }
    fn layer_item(ui: &mut Ui, name: &str, selected: bool) {
        let background = if selected {
            AnimrusTheme::SELECTION
        } else {
            AnimrusTheme::SURFACE
        };

        egui::Frame::new()
            .fill(background)
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("⠿").color(AnimrusTheme::TEXT_SECONDARY));

                    ui.label(RichText::new("◉").color(AnimrusTheme::TEXT_SECONDARY));

                    ui.label(RichText::new(name).color(AnimrusTheme::TEXT_PRIMARY));
                });
            });

        ui.add_space(3.0);
    }
}
