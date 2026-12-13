# Product Requirements Document (PRD)

- Sản phẩm: Countdown Presenter
- Phiên bản: 0.2.0-draft (phạm vi rút gọn)
- Nền tảng: Windows 10/11 x64

## 1. Mục tiêu

Ứng dụng đồng hồ đếm giờ (đếm ngược/đếm xuôi) hiển thị nổi **toàn cục** trên màn hình phụ, điều khiển từ bảng điều khiển ở màn hình chính. Đơn giản, dễ dùng cho kỹ thuật viên sự kiện.

## 2. Yêu cầu chức năng

### Đồng hồ
- `CLK-001`: Mỗi đồng hồ chọn chế độ **đếm ngược** hoặc **đếm xuôi**.
- `CLK-002`: Đếm ngược có thời lượng; đếm xuôi đếm từ 00:00, không giới hạn, không có mốc đổi màu.
- `CLK-003`: Thao tác: Bắt đầu, Tạm dừng, Tiếp tục, Đặt lại, Kết thúc – điều khiển riêng từng đồng hồ.
- `CLK-004`: Trạng thái: `IDLE`, `RUNNING`, `PAUSED`, `OVERTIME`, `FINISHED`.
- `CLK-005`: Tối đa **4 đồng hồ** cùng lúc.
- `CLK-006`: Thao tác không hợp lệ trả lỗi có cấu trúc, không đổi trạng thái.
- `CLK-007`: Rust là nguồn thời gian duy nhất; frontend không tự đếm.
- `CLK-008`: Không có nút điều khiển tổng (chạy/dừng tất cả).

### Quá giờ và màu (chỉ áp dụng đếm ngược)
- `OVT-001`: Tùy chọn cho phép quá giờ: bật → chuyển `OVERTIME` và đếm tiếp `+mm:ss`; tắt → `FINISHED`, dừng ở `00:00`.
- `OVT-002`: Màu theo mức: bình thường `#FFFFFF`, sắp hết `#FACC15`, hết giờ `#EF4444`, quá giờ `#F87171` kèm nhãn “QUÁ GIỜ”.
- `OVT-003`: Ngưỡng “sắp hết” cấu hình theo từng đồng hồ (mặc định 1 phút).
- Đếm xuôi luôn hiển thị màu bình thường.

### Kiểu dáng
- `STY-001`: Chọn kiểu **số (digital)** hoặc **tròn (analog/vòng tiến độ)** cho từng đồng hồ.
- `STY-002`: Đổi kiểu khi đang chạy không ảnh hưởng thời gian.

### Hiển thị và vị trí
- `DSP-001`: Bảng điều khiển ở màn hình chính; đồng hồ hiển thị ở màn hình phụ được chọn.
- `DSP-002`: Đồng hồ nổi trên mọi ứng dụng (toàn cục), không chiếm focus, cho click xuyên qua.
- `DSP-003`: Đặt vị trí bằng kéo thả (chế độ chỉnh sửa) hoặc nhập X/Y, rộng/cao theo pixel.
- `DSP-004`: Mất kết nối màn hình phụ: đồng hồ ẩn nhưng vẫn chạy; bảng điều khiển vẫn hiển thị giờ và điều khiển bình thường; cắm lại thì hiện lại đúng vị trí.

### Phím tắt toàn cục
- `KEY-001`: Điều khiển từng đồng hồ bằng phím tắt toàn cục khi ứng dụng khác (PowerPoint) đang ở foreground, không chuyển focus khỏi ứng dụng đó.
- `KEY-002`: Mặc định theo vị trí đồng hồ N (1–4):
  - `Ctrl + Alt + N`: Bắt đầu / Tạm dừng / Tiếp tục (luân phiên).
  - `Ctrl + Alt + Shift + N`: Đặt lại (không hỏi xác nhận khi dùng phím tắt).
- `KEY-003`: Đổi phím tắt trong Cài đặt; phát hiện xung đột và báo dễ hiểu; giữ phím cũ nếu đăng ký phím mới thất bại.
- `KEY-004`: Không gửi phím giả sang ứng dụng khác, không đưa bảng điều khiển lên foreground, chỉ xử lý key-down.
- `KEY-005`: Phím tắt dùng các tổ hợp không trùng phím điều khiển PowerPoint (mũi tên, Space, Enter, Page Up/Down, B/W, Esc).

### Lưu trữ
- `STO-001`: Lưu **cấu hình** đồng hồ và phím tắt (SQLite). Mở lại app chỉ khôi phục cấu hình, đồng hồ về `IDLE`.

## 3. Phi chức năng
- `NFR-001`: Offline hoàn toàn.
- `NFR-002`: Thời gian chính xác, không phụ thuộc tốc độ render (deadline-based).
- `NFR-003`: Cập nhật UI ~200 ms.
- `NFR-004`: Không yêu cầu quyền Administrator.
- `NFR-005`: Có installer Windows, gỡ cài đặt sạch.
- `NFR-006`: Giao diện tiếng Việt.

## 4. Quy tắc trạng thái

| Trạng thái | Hành động hợp lệ |
|---|---|
| IDLE | Bắt đầu |
| RUNNING | Tạm dừng, Đặt lại, Kết thúc |
| PAUSED | Tiếp tục, Đặt lại, Kết thúc |
| OVERTIME | Tạm dừng, Đặt lại, Kết thúc |
| FINISHED | Đặt lại |

- Hết giờ (đếm ngược): `allowOvertime` ? `OVERTIME` : `FINISHED`.
- Tiếp tục từ PAUSED quay về trạng thái trước khi tạm dừng.
- Đặt lại → `IDLE`. Đặt lại/Xóa khi đồng hồ đang chạy hoặc tạm dừng cần xác nhận.

## 5. Ngoài phạm vi
Preset, nút điều khiển tổng, khôi phục thời gian đang chạy, onboarding, âm thanh, điều khiển PowerPoint, cloud, mobile, tài khoản.
