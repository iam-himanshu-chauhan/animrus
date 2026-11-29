use egui::{
    Color32, CursorIcon, Image, ImageSource, Response, Sense, Ui, Vec2, include_image, vec2,
};

use crate::interface::theme::AnimrusTheme;

fn icon_source(name: &str) -> Option<ImageSource<'static>> {
    match name {
        "settings" => Some(include_image!("../../../assets/icons/settings.svg")),
        _ => None,
    }
}

pub struct Icon {
    name: String,
    size: Vec2,
    color: Color32,
    hover_color: Color32,
    pointer_on_hover: bool,
}

impl Icon {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            size: vec2(18.0, 18.0),
            color: AnimrusTheme::TEXT_SECONDARY,
            hover_color: AnimrusTheme::TEXT_PRIMARY,
            pointer_on_hover: true,
        }
    }

    pub fn size(mut self, px: f32) -> Self {
        self.size = vec2(px, px);
        self
    }

    pub fn color(mut self, color: Color32) -> Self {
        self.color = color;
        self
    }

    pub fn hover_color(mut self, color: Color32) -> Self {
        self.hover_color = color;
        self
    }

    pub fn pointer_on_hover(mut self, enabled: bool) -> Self {
        self.pointer_on_hover = enabled;
        self
    }

    pub fn show(self, ui: &mut Ui) -> Response {
        let (rect, resp) = ui.allocate_exact_size(self.size, Sense::click());

        let tint = if resp.hovered() {
            self.hover_color
        } else {
            self.color
        };

        if let Some(source) = icon_source(&self.name) {
            let image = Image::new(source).fit_to_exact_size(self.size).tint(tint);
            ui.put(rect, image);
        }

        if resp.hovered() && self.pointer_on_hover {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }

        resp
    }
}
