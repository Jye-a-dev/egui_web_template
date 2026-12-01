use egui::{RichText, TextEdit, Ui};

use crate::components::ui::badge::ui_badge;
use crate::components::ui::button::{ButtonVariant, ui_button};
use crate::components::ui::card::ui_card;
use crate::components::ui::icon::UiIcon;
use crate::features::example::stores::ExampleStore;
use crate::features::example::types::{ExampleCategory, ExampleFilter};
use crate::utils::style::ThemePalette;

pub fn show_example_list(ui: &mut Ui, store: &mut ExampleStore) {
    let palette = ThemePalette::from_visuals(ui.visuals());

    ui_card(ui, |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.heading("Danh sách công việc");
            ui.add_space(8.0);
            for filter in ExampleFilter::ALL {
                if ui
                    .selectable_label(store.filter == filter, filter.label())
                    .clicked()
                {
                    store.filter = filter;
                }
            }
        });

        ui.add_space(8.0);
        ui.horizontal(|ui| {
            ui.label(UiIcon::Filter.as_str());
            ui.add(
                TextEdit::singleline(&mut store.search_query)
                    .desired_width(f32::INFINITY)
                    .hint_text("Tìm theo tiêu đề, ghi chú hoặc danh mục..."),
            );
        });

        ui.add_space(12.0);
        let visible_items = store.filtered_items();

        if visible_items.is_empty() {
            ui.label(
                RichText::new("Không có mục nào khớp với bộ lọc hiện tại.")
                    .italics()
                    .color(palette.muted_text),
            );
            return;
        }

        let mut toggle_id: Option<u64> = None;
        let mut remove_id: Option<u64> = None;

        for item in visible_items {
            egui::Frame::new()
                .fill(palette.surface_muted)
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let status_icon = if item.completed {
                            UiIcon::Check.as_str()
                        } else {
                            UiIcon::Circle.as_str()
                        };

                        if ui.button(status_icon).clicked() {
                            toggle_id = Some(item.id);
                        }

                        ui.vertical(|ui| {
                            ui.horizontal_wrapped(|ui| {
                                let mut title = RichText::new(&item.title).strong();
                                if item.completed {
                                    title = title.strikethrough().color(palette.muted_text);
                                }
                                ui.label(title);

                                let badge_color = match item.category {
                                    ExampleCategory::Ui => palette.accent,
                                    ExampleCategory::Wasm => palette.warning,
                                    ExampleCategory::Architecture => palette.success,
                                };
                                ui_badge(ui, item.category.label(), badge_color);
                            });

                            if !item.note.is_empty() {
                                ui.label(
                                    RichText::new(&item.note).small().color(palette.muted_text),
                                );
                            }
                        });

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let del_label = format!("{} Xóa", UiIcon::Trash.as_str());
                            if ui_button(ui, &del_label, ButtonVariant::Danger).clicked() {
                                remove_id = Some(item.id);
                            }
                        });
                    });
                });
            ui.add_space(8.0);
        }

        if let Some(id) = toggle_id {
            store.toggle_item(id);
        }
        if let Some(id) = remove_id {
            store.remove_item(id);
        }
    });
}
