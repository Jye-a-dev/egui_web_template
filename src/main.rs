#![warn(clippy::all, rust_2018_idioms)]

#[cfg(target_arch = "wasm32")]
fn main() {
    use wasm_bindgen::JsCast as _;

    let web_options = eframe::WebOptions::default();

    wasm_bindgen_futures::spawn_local(async {
        let window = web_sys::window().expect("No global `window` exists");
        let document = window
            .document()
            .expect("Should have a `document` on `window`");
        let canvas = document
            .get_element_by_id("egui_canvas")
            .expect("Failed to find #egui_canvas")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("#egui_canvas is not an HtmlCanvasElement");

        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                web_options,
                Box::new(|cc| Ok(Box::new(egui_web_template::TemplateApp::new(cc)))),
            )
            .await;

        if let Some(overlay) = document.get_element_by_id("loading-overlay") {
            match start_result {
                Ok(_) => {
                    overlay.remove();
                }
                Err(err) => {
                    if let Some(status) = document.get_element_by_id("loading-status") {
                        status.set_text_content(Some(&format!(
                            "Khởi chạy WebAssembly thất bại: {err:?}"
                        )));
                    }
                }
            }
        }
    });
}

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    // Entrypoint này chỉ phục vụ mục tiêu wasm32-unknown-unknown thông qua Trunk.
}
