# Hướng dẫn sử dụng – Countdown Presenter (v0.2.0)

Ứng dụng hiển thị tối đa **4 đồng hồ** (đếm ngược hoặc đếm xuôi) nổi trên màn hình phụ, điều khiển từ màn hình chính mà không làm ảnh hưởng đến PowerPoint hay ứng dụng đang mở.

---

## 1. Cài đặt & Mở ứng dụng

1. Chạy file cài đặt `Countdown Presenter_0.2.0_x64-setup.exe` (không cần quyền Administrator).
2. Mở **Countdown Presenter**. Cửa sổ **Bảng điều khiển** sẽ hiện ở màn hình chính.
3. Kết nối màn hình phụ (máy chiếu / màn hình LED) ở chế độ **Mở rộng (Extend)** trong Windows.

---

## 2. Tạo và hiển thị đồng hồ

1. Trên thanh trên cùng, kiểm tra **Màn hình phụ mặc định** đã chọn đúng màn hình trình chiếu chưa.
2. Nhấn **+ Thêm đồng hồ** (tối đa 4 đồng hồ).
3. Điền thông tin:
   - **Tên đồng hồ** (ví dụ: *Diễn giả 1*).
   - **Chế độ:** **Đếm ngược** (nhập thời lượng, chọn có đếm quá giờ không, chọn mức báo sắp hết) hoặc **Đếm xuôi** (đếm từ `00:00`, không giới hạn).
   - **Kiểu dáng:** **Số (Digital)** hoặc **Tròn (Analog)**.
   - **Màn hình hiển thị** và tọa độ **X / Y / Rộng / Cao** (tính theo pixel trên màn hình đã chọn).
4. Nhấn **Tạo đồng hồ** → đồng hồ xuất hiện ngay trên màn hình phụ, nền trong suốt, bấm chuột xuyên qua được.

---

## 3. Chỉnh vị trí bằng kéo thả

1. Tại thẻ đồng hồ trên Bảng điều khiển, nhấn **Kéo thả vị trí**.
2. Trên màn hình phụ, đồng hồ sẽ hiện khung viền nét đứt màu xanh. Kéo đồng hồ tới vị trí mong muốn (hoặc kéo mép để đổi kích thước).
3. Nhấn **Xong** (trên đồng hồ hoặc trên Bảng điều khiển). Tọa độ mới được lưu tự động và đồng hồ quay lại chế độ bấm xuyên chuột.

---

## 4. Điều khiển & Phím tắt khi đang trình chiếu PowerPoint

Bạn có thể bấm trực tiếp trên thẻ đồng hồ (**Bắt đầu / Tạm dừng / Tiếp tục / Đặt lại / Kết thúc**) hoặc dùng **phím tắt toàn cục** ngay khi PowerPoint Slide Show đang chạy (không bị mất focus, vẫn bấm mũi tên/Space chuyển slide bình thường):

| Đồng hồ | Bắt đầu / Tạm dừng / Tiếp tục | Đặt lại về ban đầu (không hỏi) |
|---|---|---|
| Đồng hồ #1 | `Ctrl + Alt + 1` | `Ctrl + Alt + Shift + 1` |
| Đồng hồ #2 | `Ctrl + Alt + 2` | `Ctrl + Alt + Shift + 2` |
| Đồng hồ #3 | `Ctrl + Alt + 3` | `Ctrl + Alt + Shift + 3` |
| Đồng hồ #4 | `Ctrl + Alt + 4` | `Ctrl + Alt + Shift + 4` |

- Để đổi phím tắt: nhấn nút **Phím tắt** ở góc trên phải → bấm vào ô muốn đổi → nhấn tổ hợp mới (bắt buộc kèm `Ctrl` hoặc `Alt`).

---

## 5. Đọc màu & Xử lý sự cố thường gặp

- **Màu đồng hồ (chế độ Đếm ngược):** Trắng (`#FFFFFF`: bình thường) → Vàng (`#FACC15`: sắp hết giờ) → Đỏ (`#EF4444`: hết giờ) → Đỏ nhạt + nhãn **QUÁ GIỜ** (`#F87171`: đang vượt giờ `+mm:ss`).
- **Mất kết nối màn hình phụ:** Đồng hồ tự ẩn nhưng **vẫn đếm giờ chính xác** trên Bảng điều khiển. Khi cắm lại dây màn hình phụ, đồng hồ tự hiện lại đúng vị trí cũ.
- **Tắt và mở lại ứng dụng:** Cấu hình 4 đồng hồ và phím tắt được giữ nguyên; các đồng hồ trở về trạng thái **Sẵn sàng**.
- **Bị ứng dụng khác che mất đồng hồ:** Nhấn **Đưa lên trên cùng** ở thanh trên cùng của Bảng điều khiển.
