use egui::{CornerRadius, Frame, Stroke, Ui};

use crate::utils::style::{ThemePalette, merge_frame};

/// Card tái sử dụng cho nội dung theo nhóm.
pub fn ui_card<R>(ui: &mut Ui, add_contents: impl FnOnce(&mut Ui) -> R) -> R {
    let palette = ThemePalette::from_visuals(ui.visuals());
    let base = Frame::new().corner_radius(CornerRadius::same(12));
    let frame = merge_frame(
        base,
        Some(palette.surface),
        Some(Stroke::new(1.0, palette.border)),
        16,
    );

    frame.show(ui, add_contents).inner
}
