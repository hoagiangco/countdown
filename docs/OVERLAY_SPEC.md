# Overlay Specification (0.2.0)

## 1. Mục tiêu
Mỗi đồng hồ là một cửa sổ nổi **toàn cục** trên màn hình phụ, phía trên mọi ứng dụng (trình duyệt, PowerPoint, video...), không chiếm focus và không cản thao tác chuột/bàn phím.

## 2. Hành vi
- Trong suốt, không viền, không hiện taskbar.
- Always-on-top, non-activating, click-through mặc định.
- Tối đa 4 cửa sổ đồng hồ.
- Không có logic thời gian; chỉ render `clock:tick`.

## 3. Vị trí
- Nhập X/Y/rộng/cao theo pixel, tương đối với góc trên-trái màn hình đích.
- Chế độ chỉnh sửa: tắt click-through, hiện viền, kéo thả/đổi kích thước; nút “Xong” lưu tọa độ và bật lại click-through.

## 4. Native Windows
- `WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW`.
- `SetWindowPos(HWND_TOPMOST, …, SWP_NOACTIVATE)`, hiển thị bằng `SW_SHOWNOACTIVATE`.
- Phải xác minh với WebView2 trên máy thật.

## 5. Màn hình
- Liệt kê màn hình; mặc định chọn màn phụ đầu tiên.
- Mất màn hình đích: ẩn đồng hồ, engine vẫn chạy, bảng điều khiển hiện “Mất màn hình phụ – đồng hồ vẫn đang chạy”.
- Cắm lại: tự hiện lại đúng vị trí đã lưu.
- Tọa độ vượt khỏi màn hình (đổi độ phân giải): kẹp về trong vùng màn hình.

## 6. Prototype bắt buộc
Chứng minh: nổi trên trình duyệt, PowerPoint Slide Show, video fullscreen; không mất focus; click xuyên qua; 4 đồng hồ cùng lúc trên màn phụ; rút/cắm màn phụ. Mục chưa test ghi `NOT VERIFIED`.

## 7. Giới hạn đã biết
Ứng dụng/game fullscreen độc quyền có thể che overlay. Phiên bản Windows/GPU khác nhau có thể khác hành vi.
