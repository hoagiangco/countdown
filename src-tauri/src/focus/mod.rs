use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::{Emitter, Manager};

use crate::error::AppError;
use crate::overlay::windows_native;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct FocusStatus {
    pub locked: bool,
    pub is_control_focused: bool,
    pub target_title: String,
    pub last_external_title: String,
    pub can_restore_external: bool,
}

#[derive(Debug, Clone)]
struct ActiveOverlayEdit {
    clock_id: String,
    clock_hwnd: isize,
    pre_edit_hwnd: isize,
    has_been_focused: bool,
}

#[derive(Debug, Default)]
struct FocusInner {
    control_hwnd: isize,
    locked: bool,
    last_external_hwnd: isize,
    last_external_title: String,
    active_edit: Option<ActiveOverlayEdit>,
    last_emitted: Option<FocusStatus>,
}

#[derive(Debug, Default)]
pub struct FocusManager {
    inner: Mutex<FocusInner>,
}

fn is_ignored_shell_title(title: &str) -> bool {
    matches!(
        title,
        "" | "Program Manager"
            | "Task Switching"
            | "Windows Shell Experience Host"
            | "Default IME"
            | "MSCTFIME UI"
    )
}

fn build_snapshot(inner: &mut FocusInner) -> FocusStatus {
    let current_pid = std::process::id();
    let (fg_hwnd, fg_title, fg_visible, fg_pid) = windows_native::get_foreground_window_info();
    let is_control_focused = inner.control_hwnd != 0 && fg_hwnd == inner.control_hwnd;
    let is_own_process = fg_hwnd != 0 && fg_pid == current_pid;

    if !is_control_focused
        && !is_own_process
        && fg_hwnd != 0
        && fg_visible
        && !is_ignored_shell_title(&fg_title)
    {
        inner.last_external_hwnd = fg_hwnd;
        inner.last_external_title = fg_title.clone();
        windows_native::update_last_external_hwnd_for_hook(fg_hwnd);
    }

    if inner.last_external_hwnd != 0
        && !windows_native::is_valid_visible_window(inner.last_external_hwnd)
    {
        inner.last_external_hwnd = 0;
        inner.last_external_title.clear();
        windows_native::update_last_external_hwnd_for_hook(0);
    }

    let target_title = if is_control_focused {
        "Bảng điều khiển".to_string()
    } else if is_own_process {
        "Đang kéo vị trí đồng hồ".to_string()
    } else if !fg_title.is_empty() {
        fg_title
    } else if fg_hwnd != 0 {
        "Cửa sổ khác".to_string()
    } else {
        "Không xác định".to_string()
    };

    FocusStatus {
        locked: inner.locked,
        is_control_focused: is_control_focused || is_own_process,
        target_title,
        last_external_title: inner.last_external_title.clone(),
        can_restore_external: inner.last_external_hwnd != 0,
    }
}

impl FocusManager {
    fn lock_inner(&self) -> Result<std::sync::MutexGuard<'_, FocusInner>, AppError> {
        self.inner
            .lock()
            .map_err(|_| AppError::Internal("FocusManager mutex lỗi".to_string()))
    }

    pub fn set_control_hwnd(&self, hwnd: isize) {
        if let Ok(mut guard) = self.lock_inner() {
            guard.control_hwnd = hwnd;
            if guard.last_external_hwnd == 0 && hwnd != 0 {
                let (ext_hwnd, ext_title) =
                    windows_native::find_next_visible_external_window(hwnd, std::process::id());
                if ext_hwnd != 0 {
                    guard.last_external_hwnd = ext_hwnd;
                    guard.last_external_title = ext_title;
                    windows_native::update_last_external_hwnd_for_hook(ext_hwnd);
                }
            }
        }
    }

    pub fn refresh_and_emit(&self, app: &tauri::AppHandle) -> Result<FocusStatus, AppError> {
        let (status, should_emit) = {
            let mut guard = self.lock_inner()?;
            let status = build_snapshot(&mut guard);
            let changed = guard.last_emitted.as_ref() != Some(&status);
            if changed {
                guard.last_emitted = Some(status.clone());
            }
            (status, changed)
        };

        if should_emit {
            let _ = app.emit("focus:changed", &status);
            if !status.is_control_focused {
                let app_for_topmost = app.clone();
                let _ = app.run_on_main_thread(move || {
                    let overlay_mgr =
                        app_for_topmost.state::<crate::overlay::manager::OverlayManager>();
                    let _ = overlay_mgr.reassert_all_topmost(&app_for_topmost);
                });
            }
        }
        Ok(status)
    }

    pub fn get_status(&self) -> Result<FocusStatus, AppError> {
        let mut guard = self.lock_inner()?;
        let status = build_snapshot(&mut guard);
        guard.last_emitted = Some(status.clone());
        Ok(status)
    }

    pub fn set_focus_lock(
        &self,
        app: &tauri::AppHandle,
        locked: bool,
    ) -> Result<FocusStatus, AppError> {
        let control = app
            .get_webview_window("control")
            .ok_or_else(|| AppError::Internal("Không tìm thấy cửa sổ điều khiển".to_string()))?;

        let control_hwnd = windows_native::get_window_hwnd_raw(&control);
        windows_native::set_window_focus_lock(&control, locked)?;

        let restore_target = {
            let mut guard = self.lock_inner()?;
            if control_hwnd != 0 {
                guard.control_hwnd = control_hwnd;
            }
            guard.locked = locked;
            if locked {
                if guard.last_external_hwnd == 0 && control_hwnd != 0 {
                    let (ext_hwnd, ext_title) = windows_native::find_next_visible_external_window(
                        control_hwnd,
                        std::process::id(),
                    );
                    if ext_hwnd != 0 {
                        guard.last_external_hwnd = ext_hwnd;
                        guard.last_external_title = ext_title;
                        windows_native::update_last_external_hwnd_for_hook(ext_hwnd);
                    }
                }
                if guard.last_external_hwnd != 0 {
                    Some(guard.last_external_hwnd)
                } else {
                    None
                }
            } else {
                None
            }
        };

        if locked {
            if let Some(target_hwnd) = restore_target {
                let _ = windows_native::activate_window_raw(target_hwnd);
            }
        } else {
            let _ = windows_native::activate_webview_window(&control);
        }

        self.refresh_and_emit(app)
    }

    pub fn restore_external_focus(&self, app: &tauri::AppHandle) -> Result<FocusStatus, AppError> {
        let target_hwnd = {
            let guard = self.lock_inner()?;
            guard.last_external_hwnd
        };

        if target_hwnd == 0 || !windows_native::is_valid_visible_window(target_hwnd) {
            return Err(AppError::Internal(
                "Chưa có cửa sổ bên ngoài nào để trả focus. Hãy bấm vào PowerPoint 1 lần."
                    .to_string(),
            ));
        }

        let _ = windows_native::activate_window_raw(target_hwnd);
        self.refresh_and_emit(app)
    }

    pub fn begin_overlay_edit(&self, app: &tauri::AppHandle, clock_id: &str, clock_hwnd: isize) {
        let (fg_hwnd, fg_title, fg_visible, fg_pid) = windows_native::get_foreground_window_info();
        let current_pid = std::process::id();

        if let Ok(mut guard) = self.lock_inner() {
            let pre_edit_hwnd = if guard.locked {
                if guard.last_external_hwnd != 0
                    && windows_native::is_valid_visible_window(guard.last_external_hwnd)
                {
                    guard.last_external_hwnd
                } else if guard.control_hwnd != 0 {
                    let (ext_hwnd, ext_title) = windows_native::find_next_visible_external_window(
                        guard.control_hwnd,
                        current_pid,
                    );
                    if ext_hwnd != 0 {
                        guard.last_external_hwnd = ext_hwnd;
                        guard.last_external_title = ext_title;
                        windows_native::update_last_external_hwnd_for_hook(ext_hwnd);
                    }
                    ext_hwnd
                } else {
                    0
                }
            } else if fg_hwnd != 0
                && fg_hwnd != clock_hwnd
                && fg_visible
                && (fg_pid != current_pid || fg_hwnd == guard.control_hwnd)
                && !is_ignored_shell_title(&fg_title)
            {
                fg_hwnd
            } else {
                guard.control_hwnd
            };

            guard.active_edit = Some(ActiveOverlayEdit {
                clock_id: clock_id.to_string(),
                clock_hwnd,
                pre_edit_hwnd,
                has_been_focused: fg_hwnd == clock_hwnd,
            });
        }

        let _ = self.refresh_and_emit(app);
    }

    pub fn clear_overlay_edit(&self, clock_id: &str) -> Option<isize> {
        let Ok(mut guard) = self.lock_inner() else {
            return None;
        };
        if let Some(ref edit) = guard.active_edit {
            if edit.clock_id == clock_id {
                let pre = edit.pre_edit_hwnd;
                guard.active_edit = None;
                return Some(pre);
            }
        }
        None
    }

    pub fn take_unfocused_overlay_edit(&self) -> Option<String> {
        let (fg_hwnd, _, _, _) = windows_native::get_foreground_window_info();
        let Ok(mut guard) = self.lock_inner() else {
            return None;
        };
        let edit = guard.active_edit.as_mut()?;
        if edit.clock_hwnd == 0 {
            return None;
        }
        if fg_hwnd == edit.clock_hwnd {
            edit.has_been_focused = true;
            return None;
        }
        if edit.has_been_focused {
            return Some(edit.clock_id.clone());
        }
        None
    }

    /// Restores keyboard focus after finishing overlay drag-position mode.
    pub fn on_overlay_edit_finished(&self, app: &tauri::AppHandle, pre_edit_hwnd: Option<isize>) {
        let (locked, control_hwnd, last_ext) = match self.lock_inner() {
            Ok(guard) => (guard.locked, guard.control_hwnd, guard.last_external_hwnd),
            Err(_) => return,
        };

        let (fg_hwnd, fg_title, fg_visible, fg_pid) = windows_native::get_foreground_window_info();
        let current_pid = std::process::id();
        let fg_is_valid_external = fg_hwnd != 0
            && fg_pid != current_pid
            && fg_visible
            && !is_ignored_shell_title(&fg_title);

        if locked {
            if !fg_is_valid_external {
                let mut target_hwnd = pre_edit_hwnd
                    .filter(|&h| h != 0 && windows_native::is_valid_visible_window(h))
                    .unwrap_or(last_ext);
                if (target_hwnd == 0 || !windows_native::is_valid_visible_window(target_hwnd))
                    && control_hwnd != 0
                {
                    let (ext_hwnd, ext_title) = windows_native::find_next_visible_external_window(
                        control_hwnd,
                        current_pid,
                    );
                    if ext_hwnd != 0 {
                        target_hwnd = ext_hwnd;
                        if let Ok(mut guard) = self.lock_inner() {
                            guard.last_external_hwnd = ext_hwnd;
                            guard.last_external_title = ext_title;
                            windows_native::update_last_external_hwnd_for_hook(ext_hwnd);
                        }
                    }
                }
                if target_hwnd != 0 {
                    let _ = windows_native::activate_window_raw(target_hwnd);
                }
            }
        } else if !fg_is_valid_external {
            let target_hwnd = pre_edit_hwnd
                .filter(|&h| h != 0 && windows_native::is_valid_visible_window(h))
                .unwrap_or(control_hwnd);
            if target_hwnd != 0 && target_hwnd == control_hwnd {
                if let Some(control) = app.get_webview_window("control") {
                    let _ = windows_native::activate_webview_window(&control);
                }
            } else if target_hwnd != 0 {
                let _ = windows_native::activate_window_raw(target_hwnd);
            }
        }

        let _ = self.refresh_and_emit(app);
    }
}

pub fn start_focus_watcher(app: tauri::AppHandle) {
    std::thread::Builder::new()
        .name("focus-watcher".to_string())
        .spawn(move || loop {
            std::thread::sleep(Duration::from_millis(120));
            let mgr = app.state::<FocusManager>();
            let _ = mgr.refresh_and_emit(&app);
            if let Some(clock_id) = mgr.take_unfocused_overlay_edit() {
                let app_for_finish = app.clone();
                tauri::async_runtime::spawn(async move {
                    let _ = crate::commands::finish_overlay_position_edit(app_for_finish, clock_id)
                        .await;
                });
            }
        })
        .ok();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ignored_shell_titles() {
        assert!(is_ignored_shell_title(""));
        assert!(is_ignored_shell_title("Program Manager"));
        assert!(!is_ignored_shell_title("PowerPoint Slide Show - [Deck]"));
    }
}
