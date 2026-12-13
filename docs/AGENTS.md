# AGENTS.md – Countdown Presenter

## 1. Project context

Countdown Presenter là ứng dụng Windows desktop đếm ngược tổng thời lượng và hiển thị tối đa 4 đồng hồ (đếm ngược/xuôi) nổi toàn cục trên màn hình phụ.

Người dùng mục tiêu là kỹ thuật viên sự kiện không chuyên về phần mềm. Nguyên tắc UX bắt buộc: **Simplicity First**.

## 2. Source of truth

Đọc các tài liệu liên quan trong `docs/` trước khi sửa code:
- Product scope: `docs/PRD.md`, `SCOPE_MVP.md`
- UX: `docs/UX_UI_SPEC.md`
- Architecture: `docs/ARCHITECTURE.md`
- Overlay: `docs/OVERLAY_SPEC.md`
- Plan: `docs/IMPLEMENTATION_PLAN.md`

Nếu tài liệu mâu thuẫn, không tự chọn một phương án âm thầm. Báo mâu thuẫn và đề xuất cách giải quyết.

## 3. Technology constraints

- Desktop runtime: Tauri 2.
- Frontend: Next.js static export, React, TypeScript.
- State/cache frontend: Zustand nếu phù hợp.
- Backend: Rust.
- Persistence: SQLite local.
- Target: Windows 10/11, exact minimum version to be confirmed.
- Offline-first; không tạo backend server hoặc cloud dependency cho MVP.

Không dùng Next.js API routes/server actions/server runtime trong bản desktop static export.

## 4. Architectural invariants

1. Rust Clock Engine là Single Source of Truth.
2. Không implement countdown bằng setInterval decrement ở frontend.
3. Overlay không tự tính thời gian.
4. Operator và Overlay cùng render state từ backend.
5. Lỗi Overlay không được dừng Clock Engine.
6. Không ghi database mỗi UI tick.
7. Timer transitions phải được validate ở backend.
8. Không tự gửi synthetic keyboard input sang PowerPoint.
9. Không gọi SetForegroundWindow khi xử lý timer commands.
10. Không yêu cầu quyền Administrator mặc định.

## 5. UX rules

- Mặc định tiếng Việt.
- Màn hình chính ưu tiên thao tác thường dùng.
- Nút lớn, nhãn rõ, từ ngữ phổ thông.
- Thiết lập nâng cao phải tách riêng.
- Không phơi bày thuật ngữ native Windows trong UI.
- Lỗi phải giải thích ảnh hưởng và cách xử lý.
- Không tạo thêm bước xác nhận không cần thiết cho thao tác an toàn.
- Đặt lại/Xóa đồng hồ đang chạy hoặc tạm dừng phải có xác nhận.

## 6. Development workflow

Trước khi code:
1. Đọc tài liệu liên quan.
2. Xác định requirement IDs.
3. Nêu kế hoạch ngắn.
4. Xác định rủi ro và file dự kiến thay đổi.

Sau khi code:
1. Chạy quality gates liên quan.
2. Báo chính xác lệnh đã chạy và kết quả.
3. Cập nhật tài liệu nếu behavior/contract thay đổi.
4. Ghi rõ nội dung chưa kiểm thử.

Không tạo toàn bộ ứng dụng trong một lượt. Thực hiện theo phase.

## 7. Code quality

- TypeScript strict.
- Không dùng `any` để né type checking.
- Không nuốt lỗi bằng empty catch.
- Dùng structured errors cho business failures.
- Rust code phải format và test.
- Tách domain logic khỏi UI.
- Tránh abstraction quá mức khi chưa có nhu cầu.
- Không thêm dependency nếu chưa giải thích lý do.

## 8. Overlay-specific rules

- Prototype trên Windows thực tế trước khi hoàn thiện.
- Không tuyên bố click-through/non-activating/always-on-top hoạt động nếu chưa test.
- Native Windows styles phải được giải thích và kiểm thử.
- Ghi rõ trạng thái `NOT VERIFIED` nếu môi trường agent không thể chạy PowerPoint.
- Không cản thao tác chuột/bàn phím của ứng dụng bên dưới.
- Overlay chỉ nhận timer state/event từ Rust.

## 9. Documentation and decisions

- Thay đổi yêu cầu: cập nhật PRD/scope.
- Thay đổi user flow: cập nhật USER_FLOWS.
- Thay đổi giao diện: cập nhật UX_UI_SPEC.
- Thay đổi kiến trúc: tạo ADR và cập nhật ARCHITECTURE.
- Thay đổi database: cập nhật schema/migration docs.
- Thay đổi test criteria: cập nhật test plan/cases.

## 10. Required completion report

Mỗi task phải kết thúc bằng:
- Summary.
- Requirements addressed.
- Files changed.
- Tests/build commands executed.
- Results.
- Known issues.
- NOT VERIFIED items.
- Suggested next task.

Không đánh dấu Done khi test chưa chạy hoặc native behavior chưa được xác minh.
