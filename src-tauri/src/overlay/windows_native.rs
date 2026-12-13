use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayStyleFlags {
    pub has_topmost: bool,
    pub has_transparent: bool,
    pub has_noactivate: bool,
    pub has_toolwindow: bool,
    pub is_visible: bool,
}

#[cfg(target_os = "windows")]
mod win32 {
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

    use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        CallWindowProcW, GetForegroundWindow, GetWindow, GetWindowLongPtrW, GetWindowTextLengthW,
        GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible,
        PostMessageW, SetForegroundWindow, SetLayeredWindowAttributes, SetWindowLongPtrW,
        SetWindowPos, ShowWindow, GWLP_WNDPROC, GWL_EXSTYLE, GW_HWNDNEXT, HWND_TOPMOST, LWA_ALPHA,
        MA_NOACTIVATE, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
        SW_SHOWNOACTIVATE, WA_INACTIVE, WM_ACTIVATE, WM_APP, WM_MOUSEACTIVATE, WM_NCACTIVATE,
        WS_EX_APPWINDOW, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST,
        WS_EX_TRANSPARENT,
    };

    use super::OverlayStyleFlags;
    use crate::error::AppError;

    const WM_APP_BOUNCE_FOCUS: u32 = WM_APP + 42;

    static CONTROL_HWND: AtomicIsize = AtomicIsize::new(0);
    static CONTROL_ORIG_WNDPROC: AtomicIsize = AtomicIsize::new(0);
    static CONTROL_FOCUS_LOCKED: AtomicBool = AtomicBool::new(false);
    static CONTROL_LAST_EXTERNAL_HWND: AtomicIsize = AtomicIsize::new(0);

    unsafe extern "system" fn control_wndproc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        let locked = CONTROL_FOCUS_LOCKED.load(Ordering::Acquire);

        if locked {
            match msg {
                WM_MOUSEACTIVATE => {
                    return LRESULT(MA_NOACTIVATE as isize);
                }
                WM_NCACTIVATE => {
                    let orig = CONTROL_ORIG_WNDPROC.load(Ordering::Acquire);
                    if orig != 0 {
                        let proc_fn: windows::Win32::UI::WindowsAndMessaging::WNDPROC =
                            Some(std::mem::transmute::<
                                isize,
                                unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
                            >(orig));
                        return CallWindowProcW(proc_fn, hwnd, msg, WPARAM(0), lparam);
                    }
                }
                WM_ACTIVATE => {
                    let activate_state = (wparam.0 & 0xFFFF) as u32;
                    if activate_state != WA_INACTIVE {
                        let mut bounce_target = lparam.0;
                        let current_pid = std::process::id();
                        let valid_lparam = if bounce_target != 0
                            && bounce_target != hwnd.0 as isize
                            && is_valid_visible_window(bounce_target)
                        {
                            let mut pid: u32 = 0;
                            let _ = GetWindowThreadProcessId(
                                HWND(bounce_target as *mut core::ffi::c_void),
                                Some(&mut pid),
                            );
                            pid != current_pid
                        } else {
                            false
                        };

                        if valid_lparam {
                            CONTROL_LAST_EXTERNAL_HWND.store(bounce_target, Ordering::Release);
                        } else {
                            bounce_target = CONTROL_LAST_EXTERNAL_HWND.load(Ordering::Acquire);
                        }

                        if bounce_target != 0 {
                            let _ = PostMessageW(
                                Some(hwnd),
                                WM_APP_BOUNCE_FOCUS,
                                WPARAM(bounce_target as usize),
                                LPARAM(0),
                            );
                        }
                    }
                }
                WM_APP_BOUNCE_FOCUS => {
                    let target = wparam.0 as isize;
                    if target != 0 && GetForegroundWindow() == hwnd {
                        let _ = activate_window_raw(target);
                    }
                    return LRESULT(0);
                }
                _ => {}
            }
        }

        let orig = CONTROL_ORIG_WNDPROC.load(Ordering::Acquire);
        if orig != 0 {
            let proc_fn: windows::Win32::UI::WindowsAndMessaging::WNDPROC =
                Some(std::mem::transmute::<
                    isize,
                    unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT,
                >(orig));
            CallWindowProcW(proc_fn, hwnd, msg, wparam, lparam)
        } else {
            LRESULT(0)
        }
    }

    pub fn install_control_focus_hook(window: &tauri::WebviewWindow) {
        let Ok(hwnd) = to_hwnd(window) else {
            return;
        };
        let raw = hwnd.0 as isize;
        if CONTROL_HWND.swap(raw, Ordering::AcqRel) == raw
            && CONTROL_ORIG_WNDPROC.load(Ordering::Acquire) != 0
        {
            return;
        }
        unsafe {
            let prev = SetWindowLongPtrW(
                hwnd,
                GWLP_WNDPROC,
                control_wndproc as *const () as usize as isize,
            );
            if prev != 0 {
                CONTROL_ORIG_WNDPROC.store(prev, Ordering::Release);
            }
        }
    }

    pub fn update_last_external_hwnd_for_hook(raw_hwnd: isize) {
        CONTROL_LAST_EXTERNAL_HWND.store(raw_hwnd, Ordering::Release);
    }

    fn to_hwnd(window: &tauri::WebviewWindow) -> Result<HWND, AppError> {
        let raw = window
            .hwnd()
            .map_err(|e| AppError::Internal(format!("Không lấy được HWND cửa sổ: {e}")))?;
        Ok(HWND(raw.0))
    }

    pub fn apply_overlay_mode(
        window: &tauri::WebviewWindow,
        click_through: bool,
    ) -> Result<(), AppError> {
        // Keep tao's internal WindowFlags synchronized so subsequent Window calls do not clobber styles.
        window
            .set_skip_taskbar(true)
            .map_err(|e| AppError::Internal(format!("Không đặt được skip_taskbar: {e}")))?;
        window
            .set_always_on_top(true)
            .map_err(|e| AppError::Internal(format!("Không đặt được always_on_top: {e}")))?;
        window
            .set_focusable(!click_through)
            .map_err(|e| AppError::Internal(format!("Không đặt được focusable: {e}")))?;
        window
            .set_ignore_cursor_events(click_through)
            .map_err(|e| AppError::Internal(format!("Không đặt được click-through: {e}")))?;

        let hwnd = to_hwnd(window)?;
        unsafe {
            let mut ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            ex_style |= WS_EX_TOOLWINDOW.0 as isize;
            ex_style &= !(WS_EX_APPWINDOW.0 as isize);

            if click_through {
                ex_style |= WS_EX_NOACTIVATE.0 as isize;
            } else {
                ex_style &= !(WS_EX_NOACTIVATE.0 as isize);
                ex_style &= !(WS_EX_TRANSPARENT.0 as isize);
            }

            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style);
            if click_through && (ex_style & WS_EX_LAYERED.0 as isize) != 0 {
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            }
            SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            )
            .map_err(|e| AppError::Internal(format!("SetWindowPos thất bại: {e}")))?;
        }

        Ok(())
    }

    pub fn show_without_focus(window: &tauri::WebviewWindow) -> Result<(), AppError> {
        // Ensure tao marks WindowFlags::VISIBLE = true while WS_EX_NOACTIVATE is active,
        // so later set_resizable/set_focusable diffs do not SW_HIDE the window.
        window
            .show()
            .map_err(|e| AppError::Internal(format!("Không hiện được cửa sổ: {e}")))?;

        let hwnd = to_hwnd(window)?;
        unsafe {
            let mut ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            ex_style |= (WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize;
            ex_style &= !(WS_EX_APPWINDOW.0 as isize);
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style);
            if (ex_style & WS_EX_LAYERED.0 as isize) != 0 {
                let _ = SetLayeredWindowAttributes(hwnd, COLORREF(0), 255, LWA_ALPHA);
            }

            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
            SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            )
            .map_err(|e| {
                AppError::Internal(format!("SetWindowPos khi hiện cửa sổ thất bại: {e}"))
            })?;
        }
        Ok(())
    }

    pub fn reassert_topmost(window: &tauri::WebviewWindow) -> Result<(), AppError> {
        let hwnd = to_hwnd(window)?;
        unsafe {
            SetWindowPos(
                hwnd,
                Some(HWND_TOPMOST),
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
            )
            .map_err(|e| AppError::Internal(format!("SetWindowPos topmost thất bại: {e}")))?;
        }
        Ok(())
    }

    pub fn inspect_window_styles(
        window: &tauri::WebviewWindow,
    ) -> Result<OverlayStyleFlags, AppError> {
        let hwnd = to_hwnd(window)?;
        unsafe {
            let ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let is_visible = IsWindowVisible(hwnd).as_bool();
            Ok(OverlayStyleFlags {
                has_topmost: (ex_style & WS_EX_TOPMOST.0 as isize) != 0,
                has_transparent: (ex_style & WS_EX_TRANSPARENT.0 as isize) != 0,
                has_noactivate: (ex_style & WS_EX_NOACTIVATE.0 as isize) != 0,
                has_toolwindow: (ex_style & WS_EX_TOOLWINDOW.0 as isize) != 0,
                is_visible,
            })
        }
    }

    pub fn get_foreground_hwnd_raw() -> isize {
        unsafe { GetForegroundWindow().0 as isize }
    }

    pub fn get_window_hwnd_raw(window: &tauri::WebviewWindow) -> isize {
        window.hwnd().map(|h| h.0 as isize).unwrap_or(0)
    }

    pub fn get_foreground_window_info() -> (isize, String, bool, u32) {
        unsafe {
            let hwnd = GetForegroundWindow();
            let raw = hwnd.0 as isize;
            if raw == 0 {
                return (0, String::new(), false, 0);
            }
            let mut pid: u32 = 0;
            let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let visible = IsWindowVisible(hwnd).as_bool();
            let len = GetWindowTextLengthW(hwnd);
            let title = if len > 0 {
                let mut buf = vec![0u16; (len as usize) + 1];
                let copied = GetWindowTextW(hwnd, &mut buf);
                String::from_utf16_lossy(&buf[..copied as usize])
                    .trim()
                    .to_string()
            } else {
                String::new()
            };
            (raw, title, visible, pid)
        }
    }

    pub fn is_valid_visible_window(raw_hwnd: isize) -> bool {
        if raw_hwnd == 0 {
            return false;
        }
        let hwnd = HWND(raw_hwnd as *mut core::ffi::c_void);
        unsafe { IsWindow(Some(hwnd)).as_bool() && IsWindowVisible(hwnd).as_bool() }
    }

    pub fn set_window_focus_lock(
        window: &tauri::WebviewWindow,
        locked: bool,
    ) -> Result<(), AppError> {
        install_control_focus_hook(window);
        CONTROL_FOCUS_LOCKED.store(locked, Ordering::Release);

        window
            .set_focusable(!locked)
            .map_err(|e| AppError::Internal(format!("Không đặt được focusable: {e}")))?;

        let hwnd = to_hwnd(window)?;
        unsafe {
            let mut ex_style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            if locked {
                ex_style |= WS_EX_NOACTIVATE.0 as isize;
            } else {
                ex_style &= !(WS_EX_NOACTIVATE.0 as isize);
            }
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ex_style);
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            )
            .map_err(|e| AppError::Internal(format!("SetWindowPos focus lock thất bại: {e}")))?;
        }
        Ok(())
    }

    pub fn find_next_visible_external_window(after_hwnd: isize, own_pid: u32) -> (isize, String) {
        if after_hwnd == 0 {
            return (0, String::new());
        }
        unsafe {
            let mut cur = HWND(after_hwnd as *mut core::ffi::c_void);
            for _ in 0..256 {
                let Ok(next) = GetWindow(cur, GW_HWNDNEXT) else {
                    break;
                };
                if next.0.is_null() {
                    break;
                }
                cur = next;
                if !IsWindowVisible(cur).as_bool() || IsIconic(cur).as_bool() {
                    continue;
                }
                let ex_style = GetWindowLongPtrW(cur, GWL_EXSTYLE);
                if (ex_style & WS_EX_TOOLWINDOW.0 as isize) != 0 {
                    continue;
                }
                let mut pid: u32 = 0;
                let _ = GetWindowThreadProcessId(cur, Some(&mut pid));
                if pid == own_pid {
                    continue;
                }
                let len = GetWindowTextLengthW(cur);
                if len <= 0 {
                    continue;
                }
                let mut buf = vec![0u16; (len as usize) + 1];
                let copied = GetWindowTextW(cur, &mut buf);
                let title = String::from_utf16_lossy(&buf[..copied as usize])
                    .trim()
                    .to_string();
                if matches!(
                    title.as_str(),
                    "" | "Program Manager"
                        | "Task Switching"
                        | "Windows Shell Experience Host"
                        | "Default IME"
                        | "MSCTFIME UI"
                ) {
                    continue;
                }
                return (cur.0 as isize, title);
            }
        }
        (0, String::new())
    }

    pub fn activate_window_raw(raw_hwnd: isize) -> bool {
        if !is_valid_visible_window(raw_hwnd) {
            return false;
        }
        let hwnd = HWND(raw_hwnd as *mut core::ffi::c_void);
        unsafe { SetForegroundWindow(hwnd).as_bool() }
    }

    pub fn activate_webview_window(window: &tauri::WebviewWindow) -> Result<(), AppError> {
        let _ = window.set_focus();
        if let Ok(hwnd) = to_hwnd(window) {
            unsafe {
                let _ = SetForegroundWindow(hwnd);
            }
        }
        Ok(())
    }
}

#[cfg(not(target_os = "windows"))]
mod win32 {
    use super::OverlayStyleFlags;
    use crate::error::AppError;

    pub fn install_control_focus_hook(_window: &tauri::WebviewWindow) {}

    pub fn update_last_external_hwnd_for_hook(_raw_hwnd: isize) {}

    pub fn find_next_visible_external_window(_after_hwnd: isize, _own_pid: u32) -> (isize, String) {
        (0, String::new())
    }

    pub fn apply_overlay_mode(
        window: &tauri::WebviewWindow,
        click_through: bool,
    ) -> Result<(), AppError> {
        window
            .set_ignore_cursor_events(click_through)
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub fn show_without_focus(window: &tauri::WebviewWindow) -> Result<(), AppError> {
        window.show().map_err(|e| AppError::Internal(e.to_string()))
    }

    pub fn reassert_topmost(window: &tauri::WebviewWindow) -> Result<(), AppError> {
        window
            .set_always_on_top(true)
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub fn inspect_window_styles(
        window: &tauri::WebviewWindow,
    ) -> Result<OverlayStyleFlags, AppError> {
        let is_visible = window
            .is_visible()
            .map_err(|e| AppError::Internal(e.to_string()))?;
        Ok(OverlayStyleFlags {
            has_topmost: true,
            has_transparent: false,
            has_noactivate: false,
            has_toolwindow: false,
            is_visible,
        })
    }

    pub fn get_foreground_hwnd_raw() -> isize {
        0
    }

    pub fn get_window_hwnd_raw(_window: &tauri::WebviewWindow) -> isize {
        0
    }

    pub fn get_foreground_window_info() -> (isize, String, bool, u32) {
        (0, String::new(), false, 0)
    }

    pub fn is_valid_visible_window(_raw_hwnd: isize) -> bool {
        false
    }

    pub fn set_window_focus_lock(
        window: &tauri::WebviewWindow,
        locked: bool,
    ) -> Result<(), AppError> {
        window
            .set_focusable(!locked)
            .map_err(|e| AppError::Internal(e.to_string()))
    }

    pub fn activate_window_raw(_raw_hwnd: isize) -> bool {
        false
    }

    pub fn activate_webview_window(window: &tauri::WebviewWindow) -> Result<(), AppError> {
        window
            .set_focus()
            .map_err(|e| AppError::Internal(e.to_string()))
    }
}

pub use win32::{
    activate_webview_window, activate_window_raw, apply_overlay_mode,
    find_next_visible_external_window, get_foreground_hwnd_raw, get_foreground_window_info,
    get_window_hwnd_raw, inspect_window_styles, install_control_focus_hook,
    is_valid_visible_window, reassert_topmost, set_window_focus_lock, show_without_focus,
    update_last_external_hwnd_for_hook,
};

pub fn is_windows_native_supported() -> bool {
    cfg!(target_os = "windows")
}
