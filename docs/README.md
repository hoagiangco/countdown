# Countdown Presenter – Documentation Pack

Bộ tài liệu nền tảng để phát triển ứng dụng Countdown Presenter trên Windows.

## Danh sách tài liệu

| File | Mục đích |
|---|---|
| `PRODUCT_VISION.md` | Tầm nhìn, người dùng mục tiêu và giá trị sản phẩm |
| `PRD.md` | Yêu cầu sản phẩm và tiêu chí thành công |
| `SCOPE_MVP.md` | Phạm vi MVP, ngoài phạm vi và ưu tiên |
| `USER_FLOWS.md` | Luồng sử dụng và xử lý tình huống |
| `UX_UI_SPEC.md` | Nguyên tắc UX/UI, đặc biệt Simplicity First |
| `ARCHITECTURE.md` | Kiến trúc ứng dụng và ranh giới module |
| `OVERLAY_SPEC.md` | Đặc tả cửa sổ đồng hồ nổi toàn cục |
| `IMPLEMENTATION_PLAN.md` | Các phase triển khai và cổng nghiệm thu |
| `AGENTS.md` | Quy tắc làm việc cho Codex/AI coding agents |
| `USER_GUIDE.md` | Hướng dẫn sử dụng 1 trang cho kỹ thuật viên |
| `RELEASE_NOTES.md` | Ghi chú phát hành, sản phẩm đóng gói và giới hạn đã biết |

## Trạng thái tài liệu

- Phiên bản: `0.2.0-draft (phạm vi rút gọn)`
- Ngôn ngữ: Tiếng Việt
- Nền tảng mục tiêu: Windows 10/11
- Trạng thái: Cơ sở thiết kế ban đầu; các quyết định ghi `TBD` cần được xác nhận trước khi triển khai tương ứng.

## Cách sử dụng

1. Đưa toàn bộ thư mục `docs` và file `AGENTS.md` vào repository.
2. Đọc `PRODUCT_VISION.md`, `PRD.md` và `SCOPE_MVP.md` trước.
3. Xác nhận các mục `TBD` trong tài liệu.
4. Giao AI coding agent thực hiện Phase 0 trong `IMPLEMENTATION_PLAN.md`.
5. Không triển khai đầy đủ Overlay trước khi prototype kỹ thuật vượt qua các bài kiểm thử PowerPoint thực tế.

## Nguyên tắc nguồn sự thật

Tài liệu đã được commit vào repository là nguồn yêu cầu chính thức. Khi yêu cầu thay đổi, cập nhật tài liệu trước hoặc cùng pull request thay đổi code. Không xem nội dung hội thoại riêng lẻ là đặc tả thay thế tài liệu.
