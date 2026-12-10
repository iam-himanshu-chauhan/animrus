use crate::{
    core::app::AnimrusApp,
    dochandler::Layer,
    interface::{
        components::appmenu::AppMenu, components::icon::Icon, elements::layerpanel::LayerPanel,
        theme::AnimrusTheme,
    },
};

use egui::{CornerRadius, Margin, RichText, Shadow, Stroke, Ui, Vec2};

pub enum Page {
    ProjectWindow,
    DrawingApp,
    SequencerApp,
    CompositionExplorer,
    About,
}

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

pub fn show_drawing_page(ui: &mut egui::Ui, app: &mut AnimrusApp) {
    // Top menu
    egui::Panel::top("top_menu")
        .resizable(false)
        .default_size(48.0)
        .show(ui, |ui| {
            AppMenu::show(ui, app);
        });

    // Bottom timeline
    egui::Panel::bottom("timeline_panel")
        .resizable(true)
        .default_size(230.0)
        .min_size(110.0)
        .max_size(420.0)
        .show(ui, |ui| {
            //timeline
            app.timeline.show(ui);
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

pub fn show_under_construction_page(ui: &mut Ui, section_name: &str, on_back: impl FnOnce()) {
    let mut go_back = false;

    ui.centered_and_justified(|ui| {
        // Keep the main content block comfortably centered with generous breathing room.
        let max_width = 520.0;
        let available_width = ui.available_width();
        let side_margin = ((available_width - max_width).max(32.0)) * 0.5;

        egui::Frame::new()
            .fill(AnimrusTheme::SURFACE)
            .stroke(Stroke::new(1.0, AnimrusTheme::SELECTION))
            .corner_radius(CornerRadius::ZERO)
            .shadow(Shadow::NONE)
            .inner_margin(Margin::symmetric(36, 32))
            .outer_margin(Margin::symmetric(side_margin as i8, 24))
            .show(ui, |ui| {
                ui.set_max_width(max_width);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 14.0);

                    // Top flat status badge
                    egui::Frame::new()
                        .fill(AnimrusTheme::SELECTION)
                        .corner_radius(CornerRadius::ZERO)
                        .shadow(Shadow::NONE)
                        .inner_margin(Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                                let _ = Icon::new("construction").size(14.0).show(ui);
                                ui.label(
                                    RichText::new("UNDER CONSTRUCTION")
                                        .size(11.0)
                                        .strong()
                                        .color(AnimrusTheme::TEXT_PRIMARY),
                                );
                            });
                        });

                    // Heading
                    ui.label(
                        RichText::new(format!("{section_name} is in active development"))
                            .size(22.0)
                            .strong()
                            .color(AnimrusTheme::TEXT_PRIMARY),
                    );

                    // Supporting description
                    ui.label(
                        RichText::new(
                            "This workspace view is still being built. Core tools and layout \
                             controls for this section will arrive in an upcoming update.",
                        )
                        .size(13.5)
                        .color(AnimrusTheme::TEXT_PRIMARY.gamma_multiply(0.75)),
                    );

                    ui.add_space(6.0);

                    // Flat divider
                    let divider_rect = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
                    ui.painter().rect_filled(
                        divider_rect,
                        CornerRadius::ZERO,
                        AnimrusTheme::SELECTION,
                    );

                    ui.add_space(4.0);

                    // Action row
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);

                        let btn = egui::Button::new(
                            RichText::new("Return to Workspace")
                                .size(13.0)
                                .color(AnimrusTheme::TEXT_PRIMARY),
                        )
                        .fill(AnimrusTheme::SELECTION)
                        .stroke(Stroke::NONE)
                        .corner_radius(CornerRadius::ZERO)
                        .min_size(Vec2::new(150.0, 36.0));

                        if ui.add(btn).clicked() {
                            go_back = true;
                        }
                    });
                });
            });
    });

    if go_back {
        on_back();
    }
}
