use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub enum ExampleCategory {
    Ui,
    Wasm,
    Architecture,
}

impl ExampleCategory {
    pub const ALL: [Self; 3] = [Self::Ui, Self::Wasm, Self::Architecture];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Ui => "UI",
            Self::Wasm => "Wasm",
            Self::Architecture => "Architecture",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
pub enum ExampleFilter {
    #[default]
    All,
    Active,
    Completed,
}

impl ExampleFilter {
    pub const ALL: [Self; 3] = [Self::All, Self::Active, Self::Completed];

    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "Tất cả",
            Self::Active => "Đang làm",
            Self::Completed => "Hoàn thành",
        }
    }
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ExampleItem {
    pub id: u64,
    pub title: String,
    pub note: String,
    pub category: ExampleCategory,
    pub completed: bool,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct NewExampleDraft {
    pub title: String,
    pub note: String,
    pub category: Option<ExampleCategory>,
}

#[derive(Debug, Clone, Copy)]
pub struct ExampleStats {
    pub total: usize,
    pub active: usize,
    pub completed: usize,
}
