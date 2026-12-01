use egui::{Color32, CornerRadius, Frame, Margin, RichText, Ui};

/// Badge hiển thị trạng thái hoặc nhãn phân loại.
pub fn ui_badge(ui: &mut Ui, text: &str, color: Color32) {
    let bg = Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 36);
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(99))
        .inner_margin(Margin::symmetric(10, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).color(color).small().strong());
        });
}
