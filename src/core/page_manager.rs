use crate::{
    core::app::AnimrusApp, dochandler::Layer, interface::{
        components::{appmenu::AppMenu, icon::Icon}, elements::layerpanel::LayerPanel, theme::ThemeColors,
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
            app.workspace.timeline.show(ui);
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
            .fill(ThemeColors::surface(ui))
            .stroke(Stroke::new(1.0, ThemeColors::selection(ui)))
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
                        .fill(ThemeColors::selection(ui))
                        .corner_radius(CornerRadius::ZERO)
                        .shadow(Shadow::NONE)
                        .inner_margin(Margin::symmetric(10, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                                let _ = Icon::new("construction", ThemeColors::text_secondary(ui), ThemeColors::text_primary(ui)).size(14.0).show(ui);
                                ui.label(
                                    RichText::new("UNDER CONSTRUCTION")
                                        .size(11.0)
                                        .strong()
                                        .color(ThemeColors::text_primary(ui)),
                                );
                            });
                        });

                    // Heading
                    ui.label(
                        RichText::new(format!("{section_name} is in active development"))
                            .size(22.0)
                            .strong()
                            .color(ThemeColors::text_primary(ui)),
                    );

                    // Supporting description
                    ui.label(
                        RichText::new(
                            "This workspace view is still being built. Core tools and layout \
                             controls for this section will arrive in an upcoming update.",
                        )
                        .size(13.5)
                        .color(ThemeColors::text_primary(ui).gamma_multiply(0.75)),
                    );

                    ui.add_space(6.0);

                    // Flat divider
                    let divider_rect = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
                    ui.painter().rect_filled(
                        divider_rect,
                        CornerRadius::ZERO,
                        ThemeColors::selection(ui),
                    );

                    ui.add_space(4.0);

                    // Action row
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(12.0, 0.0);

                        let btn = egui::Button::new(
                            RichText::new("Return to Workspace")
                                .size(13.0)
                                .color(ThemeColors::text_primary(ui)),
                        )
                        .fill(ThemeColors::selection(ui))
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

pub fn show_projects_page(
    ui: &mut Ui,
    on_new_project: impl FnOnce(),
    on_open_project: impl FnOnce(),
) {
    egui::Frame::new()
        .fill(ThemeColors::background(ui))
        .inner_margin(Margin::ZERO)
        .show(ui, |ui| {
            let available = ui.available_size();
            // Main content
            let content_width = (available.x - 48.0).clamp(0.0, 820.0);

            egui::ScrollArea::vertical()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.with_layout(
                        egui::Layout::top_down(egui::Align::Center),
                        |ui| {
                            ui.add_space(20.0);

                            ui.allocate_ui_with_layout(
                                Vec2::new(content_width, 0.0),
                                egui::Layout::top_down(egui::Align::Min),
                                |ui| {
                                    ui.heading(
                                        RichText::new("Manage Projects")
                                            .size(26.0)
                                            .strong()
                                            .color(ThemeColors::text_primary(ui)),
                                    );

                                    ui.add_space(22.0);

                                    // Create project card
                                    egui::Frame::new()
                                        .fill(ThemeColors::surface(ui))
                                        .stroke(Stroke::new(
                                            1.0,
                                            ThemeColors::selection(ui),
                                        ))
                                        .corner_radius(CornerRadius::ZERO)
                                        .inner_margin(Margin::same(22))
                                        .show(ui, |ui| {
                                            ui.set_min_width(
                                                ui.available_width(),
                                            );

                                            ui.label(
                                                RichText::new(
                                                    "Start a new project",
                                                )
                                                .size(21.0)
                                                .strong()
                                                .color(
                                                    ThemeColors::text_primary(ui),
                                                ),
                                            );

                                            ui.add_space(4.0);

                                            ui.label(
                                                RichText::new(
                                                    "Start with a blank canvas and bring your ideas to life.",
                                                )
                                                .size(11.0)
                                                .color(
                                                    ThemeColors::text_primary(ui)
                                                        .gamma_multiply(0.65),
                                                ),
                                            );

                                            ui.add_space(15.0);

                                            let create_btn = egui::Button::new(
                                                RichText::new("+   Create Project")
                                            .strong()
                                            )
                                            .fill(ThemeColors::selection(ui))
                                            .stroke(Stroke::NONE)
                                            .corner_radius(CornerRadius::ZERO)
                                            .min_size(Vec2::new(165.0, 36.0));
                                            ui.scope(|ui| {
                                                ui.style_mut().visuals.widgets.hovered = ui.style().visuals.widgets.inactive;
                                                ui.style_mut().visuals.widgets.active = ui.style().visuals.widgets.inactive;

                                            if ui.add(create_btn).clicked() {
                                                    on_new_project();
                                                }
                                            });
                                        });

                                    ui.add_space(22.0);

                                    // Recent projects header
                                    ui.horizontal(|ui| {
                                        ui.heading(
                                            RichText::new("Recent Projects")
                                                .size(17.0)
                                                .strong()
                                                .color(
                                                    ThemeColors::text_primary(ui),
                                                ),
                                        );

                                        ui.with_layout(
                                            egui::Layout::right_to_left(
                                                egui::Align::Center,
                                            ),
                                            |ui| {
                                               let create_btn = egui::Button::new(
                                                RichText::new("Open Project")
                                            .strong()
                                            )
                                            .fill(ThemeColors::selection(ui))
                                            .stroke(Stroke::NONE)
                                            .corner_radius(CornerRadius::ZERO)
                                            .min_size(Vec2::new(165.0, 36.0));
                                            ui.scope(|ui| {
                                                ui.style_mut().visuals.widgets.hovered = ui.style().visuals.widgets.inactive;
                                                ui.style_mut().visuals.widgets.active = ui.style().visuals.widgets.inactive;

                                            if ui.add(create_btn).clicked() {
                                                on_open_project();
                                                }
                                            });
                                               
                                               },
                                        );
                                    });

                                    ui.add_space(10.0);

                                    // Recent projects empty state card
                                    egui::Frame::new()
                                        .fill(ThemeColors::surface(ui))
                                        .stroke(Stroke::new(
                                            1.0,
                                            ThemeColors::selection(ui)
                                                .gamma_multiply(0.5),
                                        ))
                                        .corner_radius(CornerRadius::ZERO)
                                        .inner_margin(Margin::same(20))
                                        .show(ui, |ui| {
                                            ui.set_min_width(
                                                ui.available_width(),
                                            );
                                            ui.vertical_centered(|ui| {
                                                let _ =
                                                    Icon::new("folder-open", ThemeColors::text_secondary(ui), ThemeColors::text_primary(ui))
                                                        .size(24.0)
                                                        .show(ui);

                                                ui.add_space(6.0);

                                                ui.label(
                                                    RichText::new(
                                                        "No projects yet",
                                                    )
                                                    .strong()
                                                    .color(
                                                        ThemeColors::text_primary(ui),
                                                    ),
                                                );

                                                ui.label(
                                                    RichText::new(
                                                        "Your recent projects will appear here.",
                                                    )
                                                    .size(11.0)
                                                    .color(
                                                        ThemeColors::text_primary(ui)
                                                            .gamma_multiply(
                                                                0.6,
                                                            ),
                                                    ),
                                                );
                                            });
                                        });
                                },
                            );
                        },
                    );
                });
        });
}
