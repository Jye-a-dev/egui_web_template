use egui::{CentralPanel, Panel, RichText, ScrollArea, Ui};

use crate::components::ui::badge::ui_badge;
use crate::components::ui::button::{ButtonVariant, ui_button};
use crate::components::ui::card::ui_card;
use crate::components::ui::icon::UiIcon;
use crate::config::AppConfig;
use crate::features::example::api::{items_endpoint, serialize_items_json};
use crate::features::example::components::example_form::show_example_form;
use crate::features::example::components::example_list::show_example_list;
use crate::features::example::stores::ExampleStore;
use crate::utils::style::{ThemeMode, ThemePalette};

pub struct ExamplePage;

impl ExamplePage {
    pub fn show(
        ui: &mut Ui,
        store: &mut ExampleStore,
        theme_mode: &mut ThemeMode,
        config: &AppConfig,
    ) {
        let palette = ThemePalette::from_visuals(ui.visuals());

        Panel::top("top_header")
            .frame(
                egui::Frame::new()
                    .fill(palette.surface)
                    .inner_margin(egui::Margin::symmetric(20, 12))
                    .stroke(egui::Stroke::new(1.0, palette.border)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(format!("{} egui Web Template", UiIcon::Sparkles.as_str()))
                            .heading()
                            .strong(),
                    );
                    ui_badge(ui, "Rust Wasm", palette.accent);

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let icon = match *theme_mode {
                            ThemeMode::Dark => UiIcon::Sun.as_str(),
                            ThemeMode::Light => UiIcon::Moon.as_str(),
                        };
                        let label = format!("{icon} {}", theme_mode.label());
                        if ui_button(ui, &label, ButtonVariant::Secondary).clicked() {
                            theme_mode.toggle();
                        }
                    });
                });
            });

        CentralPanel::default().show(ui, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                ui.set_max_width(920.0);
                ui.add_space(12.0);

                let stats = store.stats();
                ui.columns(3, |columns| {
                    ui_card(&mut columns[0], |ui| {
                        ui.label(
                            RichText::new("Tổng số mục")
                                .small()
                                .color(palette.muted_text),
                        );
                        ui.heading(stats.total.to_string());
                    });
                    ui_card(&mut columns[1], |ui| {
                        ui.label(RichText::new("Đang làm").small().color(palette.muted_text));
                        ui.heading(RichText::new(stats.active.to_string()).color(palette.warning));
                    });
                    ui_card(&mut columns[2], |ui| {
                        ui.label(
                            RichText::new("Hoàn thành")
                                .small()
                                .color(palette.muted_text),
                        );
                        ui.heading(
                            RichText::new(stats.completed.to_string()).color(palette.success),
                        );
                    });
                });

                ui.add_space(12.0);
                show_example_form(ui, store);

                ui.add_space(12.0);
                show_example_list(ui, store);

                ui.add_space(12.0);
                ui_card(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(format!(
                                "API Endpoint: {}",
                                items_endpoint(config.api_base_url)
                            ))
                            .small()
                            .color(palette.muted_text),
                        );
                        ui.label(
                            RichText::new(format!(
                                "| App URL: {} (port {})",
                                config.app_url, config.port
                            ))
                            .small()
                            .color(palette.muted_text),
                        );
                    });
                    if let Ok(json_preview) = serialize_items_json(&store.items) {
                        ui.collapsing("Xem JSON payload (serde_json)", |ui| {
                            ui.code(json_preview);
                        });
                    }
                });

                ui.add_space(20.0);
            });
        });
    }
}
