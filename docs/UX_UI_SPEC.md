# UX/UI Specification (0.2.0)

## 1. Nguyên tắc
Simplicity First: tiếng Việt phổ thông, nút lớn có chữ, dark theme tối giản, không thuật ngữ kỹ thuật (“click-through”, “monitor ID”…).

## 2. Bảng điều khiển (màn chính)
- Thanh trên gọn: tên app + số lượng (`N/4`), chọn màn hình phụ mặc định, trạng thái màn phụ, nút Phím tắt, Thêm đồng hồ. (Đồng hồ tự động duy trì nổi trên cùng khi chuyển sang ứng dụng trình chiếu.)
- Thanh trạng thái focus bàn phím (khi chạy trên desktop): hiển thị cửa sổ đang nhận bàn phím (`Bàn phím: Bảng điều khiển` hoặc tên cửa sổ ngoài như PowerPoint) và 1 nút switch `Keyboard` (Bật = bảng điều khiển nhận phím; Tắt = bật `WS_EX_NOACTIVATE` để chỉ thao tác chuột và trả phím về cửa sổ ngoài).
- Bảng danh sách tối đa 4 đồng hồ, mỗi thuộc tính là một cột:
  - `#` · `Đồng hồ` (chấm trạng thái + tên) · `Chế độ` (`Ngược`/`Xuôi`) · `Kiểu` (`Số`/`Tròn`) · `Màn hình` (`Chính`/`Phụ N`/`Mất màn`) · `Phím tắt` · `Thời gian` (giờ + trạng thái ngắn) · `Thao tác`.
  - Cột `Thao tác` gom 2 nhóm nút gọn (`Bắt đầu`/`Tạm dừng`/`Tiếp tục`/`Chạy lại` | `Đặt lại` | `Kết thúc` và `Vị trí`/`Xong` | `Ẩn`/`Hiện` | `Sửa` | `Xóa`). Khi thu nhỏ cửa sổ (`< 880px`), tự chuyển sang dòng gọn 2 tầng không cần thanh cuộn ngang.
- Thanh dưới cùng gọn 1 dòng hiển thị tóm tắt bản quyền từ `copyright.json` và nút `Bản quyền` mở popup chi tiết.

## 3. Popup Thêm / Sửa đồng hồ
Mở dạng popup gọn: Tên · Màn hình (custom dropdown không chiếm focus) · Đếm ngược/Đếm xuôi · Kiểu: Số / Tròn · Thời lượng (giờ:phút:giây kèm nút `-`/`+` chuột + preset nhanh) · Cho phép quá giờ · Báo sắp hết trước (mặc định 1 phút) · X, Y, Rộng, Cao (pixel) · Cỡ chữ (`Tự động` co giãn theo khung hoặc `16–300px` tùy ý) · Độ đục nền (`0–100%`, thanh trượt + preset nhanh) · Hiển thị ngay sau khi lưu. Các mục quá giờ/sắp hết ẩn khi chọn đếm xuôi. Khi switch `Keyboard` đang tắt, hiển thị thanh thông báo và nút `Bật Keyboard để gõ chữ`.

## 3b. Cài đặt phím tắt
Bảng 2 cột (Chạy/Tạm dừng, Đặt lại) × 4 đồng hồ; nhấn ô rồi bấm tổ hợp mới; báo “Phím tắt này đang được ứng dụng khác sử dụng. Hãy chọn tổ hợp khác.” khi xung đột; nút “Khôi phục mặc định”.

## 4. Cửa sổ đồng hồ
- Kiểu số: `mm:ss` hoặc `h:mm:ss`, font đơn cách, nền bán trong suốt.
- Kiểu tròn: vòng tiến độ SVG + số ở giữa (đếm xuôi: vòng quay theo phút).
- Quá giờ: `+mm:ss` và nhãn “QUÁ GIỜ”. Không dùng màu làm tín hiệu duy nhất.

## 5. Màu
Bình thường `#FFFFFF` · Sắp hết `#FACC15` · Hết giờ `#EF4444` · Quá giờ `#F87171`.

## 6. Thông báo
Nêu chuyện gì xảy ra, ảnh hưởng, và cần làm gì. Ví dụ: “Mất màn hình phụ. Đồng hồ vẫn đang chạy. Hãy kiểm tra dây kết nối.”

## 7. Xác nhận
Chỉ khi Đặt lại/Xóa đồng hồ đang chạy hoặc tạm dừng.
