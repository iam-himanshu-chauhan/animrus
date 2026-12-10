use animrus::{
    core::app::AnimrusApp,
    interface::theme::{AnimrusTheme, ThemeMode},
};
use eframe::egui;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Animrus")
            .with_min_inner_size([800.0, 600.0])
            .with_maximized(true),
        ..Default::default()
    };

    eframe::run_native(
        "Animrus",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            egui_extras::install_image_loaders(&cc.egui_ctx);

            AnimrusTheme::apply(&cc.egui_ctx, ThemeMode::Light);
            Ok(Box::new(AnimrusApp::new()))
        }),
    )
}
