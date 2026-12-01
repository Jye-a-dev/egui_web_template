use egui::{RichText, TextEdit, Ui};

use crate::components::ui::button::{ButtonVariant, ui_button};
use crate::components::ui::card::ui_card;
use crate::components::ui::icon::UiIcon;
use crate::features::example::stores::ExampleStore;
use crate::features::example::types::ExampleCategory;
use crate::utils::style::ThemePalette;

pub fn show_example_form(ui: &mut Ui, store: &mut ExampleStore) {
    let palette = ThemePalette::from_visuals(ui.visuals());

    ui_card(ui, |ui| {
        ui.heading("Tạo mục mới (có validate)");
        ui.add_space(8.0);

        ui.label(
            RichText::new("Tiêu đề (3–80 ký tự)")
                .small()
                .color(palette.muted_text),
        );
        let title_response = ui.add(
            TextEdit::singleline(&mut store.draft.title)
                .desired_width(f32::INFINITY)
                .hint_text("Ví dụ: Xây dựng dashboard realtime bằng egui..."),
        );

        ui.add_space(8.0);
        ui.label(
            RichText::new("Ghi chú (tối đa 180 ký tự)")
                .small()
                .color(palette.muted_text),
        );
        ui.add(
            TextEdit::multiline(&mut store.draft.note)
                .desired_rows(2)
                .desired_width(f32::INFINITY)
                .hint_text("Mô tả ngắn gọn mục tiêu hoặc ghi chú kỹ thuật..."),
        );

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new("Danh mục:").small().color(palette.muted_text));
            let selected = store.draft.category.unwrap_or(ExampleCategory::Ui);
            for category in ExampleCategory::ALL {
                if ui
                    .selectable_label(selected == category, category.label())
                    .clicked()
                {
                    store.draft.category = Some(category);
                }
            }
        });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let add_label = format!("{} Thêm mục", UiIcon::Plus.as_str());
            let enter_pressed = title_response.lost_focus()
                && ui.input(|input| input.key_pressed(egui::Key::Enter));

            if ui_button(ui, &add_label, ButtonVariant::Primary).clicked() || enter_pressed {
                store.submit_draft();
            }

            if ui_button(ui, "Khôi phục mẫu", ButtonVariant::Secondary).clicked() {
                store.reset_defaults();
            }
        });

        if !store.validation_errors.is_empty() {
            ui.add_space(8.0);
            for err in &store.validation_errors {
                ui.label(
                    RichText::new(format!("• {err}"))
                        .color(palette.danger)
                        .small(),
                );
            }
        }

        if let Some(message) = &store.status_message {
            ui.add_space(6.0);
            ui.label(RichText::new(message).color(palette.success).small());
        }
    });
}
