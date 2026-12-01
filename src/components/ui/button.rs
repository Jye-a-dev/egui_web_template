use egui::{Button, Color32, CornerRadius, Response, RichText, Ui, Vec2};

use crate::utils::style::ThemePalette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Danger,
}

/// Button tái sử dụng với các biến thể màu sắc đồng nhất.
pub fn ui_button(ui: &mut Ui, label: &str, variant: ButtonVariant) -> Response {
    let palette = ThemePalette::from_visuals(ui.visuals());
    let (fill, text_color) = match variant {
        ButtonVariant::Primary => (palette.accent, Color32::WHITE),
        ButtonVariant::Secondary => (palette.surface_muted, ui.visuals().text_color()),
        ButtonVariant::Danger => (palette.danger, Color32::WHITE),
    };

    let button = Button::new(RichText::new(label).color(text_color).strong())
        .fill(fill)
        .corner_radius(CornerRadius::same(8))
        .min_size(Vec2::new(0.0, 32.0));

    ui.add(button)
}
