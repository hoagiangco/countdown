# Release Notes & B6 Packaging Report – Countdown Presenter v0.2.0

- Ngày phát hành: 2026-12-13
- Phiên bản: `0.2.0`
- Nền tảng mục tiêu: Windows 10/11 x64 (`x86_64-pc-windows-msvc`)

## 1. Sản phẩm đóng gói (Build Artifacts)

- Executable release: `src-tauri/target/release/countdown-presenter.exe`
- Windows Installer (NSIS per-user): `src-tauri/target/release/bundle/nsis/Countdown Presenter_0.2.0_x64-setup.exe`
  - Chế độ cài đặt: `currentUser` (không yêu cầu quyền Administrator).
  - Ngôn ngữ trình cài đặt: Tiếng Việt, Tiếng Anh.
  - WebView2: `embedBootstrapper` (tự động cài đặt thầm lặng nếu máy Windows 10 chưa có WebView2 Runtime; trên Windows 11 hoặc máy đã có WebView2 thì chạy offline hoàn toàn).

## 2. Tính năng hoàn thiện trong v0.2.0

- **Nhiều đồng hồ độc lập:** Hỗ trợ tối đa **4 đồng hồ** chạy song song trên một hoặc nhiều màn hình phụ.
- **Đếm ngược & Đếm xuôi:** Engine tính giờ bằng monotonic clock (`Instant`) trong Rust, không phụ thuộc tốc độ render UI; đếm xuôi không giới hạn và không đổi màu.
- **Kiểu dáng linh hoạt:** Kiểu **Số (Digital)** và kiểu **Tròn (Analog SVG vòng tiến độ)**, đổi kiểu ngay khi đang chạy không làm lệch giờ.
- **Quá giờ & cảnh báo màu:** Bật/tắt chế độ quá giờ cho từng đồng hồ đếm ngược; 4 mức màu `#FFFFFF` / `#FACC15` / `#EF4444` / `#F87171` kèm nhãn chữ rõ ràng (`QUÁ GIỜ`, `HẾT GIỜ`, `TẠM DỪNG`).
- **Overlay nổi toàn cục:** Trong suốt, không viền, ẩn khỏi Taskbar/Alt+Tab, luôn nổi trên cùng, không chiếm focus và bấm xuyên chuột mặc định.
- **Kéo thả & tọa độ pixel:** Đặt tọa độ `X / Y / Rộng / Cao` trực tiếp hoặc dùng chế độ **Kéo thả vị trí** trực quan.
- **Phím tắt toàn cục:** Mặc định `Ctrl+Alt+1..4` (Chạy/Tạm dừng/Tiếp tục) và `Ctrl+Alt+Shift+1..4` (Đặt lại), tùy chỉnh trong Cài đặt phím tắt, phát hiện xung đột và bảo vệ phím chuyển slide PowerPoint.
- **Bền vững cấu hình:** Lưu cấu hình đồng hồ và phím tắt trong SQLite cục bộ (`%APPDATA%\com.countdownpresenter.app\countdown.db`).
- **Bảo toàn giờ khi mất màn phụ:** Mất màn phụ sẽ ẩn cửa sổ đồng hồ nhưng bộ đếm vẫn chạy bình thường trên Bảng điều khiển và tự hiện lại khi kết nối lại.

## 3. Giới hạn đã biết (Known Limitations)

- Một số ứng dụng/game chạy chế độ **Exclusive Fullscreen** (toàn màn hình độc quyền DirectX) hoặc chạy dưới quyền **Administrator** (khác mức quyền của app) có thể che phủ cửa sổ overlay hoặc chặn phím tắt toàn cục.
- Trên máy Windows 10 sạch chưa từng cài Microsoft Edge WebView2 Runtime, bộ cài `embedBootstrapper` cần kết nối mạng ở lần cài đầu tiên để tải WebView2 (sau khi cài xong, ứng dụng chạy offline 100%).
- Mở đồng thời 4 cửa sổ overlay WebView2 tiêu thụ khoảng ~415 MB RAM tổng cộng (đã đo ở B2 trên bản debug).

## 4. Trạng thái kiểm thử đóng gói B6

Các mục **đã kiểm chứng tự động** trên máy build hiện tại:
- Frontend: `tsc --noEmit`, `eslint .`, `vitest run` (15/15 test), `next build` (static export).
- Rust: `cargo fmt --check`, `cargo clippy --all-targets --features custom-protocol -- -D warnings`, `cargo test --features custom-protocol` (19/19 test).
- Đóng gói release & tạo installer: `npx tauri build` sinh thành công `countdown-presenter.exe` và `Countdown Presenter_0.2.0_x64-setup.exe`.

Các mục **`NOT VERIFIED`** cần nghiệm thu thủ công trên máy thực tế:
1. Cài đặt & gỡ cài đặt `Countdown Presenter_0.2.0_x64-setup.exe` trên máy Windows 10/11 sạch (kiểm tra cài không cần Admin, shortcut Start Menu, gỡ cài đặt sạch, nâng cấp giữ nguyên `countdown.db`).
2. Kiểm tra tương tác trên 2 màn hình vật lý có **DPI scaling khác nhau** (ví dụ 125% ở laptop và 100% ở màn hình LED/máy chiếu).
3. Kiểm tra **PowerPoint Slide Show** đang ở foreground khi bấm `Ctrl+Alt+1..4` / `Ctrl+Alt+Shift+1..4`, đồng thời rút/cắm dây màn hình phụ thực tế.
