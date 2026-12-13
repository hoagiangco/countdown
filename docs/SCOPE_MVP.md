# MVP Scope – Countdown Presenter (0.2.0)

## Must Have
1. Đồng hồ đếm ngược và đếm xuôi.
2. Kiểu dáng: số hoặc tròn.
3. Tối đa 4 đồng hồ chạy cùng lúc, điều khiển riêng từng cái.
4. Vị trí: kéo thả hoặc nhập tọa độ pixel (X/Y, rộng/cao).
5. Quá giờ bật/tắt, màu và nhãn theo mức thời gian.
6. Bảng điều khiển ở màn chính, đồng hồ ở màn phụ.
7. Mất màn phụ vẫn chạy bình thường, điều khiển từ màn chính.
8. Đồng hồ nổi toàn cục trên mọi ứng dụng.
9. Phím tắt toàn cục cho từng đồng hồ (Ctrl+Alt+1..4 chạy/tạm dừng, Ctrl+Alt+Shift+1..4 đặt lại), không ảnh hưởng PowerPoint.
10. Lưu cấu hình đồng hồ (SQLite), installer Windows, offline.

## Won't Have (MVP)
- Preset thời lượng, nút/phím chạy-dừng tất cả.
- Khôi phục thời gian đang chạy sau khi tắt app.
- Mốc đổi màu cho đếm xuôi.
- Onboarding, âm thanh, đa ngôn ngữ, theme.
- Điều khiển PowerPoint, cloud, mobile, tài khoản, backend server.

## Rủi ro

| Hạng mục | Mức | Xử lý |
|---|---|---|
| Overlay toàn cục (topmost, click-through, no-focus với WebView2) | Cao | Prototype sớm trên máy thật |
| Nổi trên ứng dụng fullscreen độc quyền | Cao | Test, ghi giới hạn |
| Rút/cắm màn phụ, DPI khác nhau | Trung bình | Test thực tế |
| Xung đột phím tắt với ứng dụng khác | Trung bình | Phát hiện xung đột, cho đổi phím |
| 4 cửa sổ WebView2 cùng lúc (RAM/CPU) | Trung bình | Đo hiệu năng ở prototype |

## Hoàn thành khi
Tất cả Must Have đã kiểm thử trên Windows thật, không còn lỗi critical, installer chạy trên máy sạch.
