use egui::{RichText, Ui};

use crate::{
    core::{app::AnimrusApp, page_manager::Page},
    interface::{
        components::icon::Icon,
        theme::{ThemeColors, ThemeSpacing},
    },
};

pub struct AppMenu;

impl AppMenu {
    pub fn show(ui: &mut Ui, app: &mut AnimrusApp) {
        egui::MenuBar::new().ui(ui, |ui| {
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
                let resp = Icon::new(
                    "settings",
                    ThemeColors::text_secondary(ui),
                    ThemeColors::text_primary(ui),
                )
                .size(ThemeSpacing::ICON_SIZE)
                .hover_color(ThemeColors::text_primary(ui))
                .show(ui);

                if resp.clicked() {
                    println!("settings triggered");
                }
            });
        });
    }

    fn menu_button(ui: &mut Ui, title: &str, content: impl FnOnce(&mut Ui)) {
        ui.menu_button(
            RichText::new(title)
                .size(13.5)
                .color(ThemeColors::text_primary(ui)),
            content,
        );
    }

    fn menu_item(ui: &mut Ui, label: &str) -> bool {
        ui.add(
            egui::Button::new(
                RichText::new(label)
                    .size(13.0)
                    .color(ThemeColors::text_primary(ui)),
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
