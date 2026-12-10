use egui::{RichText, Ui};

use crate::interface::{components::panel::Panel, theme::ThemeColors};

pub struct LayerPanel;

impl LayerPanel {
    pub fn show(ui: &mut Ui) {
        Self::header(ui);
        Panel::separator(ui);
        ui.add_space(10.0);

        egui::ScrollArea::vertical()
            .auto_shrink(egui::Vec2b::new(false, false))
            .show(ui, |ui| {
                Panel::frame(ui).show(ui, |ui| {
                    ui.vertical(|ui| {
                        Self::layer_item(ui, "Sketch", true);
                        ui.add_space(8.0);
                    });
                });
            });
    }

    // above the layers panel
    fn header(ui: &mut Ui) {
        ui.horizontal(|ui| {
            Panel::heading(ui, "Layers");

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("⋯").clicked() {}
            });
        });
    }

    // individual layer element
    fn layer_item(ui: &mut Ui, name: &str, selected: bool) {
        let background = if selected {
            ThemeColors::selection(ui)
        } else {
            ThemeColors::surface(ui)
        };

        egui::Frame::new()
            .fill(background)
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("⠿").color(ThemeColors::text_secondary(ui)));

                    ui.label(RichText::new("◉").color(ThemeColors::text_secondary(ui)));

                    ui.label(RichText::new(name).color(ThemeColors::text_primary(ui)));
                });
            });

        ui.add_space(3.0);
    }
}
