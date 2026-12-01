use serde::{Deserialize, Serialize};

use crate::features::example::api::seed_items;
use crate::features::example::schemas::validate_draft;
use crate::features::example::types::{
    ExampleCategory, ExampleFilter, ExampleItem, ExampleStats, NewExampleDraft,
};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(default)]
pub struct ExampleStore {
    pub items: Vec<ExampleItem>,
    pub next_id: u64,
    pub filter: ExampleFilter,
    pub search_query: String,
    pub draft: NewExampleDraft,
    #[serde(skip)]
    pub validation_errors: Vec<String>,
    #[serde(skip)]
    pub status_message: Option<String>,
}

impl Default for ExampleStore {
    fn default() -> Self {
        let items = seed_items();
        let next_id = items.iter().map(|item| item.id).max().unwrap_or(0) + 1;
        Self {
            items,
            next_id,
            filter: ExampleFilter::All,
            search_query: String::new(),
            draft: NewExampleDraft {
                category: Some(ExampleCategory::Ui),
                ..NewExampleDraft::default()
            },
            validation_errors: Vec::new(),
            status_message: None,
        }
    }
}

impl ExampleStore {
    pub fn submit_draft(&mut self) {
        match validate_draft(&self.draft) {
            Ok(valid) => {
                let item = ExampleItem {
                    id: self.next_id,
                    title: valid.title,
                    note: valid.note,
                    category: valid.category,
                    completed: false,
                };
                self.next_id += 1;
                self.items.insert(0, item);
                self.draft.title.clear();
                self.draft.note.clear();
                self.validation_errors.clear();
                self.status_message = Some("Đã thêm mục mới thành công.".to_owned());
            }
            Err(errors) => {
                self.validation_errors = errors;
                self.status_message = None;
            }
        }
    }

    pub fn toggle_item(&mut self, id: u64) {
        if let Some(item) = self.items.iter_mut().find(|item| item.id == id) {
            item.completed = !item.completed;
        }
    }

    pub fn remove_item(&mut self, id: u64) {
        self.items.retain(|item| item.id != id);
    }

    pub fn reset_defaults(&mut self) {
        *self = Self::default();
        self.status_message = Some("Đã khôi phục dữ liệu mẫu.".to_owned());
    }

    pub fn filtered_items(&self) -> Vec<ExampleItem> {
        let query = self.search_query.trim().to_lowercase();
        self.items
            .iter()
            .filter(|item| match self.filter {
                ExampleFilter::All => true,
                ExampleFilter::Active => !item.completed,
                ExampleFilter::Completed => item.completed,
            })
            .filter(|item| {
                query.is_empty()
                    || item.title.to_lowercase().contains(&query)
                    || item.note.to_lowercase().contains(&query)
                    || item.category.label().to_lowercase().contains(&query)
            })
            .cloned()
            .collect()
    }

    pub fn stats(&self) -> ExampleStats {
        let total = self.items.len();
        let completed = self.items.iter().filter(|item| item.completed).count();
        ExampleStats {
            total,
            active: total.saturating_sub(completed),
            completed,
        }
    }
}
