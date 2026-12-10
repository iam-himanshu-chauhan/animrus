use egui::{Frame, Margin, Stroke, Ui};

use crate::interface::theme::{ThemeColors, ThemeSpacing};

pub struct Panel;

impl Panel {
    /// Creates a standard Animrus panel frame.
    pub fn frame(ui: &mut Ui) -> Frame {
        Frame::new()
            .fill(ThemeColors::panel(ui))
            .inner_margin(Margin::same(ThemeSpacing::ITEM_SPACING as i8))
    }

    /// Draws a panel heading.
    pub fn heading(ui: &mut Ui, title: &str) {
        ui.label(
            egui::RichText::new(title)
                .size(13.0)
                .strong()
                .color(ThemeColors::text_primary(ui)),
        );
    }

    /// Draws a subtle separator bounded to the current available width.
    pub fn separator(ui: &mut Ui) {
        ui.add_space(4.0);

        let x_range = ui.available_rect_before_wrap().x_range();
        let y = ui.cursor().top();

        ui.painter().with_clip_rect(ui.clip_rect()).hline(
            x_range,
            y,
            Stroke::new(1.0, ThemeColors::border(ui)),
        );

        ui.add_space(4.0);
    }
    /// Draws secondary panel text.
    pub fn secondary_text(ui: &mut Ui, text: &str) {
        ui.label(
            egui::RichText::new(text)
                .size(11.0)
                .color(ThemeColors::text_secondary(ui)),
        );
    }
}
