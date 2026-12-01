## Mô tả thay đổi

- Tóm tắt mục tiêu và phạm vi thay đổi của PR này.

## Loại thay đổi

- [ ] `feat`: Tính năng mới
- [ ] `fix`: Sửa lỗi
- [ ] `refactor`: Tái cấu trúc code (không đổi hành vi)
- [ ] `docs`: Cập nhật tài liệu
- [ ] `chore`: Cấu hình, tooling, dependencies

## Checklist trước khi merge

- [ ] `npm run type-check` pass không lỗi
- [ ] `npm run lint` pass không cảnh báo (`clippy -D warnings` & `eslint`)
- [ ] `npm run build` đóng gói Wasm + Tailwind CSS thành công
- [ ] Giữ `src/app.rs` (`eframe::App::ui`) mỏng, logic nằm trong `src/features/*`
- [ ] Commit tuân thủ Conventional Commits
