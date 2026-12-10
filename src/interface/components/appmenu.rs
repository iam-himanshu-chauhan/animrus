use egui::{Color32, CornerRadius, Margin, RichText, Shadow, Stroke, Ui, Vec2};

use crate::{
    core::{app::AnimrusApp, page_manager::Page},
    interface::{components::icon::Icon, theme::AnimrusTheme},
};

pub struct AppMenu;

impl AppMenu {
    pub fn show(ui: &mut Ui, app: &mut AnimrusApp) {
        ui.ctx().style_mut_of(egui::Theme::Dark, |style| {
            Self::apply_flat_spacious_style(style);
        });
        ui.ctx().style_mut_of(egui::Theme::Light, |style| {
            Self::apply_flat_spacious_style(style);
        });

        egui::MenuBar::new().ui(ui, |ui| {
            Self::apply_flat_spacious_style(ui.style_mut());

            Self::menu_button(ui, "File", |ui| {
                ui.set_min_width(170.0);
                if Self::menu_item(ui, "New Project") {
                    app.change_page(Page::ProjectWindow);
                }
                if Self::menu_item(ui, "Open Project") {
                    ui.close();
                }
                Self::spaced_separator(ui);
                if Self::menu_item(ui, "Save") {
                    ui.close();
                }
                if Self::menu_item(ui, "Save As") {
                    ui.close();
                }
            });

            Self::menu_button(ui, "Edit", |ui| {
                ui.set_min_width(170.0);
                if Self::menu_item(ui, "Undo") {
                    ui.close();
                }
                if Self::menu_item(ui, "Redo") {
                    ui.close();
                }
                Self::spaced_separator(ui);
                if Self::menu_item(ui, "Preferences") {
                    ui.close();
                }
            });

            Self::menu_button(ui, "View", |ui| {
                ui.set_min_width(170.0);
                if Self::menu_item(ui, "Zoom In") {
                    ui.close();
                }
                if Self::menu_item(ui, "Zoom Out") {
                    ui.close();
                }
                if Self::menu_item(ui, "Reset View") {
                    ui.close();
                }
            });

            Self::menu_button(ui, "Animation", |ui| {
                ui.set_min_width(175.0);
                if Self::menu_item(ui, "Play") {
                    ui.close();
                }
                if Self::menu_item(ui, "Pause") {
                    ui.close();
                }
                Self::spaced_separator(ui);
                if Self::menu_item(ui, "Previous Frame") {
                    ui.close();
                }
                if Self::menu_item(ui, "Next Frame") {
                    ui.close();
                }
            });

            Self::menu_button(ui, "Help", |ui| {
                ui.set_min_width(170.0);
                if Self::menu_item(ui, "Documentation") {
                    ui.close();
                }
                if Self::menu_item(ui, "About Animrus") {
                    ui.close();
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(6.0);
                let resp = Icon::new("settings")
                    .size(AnimrusTheme::ICON_SIZE)
                    .hover_color(AnimrusTheme::TEXT_PRIMARY)
                    .show(ui);

                if resp.clicked() {
                    println!("settings triggered");
                }
            });
        });
    }

    fn apply_flat_spacious_style(style: &mut egui::Style) {
        // More spacious layout & padding
        style.spacing.item_spacing = Vec2::new(14.0, 6.0);
        style.spacing.button_padding = Vec2::new(14.0, 8.0);
        style.spacing.interact_size = Vec2::new(40.0, 28.0);
        style.spacing.menu_margin = Margin::same(8);

        // Flat visuals: no shadows, no corner radius
        style.visuals.popup_shadow = Shadow::NONE;
        style.visuals.window_shadow = Shadow::NONE;
        style.visuals.menu_corner_radius = CornerRadius::ZERO;
        style.visuals.window_corner_radius = CornerRadius::ZERO;

        let zero = CornerRadius::ZERO;
        style.visuals.widgets.noninteractive.corner_radius = zero;
        style.visuals.widgets.inactive.corner_radius = zero;
        style.visuals.widgets.hovered.corner_radius = zero;
        style.visuals.widgets.active.corner_radius = zero;
        style.visuals.widgets.open.corner_radius = zero;

        style.visuals.widgets.inactive.bg_fill = Color32::TRANSPARENT;
        style.visuals.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        style.visuals.widgets.inactive.bg_stroke = Stroke::NONE;

        style.visuals.widgets.hovered.bg_fill = AnimrusTheme::SURFACE;
        style.visuals.widgets.hovered.weak_bg_fill = AnimrusTheme::SURFACE;
        style.visuals.widgets.hovered.bg_stroke = Stroke::NONE;

        style.visuals.widgets.active.bg_fill = AnimrusTheme::SELECTION;
        style.visuals.widgets.active.weak_bg_fill = AnimrusTheme::SELECTION;
        style.visuals.widgets.active.bg_stroke = Stroke::NONE;

        style.visuals.widgets.open.bg_fill = AnimrusTheme::SELECTION;
        style.visuals.widgets.open.weak_bg_fill = AnimrusTheme::SELECTION;
        style.visuals.widgets.open.bg_stroke = Stroke::NONE;
    }

    fn menu_button(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
        ui.menu_button(
            RichText::new(title)
                .size(13.5)
                .color(AnimrusTheme::TEXT_PRIMARY),
            content,
        );
    }

    fn menu_item(ui: &mut Ui, label: &str) -> bool {
        ui.add(
            egui::Button::new(
                RichText::new(label)
                    .size(13.0)
                    .color(AnimrusTheme::TEXT_PRIMARY),
            )
            .frame(true),
        )
        .clicked()
    }

    fn spaced_separator(ui: &mut Ui) {
        ui.add_space(2.0);
        ui.separator();
        ui.add_space(2.0);
    }
}
