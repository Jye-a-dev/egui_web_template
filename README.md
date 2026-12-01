# egui_web_template

## 1. Giới thiệu & Tech Stack

`egui_web_template` là repository template chuẩn hóa để xây dựng ứng dụng web Immediate-Mode GUI bằng **Rust + WebAssembly (`egui` / `eframe`)**, kết hợp lớp vỏ `index.html` và màn hình loading xây dựng bằng **Tailwind CSS v4**. Kiến trúc áp dụng **Thin Entry + Feature-Based Hybrid (`crate::*`)**, tích hợp sẵn validate dữ liệu, persistence state, ESLint Flat Config, Prettier, Husky và Commitlint.

| Thành phần            | Công nghệ / Package                                                    | Phiên bản                        |
| --------------------- | ---------------------------------------------------------------------- | -------------------------------- |
| Core GUI & Web Runner | `eframe` (`glow`, `default_fonts`, `persistence`, `web_screen_reader`) | `0.37.0`                         |
| Immediate-Mode GUI    | `egui`                                                                 | `0.37.0`                         |
| WebAssembly Bindings  | `wasm-bindgen` / `wasm-bindgen-futures` / `web-sys`                    | `0.2.130` / `0.4.80` / `0.3.107` |
| Serialization         | `serde` / `serde_json`                                                 | `1.0.229` / `1.0.154`            |
| Schema Validation     | `validator` (`derive`)                                                 | `0.21.0`                         |
| Wasm Bundler          | `trunk`                                                                | `0.22.2`                         |
| Shell Styling         | `tailwindcss` & `@tailwindcss/cli` (CSS-first v4)                      | `^4.3.5`                         |
| JS Linting            | `eslint` + `@eslint/js` + `eslint-config-prettier`                     | `^10.16.0`                       |
| Code Formatting       | `prettier` + `prettier-plugin-tailwindcss`                             | `^3.10.1` / `^0.8.1`             |
| Git Hooks & Commits   | `husky` + `lint-staged` + `@commitlint/cli`                            | `^9.1.7` / `^17.6.3` / `^21.3.0` |

## 2. Yêu cầu hệ thống

- **Rust toolchain**: `stable` với target `wasm32-unknown-unknown` (khai báo sẵn trong `rust-toolchain.toml`).
- **Trunk CLI**: `cargo install trunk` (khuyến nghị `>= 0.22.2`).
- **Node.js**: `>= 22` (xem `.nvmrc`) và `npm`.

## 3. Quick Start

```bash
# 1. Cài đặt devDependencies (Tailwind CLI, ESLint, Prettier, Husky...)
npm install

# 2. Tạo file biến môi trường từ mẫu (nếu chưa có)
cp .env.example .env

# 3. Khởi chạy dev server (mặc định đọc PORT=5000 từ .env)
npm run dev

# 4. Đóng gói bản production (dist/) và chạy thử preview
npm run build
npm run preview
```

> Trên Windows PowerShell nếu ExecutionPolicy chặn `npm.ps1`, hãy chạy bằng `npm.cmd` (ví dụ: `npm.cmd run dev`).

## 4. Biến môi trường (`.env`)

| Biến           | Giá trị mặc định            | Mô tả                                                                                                                                    |
| -------------- | --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------- |
| `PORT`         | `5000`                      | Cổng chạy `trunk serve` (`dev`) và HTTP server (`preview`). Biến môi trường `process.env.PORT` luôn ưu tiên ghi đè giá trị trong `.env`. |
| `APP_URL`      | `http://localhost:5000`     | URL công khai của ứng dụng web, được truyền vào Rust qua `option_env!("APP_URL")`.                                                       |
| `API_BASE_URL` | `http://localhost:8000/api` | Base URL của backend API, dùng trong `src/config/env.rs` và `features/*/api/`.                                                           |

## 5. Sơ đồ cây thư mục & Quy tắc đặt file

```text
egui_web_template/
├── .github/
│   └── pull_request_template.md   # Mẫu Pull Request chuẩn team
├── .husky/                        # Git hooks: pre-commit (lint-staged), commit-msg (commitlint)
├── .vscode/                       # Cài đặt formatOnSave & extensions khuyến nghị
├── scripts/
│   ├── env.mjs                    # Loader đọc .env (ưu tiên process.env.PORT)
│   ├── dev.mjs                    # Tailwind v4 watch + trunk serve
│   ├── build.mjs                  # Tailwind v4 minify + trunk build --release
│   └── preview.mjs                # Static HTTP server phục vụ dist/
├── src/
│   ├── main.rs                    # Entrypoint wasm32 siêu mỏng, gắn #egui_canvas & ẩn loading overlay
│   ├── lib.rs                     # Khai báo module & export TemplateApp
│   ├── app.rs                     # Thin eframe::App::ui, ủy thác toàn bộ sang features
│   ├── config/
│   │   └── env.rs                 # AppConfig đọc biến môi trường lúc build
│   ├── utils/
│   │   └── style.rs               # ThemeMode, ThemePalette, apply_theme, merge_frame
│   ├── components/
│   │   └── ui/                    # Widget tái sử dụng: card, button, badge, icon
│   ├── features/
│   │   └── example/               # Feature mẫu chuẩn Hybrid
│   │       ├── api/               # Endpoint helper, JSON serializer, dữ liệu mẫu
│   │       ├── components/        # ExamplePage, form validate, danh sách tương tác
│   │       ├── schemas/           # Validate input với crate validator
│   │       ├── stores/            # State & hành động nghiệp vụ (persisted)
│   │       └── types/             # Struct & Enum domain
│   └── styles/
│       └── global.css             # Tailwind CSS v4 entry (@import "tailwindcss";)
├── index.html                     # Shell HTML + canvas fullscreen + loading spinner
├── Cargo.toml                     # Khai báo Rust crates & profile release
├── Trunk.toml                     # Cấu hình Trunk (không hardcode port)
├── AGENTS.md                      # Quy chuẩn kỹ thuật cho AI Agent & Developer
└── CLAUDE.md                      # Tham chiếu trực tiếp @AGENTS.md
```

**Quy tắc đặt file:**

- Mọi tính năng mới đặt trong `src/features/<ten_feature>/` với đầy đủ thư mục con theo nhu cầu (`api`, `components`, `schemas`, `stores`, `types`).
- Widget dùng chung toàn dự án đặt trong `src/components/ui/`, không phụ thuộc ngược vào `src/features/*`.
- Giữ `src/app.rs` chỉ làm nhiệm vụ điều phối trang và theme.

## 6. NPM Scripts & Quy ước Conventional Commits

| Lệnh                 | Chức năng                                                                                           |
| -------------------- | --------------------------------------------------------------------------------------------------- |
| `npm run dev`        | Biên dịch Tailwind CSS v4 (watch) và chạy `trunk serve` theo `PORT` từ `.env` / `process.env.PORT`. |
| `npm run build`      | Biên dịch Tailwind CSS v4 (`--minify`) và đóng gói Wasm release bằng `trunk build --release`.       |
| `npm run preview`    | Phục vụ thư mục `dist/` qua static HTTP server trên cổng `PORT`.                                    |
| `npm run type-check` | Kiểm tra kiểu Rust cho target `wasm32-unknown-unknown` (`cargo check`).                             |
| `npm run lint`       | Chạy `cargo clippy --target wasm32-unknown-unknown -- -D warnings` và `eslint scripts/`.            |
| `npm run format`     | Định dạng toàn bộ mã nguồn bằng `cargo fmt` và `prettier --write .`.                                |

**Quy ước Conventional Commits:**
Định dạng: `<type>(<scope>): <mô tả ngắn gọn>` (kiểm tra tự động bởi `commitlint` ở hook `commit-msg`).

- `feat`: thêm tính năng mới (ví dụ: `feat(example): add filter by category`)
- `fix`: sửa lỗi (ví dụ: `fix(wasm): remove loading overlay on startup error`)
- `refactor`: tái cấu trúc code không thay đổi hành vi
- `docs`: cập nhật tài liệu (`README.md`, `AGENTS.md`)
- `chore`: cập nhật cấu hình, tooling, dependencies
