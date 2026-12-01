# AGENTS.md — Quy chuẩn kỹ thuật `egui_web_template`

## 1. Kiến trúc & Immediate-Mode GUI (`egui` / `eframe`)

- Ứng dụng chạy trên **Rust WebAssembly (`wasm32-unknown-unknown`)** bằng `eframe` (`glow`, `default_fonts`, `persistence`, `web_screen_reader`) kết hợp lớp vỏ `index.html` dùng **Tailwind CSS v4** (`@import "tailwindcss";`, tuyệt đối không tạo `tailwind.config.js`).
- **Thin Entry**: Giữ `src/main.rs`, `src/lib.rs` và `eframe::App::ui` trong `src/app.rs` thật mỏng; chỉ khởi tạo ngữ cảnh, đồng bộ theme và ủy thác toàn bộ hiển thị cho `crate::features::*`.
- **Feature-Based Hybrid (`crate::*`)**:
  - `src/features/<feature>/`: gom đủ `api/`, `components/`, `schemas/`, `stores/`, `types/` theo từng miền nghiệp vụ độc lập.
  - `src/components/ui/`: widget và helper tái sử dụng (`card`, `button`, `badge`, `icon`), tuyệt đối không chứa logic nghiệp vụ hay phụ thuộc ngược vào `features/`.
  - `src/utils/`: helper gộp style (`merge_frame`, `ThemePalette`, `apply_theme`) giúp giao diện đồng nhất giữa Dark/Light mode.
  - `src/config/`: đọc cấu hình môi trường biên dịch (`AppConfig::from_env()`).
- Trong Immediate-Mode GUI, tránh cấp phát bộ nhớ nặng lặp lại mỗi frame; không mutate danh sách ngay khi đang duyệt mà thu thập action/ID rồi cập nhật store sau vòng lặp.
- Luôn ẩn/xóa `#loading-overlay` sau khi `eframe::WebRunner` khởi tạo xong để tránh che mất `#egui_canvas`.

## 2. Validate, State & Cấu hình môi trường

- Mọi dữ liệu nhập từ form phải được kiểm tra bằng crate `validator` (`#[derive(Validate)]`) trong `features/<feature>/schemas/` trước khi ghi vào store.
- State cần lưu trữ giữa các phiên phải gắn `#[derive(serde::Serialize, serde::Deserialize)]` cùng `#[serde(default)]` để tương thích an toàn với `eframe::Storage`.
- Tuyệt đối không hardcode port trong `Trunk.toml` hay `package.json`; luôn đọc `PORT` từ `.env` (mặc định `5000`) và ưu tiên ghi đè bởi `process.env.PORT` trong `scripts/dev.mjs` và `scripts/preview.mjs`.
- Không commit file `.env`, thư mục `target/`, `dist/`, `node_modules/` hay file CSS biên dịch `assets/app.css`.

## 3. Quy tắc chất lượng & Quy trình Git

- Trước khi hoàn tất thay đổi, bắt buộc chạy và pass 100% không lỗi/cảnh báo:
  - `npm run type-check` (`cargo check --target wasm32-unknown-unknown`)
  - `npm run lint` (`cargo clippy --target wasm32-unknown-unknown -- -D warnings` và `eslint scripts/`)
  - `npm run build` (biên dịch Tailwind CSS v4 `--minify` + `trunk build --release`)
- Định dạng mã nguồn thống nhất qua `npm run format` (`cargo fmt` + `prettier --write .`).
- Commit message bắt buộc tuân thủ **Conventional Commits** (`feat:`, `fix:`, `refactor:`, `chore:`, `docs:`, `style:`, `test:`, `perf:`, `ci:`), được kiểm tra tự động qua Husky + Commitlint.
- Trên Windows PowerShell có chính sách chặn script `.ps1`, sử dụng `npm.cmd` và `npx.cmd`.
- Không tạo thêm file `.md`, `.log`, `.txt` thừa ngoài các tài liệu chuẩn của repository (`README.md`, `AGENTS.md`, `CLAUDE.md`, `.github/pull_request_template.md`).
