# Phase 0 Report – Kiểm tra môi trường & Chốt kỹ thuật (B0)

- Ngày kiểm tra: 2026-12-11
- Nền tảng kiểm tra: Windows (`x86_64-pc-windows-msvc`)
- Tài liệu tham chiếu: `docs/IMPLEMENTATION_PLAN.md` (0.2.0), `docs/ARCHITECTURE.md` (0.2.0), `docs/OVERLAY_SPEC.md` (0.2.0)

## 1. Kết quả kiểm tra môi trường (Prerequisites)

| Thành phần | Trạng thái | Phiên bản / Chi tiết đã xác minh |
|---|---|---|
| Node.js | Đạt | `v24.22.1` |
| npm | Đạt | `11.19.1` |
| Rust (`rustc`) | Đạt | `1.100.1 (20ddd0171 2026-11-25)` (`x86_64-pc-windows-msvc`) |
| Cargo | Đạt | `1.100.1 (3acc79c0c 2026-11-05)` |
| `rustfmt` | Đạt | `1.11.0-stable (20ddd01716 2026-11-25)` |
| `clippy` | Đạt | `0.1.100 (20ddd01716 2026-11-25)` |
| Visual Studio C++ Build Tools | Đạt | `Visual Studio Community 2022` (có `Microsoft.VisualStudio.Component.VC.Tools.x86.x64`) |
| Windows SDK | Đạt | `10.0.22621.0` |
| WebView2 Runtime | Đạt | `158.0.4370.61` (HKLM) |
| Tauri CLI v2 | Sẽ cài ở B1 | Cài cục bộ qua `@tauri-apps/cli` (devDependency npm) |
| Git repository | Chưa khởi tạo | Chưa chạy `git init` trong workspace |

Ghi chú cài đặt:
- `winget` không khả dụng trong môi trường hiện tại; Rust toolchain đã được cài đặt trực tiếp bằng bộ cài chính thức `rustup-init.exe` (`stable-x86_64-pc-windows-msvc`).
- `pnpm` qua Corepack gặp lỗi DNS trong sandbox nên sử dụng `npm` làm package manager chính thức.

## 2. Chốt lựa chọn Stack & Dependency

| Hạng mục | Lựa chọn | Lý do |
|---|---|---|
| Package manager | `npm` (`11.19.1`) | Hoạt động ổn định, không phụ thuộc Corepack tải mạng |
| Desktop runtime | Tauri 2 (`@tauri-apps/cli` cục bộ) | Đúng chuẩn `ARCHITECTURE.md`, quản lý multi-window |
| Frontend | Next.js static export (`output: 'export'`), React, TypeScript strict, Zustand | Không cần Node.js runtime khi đóng gói; xuất ra thư mục tĩnh cho `frontendDist` |
| SQLite (Rust) | `rusqlite` với feature `bundled` | Tự biên dịch SQLite vào binary, không phụ thuộc DLL ngoài; kiểm soát migration trực tiếp ở Rust repository layer |
| Win32 Native Overlay | Crate `windows` (Win32 API) | Bổ sung `WS_EX_LAYERED`, `WS_EX_TRANSPARENT`, `WS_EX_NOACTIVATE`, `WS_EX_TOOLWINDOW`, `SetWindowPos(HWND_TOPMOST, SWP_NOACTIVATE)` cho cửa sổ đồng hồ nổi |
| Global Hotkeys | `tauri-plugin-global-shortcut` | Plugin chính thức Tauri 2; xử lý trực tiếp tại Rust, không làm mất focus PowerPoint |

## 3. Đăng ký rủi ro ban đầu (Risk Register)

1. **Overlay toàn cục với WebView2 (Cao):** Kiểm thử tính tương thích của `WS_EX_TRANSPARENT` + `WS_EX_NOACTIVATE` + nền trong suốt trên WebView2 và `HWND_TOPMOST` trước PowerPoint Slide Show (sẽ thử nghiệm bắt buộc ở B2).
2. **Ứng dụng Fullscreen độc quyền (Cao):** Một số app/game fullscreen độc quyền có thể che phủ overlay; cần kiểm thử thực tế và ghi rõ giới hạn ở B2.
3. **4 cửa sổ WebView2 chạy đồng thời (Trung bình):** Theo dõi RAM/CPU khi mở tối đa 4 cửa sổ đồng hồ cùng lúc ở B2.
4. **Rút/cắm màn hình phụ & khác biệt DPI (Trung bình):** Kiểm tra tính tọa độ pixel tương đối trên màn hình phụ có DPI scaling khác nhau ở B2/B4.
5. **Xung đột phím tắt toàn cục (Trung bình):** Xử lý lỗi đăng ký phím tắt từ OS, thông báo rõ và giữ phím cũ.

## 4. Trạng thái Gate B0

- **Toolchain & môi trường build:** **PASS** (Node.js, npm, Rust, Cargo, rustfmt, clippy, VS Community 2022 VC Tools, Windows 10/11 SDK, WebView2 đều sẵn sàng).
- **Chưa kiểm thử (`NOT VERIFIED`):**
  - Biên dịch và chạy thử ứng dụng Tauri 2 hello-world (`cargo tauri dev` / `build`) — chuyển sang thực hiện và nghiệm thu trực tiếp trong **B1 – Skeleton**.
