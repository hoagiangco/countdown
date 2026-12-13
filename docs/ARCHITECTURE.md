# Architecture – Countdown Presenter (0.2.0)

## 1. Tổng quan
- Tauri 2: runtime, quản lý cửa sổ.
- Next.js static export + React + TypeScript (strict), Zustand: UI điều khiển và UI đồng hồ.
- Rust: Clock Engine, Overlay Manager, Display Monitor, lưu cấu hình.
- SQLite: chỉ lưu cấu hình.
- Win32 API (crate `windows`): style cửa sổ overlay.

## 2. Nguyên tắc
1. Rust Clock Engine là nguồn thời gian duy nhất; không `setInterval` đếm ở frontend.
2. Cửa sổ đồng hồ chỉ render tick nhận từ Rust.
3. Lỗi/mất cửa sổ đồng hồ không ảnh hưởng engine.
4. Không ghi DB theo tick; chỉ ghi khi cấu hình thay đổi.
5. Không gọi `SetForegroundWindow`, không gửi phím giả.

## 3. Clock Engine
- `ClockManager { clocks: HashMap<ClockId, Clock> }`, tối đa 4.
- Mỗi clock: state machine riêng, deadline-based với `Instant`.
  - Đếm ngược: `remaining = deadline - now`; quá giờ: `overtime = now - deadline`.
  - Đếm xuôi: `elapsed = accumulated + (now - started_at)`.
- Một ticker thread ~200 ms phát `clock:tick` cho các clock đang chạy.

## 4. Cấu trúc thư mục

```text
src-tauri/src/
├── commands/      # tauri commands
├── clock/         # engine.rs, state.rs, transitions.rs, manager.rs
├── overlay/       # manager.rs, windows_native.rs
├── display/       # liệt kê + theo dõi màn hình
├── hotkeys/       # tauri-plugin-global-shortcut, map phím -> clock slot
├── focus/         # theo dõi foreground window + WS_EX_NOACTIVATE cho control
├── database/      # connection.rs, migrations/, clock_repo.rs
└── lib.rs

src/
├── app/control/   # bảng điều khiển (màn chính)
├── app/clock/     # cửa sổ đồng hồ (?id=...)
├── components/    # DigitalClock, AnalogClock, ClockCard, ClockForm
├── stores/        # zustand: cache state từ Rust
├── services/      # wrapper invoke/listen
└── types/
```

## 5. Contract

```ts
interface ClockConfig {
  id: string;
  name: string;
  mode: "countdown" | "countup";
  durationMs: number;        // chỉ dùng cho countdown
  allowOvertime: boolean;    // chỉ dùng cho countdown
  warningMs: number;         // mặc định 60000
  style: "digital" | "analog";
  monitorId: string;
  x: number; y: number;      // pixel, tương đối với màn hình đích
  width: number; height: number;
  visible: boolean;
  bgOpacity: number;         // 0..100 (%), mặc định 75
  fontSize: number;          // 0 = tự động theo khung, 16..300 px
}

interface ClockTick {
  id: string;
  status: "IDLE" | "RUNNING" | "PAUSED" | "OVERTIME" | "FINISHED";
  elapsedMs: number;
  remainingMs: number;
  overtimeMs: number;
  level: "normal" | "warning" | "ended" | "overtime";
  sequence: number;
}
```

Commands: `clock_list`, `clock_create`, `clock_update`, `clock_delete`, `clock_start`, `clock_pause`, `clock_resume`, `clock_reset`, `clock_stop`, `clock_edit_position(id, enabled)`, `display_list`, `hotkey_list`, `hotkey_update`, `control_focus_status`, `control_set_focus_lock(locked)`, `control_restore_external_focus`.

Hotkey được xử lý hoàn toàn trong Rust (gọi thẳng ClockManager), không đi qua frontend, không đổi focus. Đồng hồ được gán slot 1–4 theo thứ tự trên bảng điều khiển. `FocusManager` theo dõi `GetForegroundWindow()` để hiển thị cửa sổ đang nhận bàn phím và hỗ trợ chế độ khóa focus (`WS_EX_NOACTIVATE`) theo thao tác chủ động của người dùng.

Events: `clock:tick`, `clock:state-changed`, `clock:config-changed`, `display:changed`, `hotkey:conflict`, `focus:changed`.

## 6. Database
- `clocks` (các cột theo `ClockConfig` + `slot`), `hotkeys` (action, slot, accelerator), `app_settings` (key/value), `schema_version`.
- Mở app: nạp cấu hình, mọi đồng hồ ở `IDLE`.

## 7. Bảo mật
- Capability cửa sổ đồng hồ chỉ có `event:listen`.
- Không chạy quyền Administrator.

## 8. Build
Static assets đóng gói vào Tauri; installer NSIS per-user kèm WebView2 bootstrapper.
