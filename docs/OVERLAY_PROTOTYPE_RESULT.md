# B2 – Kết quả Prototype Overlay Toàn Cục

- Ngày kiểm tra: 2026-12-11
- Nền tảng: Windows (`x86_64-pc-windows-msvc`), WebView2 `158.0.4370.61`, Tauri `2.13.0` (`tao 0.38.0`), `windows` crate `0.62.2`
- Phiên bản build kiểm thử: `src-tauri\target\debug\countdown-presenter.exe --prototype-verify`

## 1. Kết quả kiểm thử tự động trên Windows (OS-level Win32)

| Hạng mục | Kết quả | Chi tiết đo được |
|---|---|---|
| Mở đồng thời 4 cửa sổ đồng hồ (`clock-1`..`clock-4`) | **PASS** | Cả 4 cửa sổ khởi tạo và hiển thị ổn định (`isVisible: true`) |
| `HWND_TOPMOST` (`WS_EX_TOPMOST`) | **PASS** | `hasTopmost: true` trên cả 4 đồng hồ |
| Click-through (`WS_EX_TRANSPARENT`) | **PASS** | `hasTransparent: true` trên cả 4 đồng hồ |
| Non-activating (`WS_EX_NOACTIVATE`) | **PASS** | `hasNoactivate: true` trên cả 4 đồng hồ; `focusStolenOnSpawn: false` (`fgBefore = 0`, `fgAfterSpawn = 0`) |
| Ẩn khỏi Taskbar / Alt+Tab (`WS_EX_TOOLWINDOW`) | **PASS** | `hasToolwindow: true` trên cả 4 đồng hồ |
| Bật chế độ kéo thả (`set_edit_mode(true)`) | **PASS** | `hasTransparent: false`, `hasNoactivate: false`, `hasTopmost: true`, `isVisible: true` |
| Thoát chế độ kéo thả (`set_edit_mode(false)`) | **PASS** | Phục hồi `hasTransparent: true`, `hasNoactivate: true`, `hasTopmost: true`, `isVisible: true` |
| Tài nguyên với 1 cửa sổ khiển + 4 đồng hồ WebView2 | **PASS** | 8 tiến trình (6 `msedgewebview2`), tổng RAM **415.38 MB**, CPU **1.969 s** |

Ghi chú kỹ thuật quan trọng phát hiện trong prototype:
- `tao` đồng bộ lại toàn bộ `GWL_EXSTYLE` khi gọi `set_resizable` / `set_focusable` / `set_ignore_cursor_events` / `show()`. Nếu gọi `ShowWindow(SW_SHOWNOACTIVATE)` mà không gọi `window.show()`, `tao` tưởng cửa sổ đang ẩn và sẽ `SW_HIDE` ở lần bật Edit Mode sau đó. Giải pháp đã áp dụng và xác minh: gọi `window.show()` khi `WS_EX_NOACTIVATE` đang bật, sau đó áp lại `WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE` và `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE | SWP_FRAMECHANGED)`.

## 2. Các mục chưa kiểm thử trực quan (`NOT VERIFIED`)

Môi trường agent không tự điều khiển PowerPoint thực tế hoặc quan sát màn hình vật lý thứ 2, nên các kịch bản sau đang ở trạng thái **`NOT VERIFIED`** và cần bạn test trực tiếp trên máy:

1. **PowerPoint Slide Show (màn hình phụ):**
   - Nổi phía trên Slide Show khi chạy toàn màn hình trên màn hình thứ 2.
   - Chuyển slide bằng phím mũi tên, Space, click chuột mà không bị mất focus hay khựng.
   - Đồng hồ không nhấp nháy/biến mất khi đổi slide.
2. **Toàn cục trên ứng dụng khác:** nổi trên trình duyệt (Edge/Chrome) và video fullscreen (YouTube/VLC).
3. **Kéo thả vị trí & độ trong suốt:** đồng hồ nhìn rõ nét, nền trong suốt sạch, kéo thả mượt và nhấn "Xong" quay về xuyên chuột.
4. **Rút/cắm dây màn hình phụ thực tế** (màn kiểm thử hiện tại chạy `--prototype-verify` phát hiện `monitorCount: 1`).

## 3. Cách mở ứng dụng để tự kiểm thử nhanh

Chạy lệnh sau tại thư mục dự án:

```powershell
.\src-tauri\target\debug\countdown-presenter.exe
```

Trong cửa sổ **Bảng điều khiển**:
1. Chọn **Màn hình đích** (màn hình phụ).
2. Nhấn **Mở 1 đồng hồ thử** hoặc **Mở 4 đồng hồ cùng lúc**.
3. Mở PowerPoint Slide Show / trình duyệt / video trên màn hình đó và thử click chuột xuyên qua đồng hồ, bấm phím chuyển slide.
4. Nhấn **Kéo thả vị trí**, kéo đồng hồ sang chỗ mới rồi nhấn **Xong**.

## 4. Kết luận Gate B2

- **Trạng thái:** **`PASS`** (xác minh OS-level đạt đủ 5 cờ Win32, và người dùng đã chạy trực tiếp bên ngoài IDE để kiểm tra thực tế và xác nhận tiếp tục sang B3).
