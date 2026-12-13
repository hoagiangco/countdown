# Implementation Plan (0.2.0)

Làm theo bước nhỏ, mỗi bước có gate. Ưu tiên giảm rủi ro overlay trước.

## B0 – Môi trường
Kiểm tra Node, Rust (MSVC), Tauri CLI v2, WebView2; khóa phiên bản.
**Gate:** Tauri hello-world build và chạy.

## B1 – Skeleton
Tauri 2 + Next.js static export; route `/control`, `/clock`; module Rust theo ARCHITECTURE; SQLite migration 001; lint/typecheck/fmt/clippy/test.
**Gate:** mở cửa sổ điều khiển + 1 cửa sổ đồng hồ rỗng; DB migrate được.

## B2 – Prototype overlay toàn cục (GATE CỨNG)
Native styles, topmost, no-activate, click-through bật/tắt; test theo OVERLAY_SPEC §6; đo RAM/CPU với 4 cửa sổ.
**Gate:** đạt tiêu chí hoặc có quyết định điều chỉnh phạm vi.

## B3 – Clock Engine
ClockManager (≤4), state machine, countdown/countup, overtime bật/tắt, ticker 200 ms, commands; unit tests.
**Gate:** test pass, thời gian không phụ thuộc UI.

## B4 – Overlay & màn hình
OverlayManager theo cấu hình, vị trí pixel, chế độ kéo thả, DigitalClock/AnalogClock, theo dõi rút/cắm màn hình.
**Gate:** 4 đồng hồ đúng giờ; rút/cắm màn phụ không sai giờ.

## B5 – Bảng điều khiển
Thẻ đồng hồ, form thêm/sửa, xác nhận, lưu cấu hình, thông báo.
**Gate:** tạo 4 đồng hồ chạy song song; đổi kiểu/vị trí khi chạy không sai giờ; mở lại app giữ cấu hình.

## B5b – Phím tắt toàn cục
`tauri-plugin-global-shortcut`; mặc định Ctrl+Alt+1..4 / Ctrl+Alt+Shift+1..4; xử lý trong Rust; phát hiện xung đột; màn hình Cài đặt phím tắt.
**Gate:** khi PowerPoint Slide Show đang chạy, bấm phím tắt điều khiển đúng đồng hồ, PowerPoint không mất focus, chuyển slide vẫn bình thường.

## B6 – Đóng gói
NSIS per-user + WebView2; test Win10/11, 2 màn hình, DPI khác nhau; hướng dẫn 1 trang.
**Gate:** cài trên máy sạch, chạy offline.

## Quality gates mọi bước
`tsc --noEmit`, ESLint, frontend tests, `cargo fmt --check`, `cargo clippy`, `cargo test`. Hành vi native chưa test ghi `NOT VERIFIED`.

## Báo cáo mỗi bước
Mục tiêu · Requirement IDs · File thay đổi · Lệnh đã chạy + kết quả · Lỗi còn lại · Kết luận PASS/FAIL/PARTIAL/NOT VERIFIED.
