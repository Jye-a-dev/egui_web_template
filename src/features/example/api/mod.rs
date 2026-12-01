use crate::features::example::types::{ExampleCategory, ExampleItem};

/// Endpoint mẫu sẵn sàng kết nối backend theo `API_BASE_URL`.
pub fn items_endpoint(api_base_url: &str) -> String {
    format!("{}/examples", api_base_url.trim_end_matches('/'))
}

/// Serialize danh sách item sang JSON (tiện kiểm tra/đồng bộ payload API).
pub fn serialize_items_json(items: &[ExampleItem]) -> Result<String, serde_json::Error> {
    serde_json::to_string_pretty(items)
}

/// Dữ liệu khởi tạo mẫu khi người dùng mở ứng dụng lần đầu.
pub fn seed_items() -> Vec<ExampleItem> {
    vec![
        ExampleItem {
            id: 1,
            title: "Tách nghiệp vụ vào features/example".to_owned(),
            note: "Giữ src/app.rs thật mỏng, ủy thác UI & state cho từng feature.".to_owned(),
            category: ExampleCategory::Architecture,
            completed: true,
        },
        ExampleItem {
            id: 2,
            title: "Validate form bằng crate validator".to_owned(),
            note: "Kiểm tra độ dài tiêu đề và ghi chú trước khi thêm mới.".to_owned(),
            category: ExampleCategory::Ui,
            completed: false,
        },
        ExampleItem {
            id: 3,
            title: "Tối ưu bundle Rust Wasm với Trunk".to_owned(),
            note: "Kết hợp eframe glow + Tailwind CSS v4 loading shell.".to_owned(),
            category: ExampleCategory::Wasm,
            completed: false,
        },
    ]
}
