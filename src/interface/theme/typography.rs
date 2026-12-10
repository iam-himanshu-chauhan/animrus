use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId, TextStyle};

pub struct ThemeTypography;

impl ThemeTypography {
    pub const BODY_SIZE: f32 = 13.0;
    pub const BUTTON_SIZE: f32 = 13.0;
    pub const SMALL_SIZE: f32 = 11.0;
    pub const HEADING_SIZE: f32 = 18.0;

    pub fn apply(ctx: &egui::Context) {
        let mut fonts = FontDefinitions::default();

        fonts.font_data.insert(
            "geist_regular".to_owned(),
            Arc::new(FontData::from_static(include_bytes!(
                "../../../assets/fonts/Geist-Regular.ttf"
            ))),
        );

        fonts.font_data.insert(
            "geist_medium".to_owned(),
            Arc::new(FontData::from_static(include_bytes!(
                "../../../assets/fonts/Geist-Medium.ttf"
            ))),
        );

        let regular = FontFamily::Name(Arc::from("Geist"));
        let medium = FontFamily::Name(Arc::from("Geist Medium"));

        fonts
            .families
            .insert(regular.clone(), vec!["geist_regular".to_owned()]);

        fonts
            .families
            .insert(medium.clone(), vec!["geist_medium".to_owned()]);

        fonts
            .families
            .insert(FontFamily::Proportional, vec!["geist_regular".to_owned()]);

        ctx.set_fonts(fonts);

        let mut style = (*ctx.global_style()).clone();

        style.text_styles.insert(
            TextStyle::Body,
            FontId::new(Self::BODY_SIZE, regular.clone()),
        );

        style.text_styles.insert(
            TextStyle::Button,
            FontId::new(Self::BUTTON_SIZE, medium.clone()),
        );

        style.text_styles.insert(
            TextStyle::Small,
            FontId::new(Self::SMALL_SIZE, regular.clone()),
        );

        style
            .text_styles
            .insert(TextStyle::Heading, FontId::new(Self::HEADING_SIZE, medium));

        ctx.set_global_style(style);
    }
}
