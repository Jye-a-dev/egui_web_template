use crate::config::AppConfig;
use crate::features::example::{ExamplePage, ExampleStore};
use crate::utils::style::{ThemeMode, apply_theme};

/// Root application state — giữ thật mỏng, ủy thác toàn bộ UI & nghiệp vụ cho `crate::features::*`.
#[derive(serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct TemplateApp {
    theme_mode: ThemeMode,
    example_store: ExampleStore,
    #[serde(skip)]
    config: AppConfig,
}

impl Default for TemplateApp {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            example_store: ExampleStore::default(),
            config: AppConfig::from_env(),
        }
    }
}

impl TemplateApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let app: Self = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, eframe::APP_KEY))
            .unwrap_or_default();

        apply_theme(&cc.egui_ctx, app.theme_mode);
        app
    }
}

impl eframe::App for TemplateApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, eframe::APP_KEY, self);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let prev_theme = self.theme_mode;

        ExamplePage::show(
            ui,
            &mut self.example_store,
            &mut self.theme_mode,
            &self.config,
        );

        if prev_theme != self.theme_mode {
            apply_theme(ui.ctx(), self.theme_mode);
        }
    }
}
