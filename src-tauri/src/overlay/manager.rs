use std::collections::HashMap;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder};

use crate::clock::manager::MAX_CLOCKS;
use crate::clock::state::ClockConfig;
use crate::display::{self, DisplayInfo};
use crate::error::AppError;
use crate::overlay::windows_native::{self, OverlayStyleFlags};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayBounds {
    pub id: String,
    pub monitor_id: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OverlayDiagnostic {
    pub id: String,
    pub edit_mode: bool,
    pub disconnected: bool,
    pub bounds: OverlayBounds,
    pub flags: OverlayStyleFlags,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditModeEvent {
    pub id: String,
    pub enabled: bool,
}

#[derive(Debug, Clone)]
struct OverlayRuntimeState {
    edit_mode: bool,
    disconnected: bool,
    bounds: OverlayBounds,
}

/// Manages active overlay windows and their Win32 non-activating/click-through modes.
#[derive(Debug, Default)]
pub struct OverlayManager {
    states: Mutex<HashMap<String, OverlayRuntimeState>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MonitorRect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl From<&DisplayInfo> for MonitorRect {
    fn from(info: &DisplayInfo) -> Self {
        Self {
            x: info.x,
            y: info.y,
            width: info.width,
            height: info.height,
        }
    }
}

/// Clamps overlay coordinates (relative to the target monitor) so the overlay remains visible inside the monitor.
pub fn clamp_to_monitor(
    rel_x: i32,
    rel_y: i32,
    width: u32,
    height: u32,
    monitor: MonitorRect,
) -> (i32, i32) {
    let max_x = (monitor.width as i32 - width as i32).max(0);
    let max_y = (monitor.height as i32 - height as i32).max(0);
    (rel_x.clamp(0, max_x), rel_y.clamp(0, max_y))
}

/// Converts global physical coordinates of a window into coordinates relative to a target monitor.
pub fn compute_relative_bounds(
    global_x: i32,
    global_y: i32,
    width: u32,
    height: u32,
    monitor: MonitorRect,
) -> (i32, i32, u32, u32) {
    (
        global_x - monitor.x,
        global_y - monitor.y,
        width.max(80),
        height.max(60),
    )
}

/// Resolves target monitor by stable `monitor_id`.
/// Never silently relocates a named disconnected monitor to another display (OVERLAY_SPEC §5).
pub fn find_monitor_by_id<'a>(
    displays: &'a [DisplayInfo],
    monitor_id: &str,
) -> Option<&'a DisplayInfo> {
    if monitor_id.is_empty() {
        displays
            .iter()
            .find(|d| !d.is_primary)
            .or_else(|| displays.first())
    } else {
        displays.iter().find(|d| d.id == monitor_id)
    }
}

fn find_monitor_for_point(
    displays: &[DisplayInfo],
    global_x: i32,
    global_y: i32,
    width: u32,
    height: u32,
) -> Option<DisplayInfo> {
    let center_x = global_x + (width as i32 / 2);
    let center_y = global_y + (height as i32 / 2);

    for d in displays {
        let right = d.x + d.width as i32;
        let bottom = d.y + d.height as i32;
        if center_x >= d.x && center_x < right && center_y >= d.y && center_y < bottom {
            return Some(d.clone());
        }
    }

    displays.first().cloned()
}

impl OverlayManager {
    fn lock_states(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, HashMap<String, OverlayRuntimeState>>, AppError> {
        self.states
            .lock()
            .map_err(|_| AppError::Internal("OverlayManager mutex lỗi".to_string()))
    }

    /// Synchronizes an overlay window with its `ClockConfig`.
    /// Returns `Ok(true)` if visible on target monitor, `Ok(false)` if hidden or target monitor disconnected.
    pub fn sync_clock(
        &self,
        app: &tauri::AppHandle,
        config: &ClockConfig,
    ) -> Result<bool, AppError> {
        if !config.id.starts_with("clock-") {
            return Err(AppError::Internal(format!(
                "ID đồng hồ nổi phải bắt đầu bằng 'clock-': {}",
                config.id
            )));
        }

        let displays = display::list_displays(app)?;
        let target_monitor = find_monitor_by_id(&displays, &config.monitor_id);

        if !config.visible || target_monitor.is_none() {
            let is_disconnected = config.visible && target_monitor.is_none();
            if let Some(window) = app.get_webview_window(&config.id) {
                let _ = window.hide();
            }
            let mut guard = self.lock_states()?;
            if let Some(entry) = guard.get_mut(&config.id) {
                entry.disconnected = is_disconnected;
                if is_disconnected {
                    entry.edit_mode = false;
                }
            }
            return Ok(false);
        }

        let monitor = target_monitor.expect("checked Some above");
        let rect = MonitorRect::from(monitor);
        let safe_w = config.width.max(120);
        let safe_h = config.height.max(64);
        let (clamped_x, clamped_y) = clamp_to_monitor(config.x, config.y, safe_w, safe_h, rect);
        let abs_x = rect.x + clamped_x;
        let abs_y = rect.y + clamped_y;

        let was_editing = {
            let guard = self.lock_states()?;
            if !guard.contains_key(&config.id) && guard.len() >= MAX_CLOCKS {
                return Err(AppError::MaxClocksReached);
            }
            guard.get(&config.id).map(|s| s.edit_mode).unwrap_or(false)
        };

        let window = if let Some(existing) = app.get_webview_window(&config.id) {
            existing
        } else {
            let url = format!("/clock/?id={}", config.id);
            WebviewWindowBuilder::new(app, &config.id, WebviewUrl::App(url.into()))
                .title(format!("Clock Overlay ({})", config.id))
                .transparent(true)
                .decorations(false)
                .always_on_top(true)
                .skip_taskbar(true)
                .shadow(false)
                .focused(false)
                .resizable(false)
                .visible(false)
                .inner_size(safe_w as f64, safe_h as f64)
                .build()
                .map_err(|e| {
                    AppError::Internal(format!("Không tạo được cửa sổ đồng hồ {}: {e}", config.id))
                })?
        };

        window
            .set_size(PhysicalSize::new(safe_w, safe_h))
            .map_err(|e| {
                AppError::Internal(format!("Không đặt được kích thước {}: {e}", config.id))
            })?;
        window
            .set_position(PhysicalPosition::new(abs_x, abs_y))
            .map_err(|e| AppError::Internal(format!("Không đặt được vị trí {}: {e}", config.id)))?;

        windows_native::apply_overlay_mode(&window, !was_editing)?;
        if !was_editing {
            windows_native::show_without_focus(&window)?;
        }

        let bounds = OverlayBounds {
            id: config.id.clone(),
            monitor_id: monitor.id.clone(),
            x: clamped_x,
            y: clamped_y,
            width: safe_w,
            height: safe_h,
        };

        let mut guard = self.lock_states()?;
        guard.insert(
            config.id.clone(),
            OverlayRuntimeState {
                edit_mode: was_editing,
                disconnected: false,
                bounds,
            },
        );

        Ok(true)
    }

    /// Synchronizes all configured clocks; isolates overlay errors so ClockManager is never affected.
    pub fn sync_all(&self, app: &tauri::AppHandle, configs: &[ClockConfig]) {
        for config in configs {
            if let Err(err) = self.sync_clock(app, config) {
                eprintln!(
                    "[Countdown Presenter] Overlay sync error for {}: {err}",
                    config.id
                );
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn spawn_or_show(
        &self,
        app: &tauri::AppHandle,
        id: &str,
        monitor_index: usize,
        x: i32,
        y: i32,
        width: u32,
        height: u32,
    ) -> Result<OverlayBounds, AppError> {
        let displays = display::list_displays(app)?;
        if displays.is_empty() {
            return Err(AppError::Internal(
                "Không phát hiện được màn hình nào trên hệ thống.".to_string(),
            ));
        }

        let resolved_index = monitor_index.min(displays.len() - 1);
        let monitor = &displays[resolved_index];
        let dummy_config = ClockConfig {
            id: id.to_string(),
            slot: 1,
            name: id.to_string(),
            mode: crate::clock::state::ClockMode::Countdown,
            duration_ms: 0,
            allow_overtime: false,
            warning_ms: 0,
            style: crate::clock::state::ClockStyle::Digital,
            monitor_id: monitor.id.clone(),
            x,
            y,
            width,
            height,
            visible: true,
            bg_opacity: 75,
            font_size: 0,
        };

        let _ = self.sync_clock(app, &dummy_config)?;
        let guard = self.lock_states()?;
        guard
            .get(id)
            .map(|s| s.bounds.clone())
            .ok_or_else(|| AppError::ClockNotFound(id.to_string()))
    }

    pub fn close(&self, app: &tauri::AppHandle, id: &str) -> Result<(), AppError> {
        if let Some(window) = app.get_webview_window(id) {
            window
                .close()
                .map_err(|e| AppError::Internal(format!("Không đóng được cửa sổ {id}: {e}")))?;
        }
        let mut guard = self.lock_states()?;
        guard.remove(id);
        Ok(())
    }

    pub fn close_all(&self, app: &tauri::AppHandle) -> Result<(), AppError> {
        let ids: Vec<String> = {
            let guard = self.lock_states()?;
            guard.keys().cloned().collect()
        };

        for id in ids {
            self.close(app, &id)?;
        }
        Ok(())
    }

    pub fn set_edit_mode(
        &self,
        app: &tauri::AppHandle,
        id: &str,
        enabled: bool,
    ) -> Result<OverlayBounds, AppError> {
        let window = app
            .get_webview_window(id)
            .ok_or_else(|| AppError::ClockNotFound(id.to_string()))?;

        window
            .set_resizable(enabled)
            .map_err(|e| AppError::Internal(format!("Không đổi được resizable {id}: {e}")))?;

        windows_native::apply_overlay_mode(&window, !enabled)?;

        let _ = app.emit(
            "clock:edit-mode",
            EditModeEvent {
                id: id.to_string(),
                enabled,
            },
        );

        let outer_pos = window
            .outer_position()
            .map_err(|e| AppError::Internal(format!("Không đọc được vị trí {id}: {e}")))?;
        let outer_size = window
            .outer_size()
            .map_err(|e| AppError::Internal(format!("Không đọc được kích thước {id}: {e}")))?;

        let displays = display::list_displays(app)?;
        let (monitor_id, rel_x, rel_y, w, h) = if let Some(d) = find_monitor_for_point(
            &displays,
            outer_pos.x,
            outer_pos.y,
            outer_size.width,
            outer_size.height,
        ) {
            let rect = MonitorRect::from(&d);
            let (rx, ry, rw, rh) = compute_relative_bounds(
                outer_pos.x,
                outer_pos.y,
                outer_size.width,
                outer_size.height,
                rect,
            );
            (d.id, rx, ry, rw, rh)
        } else {
            (
                String::new(),
                outer_pos.x,
                outer_pos.y,
                outer_size.width,
                outer_size.height,
            )
        };

        let bounds = OverlayBounds {
            id: id.to_string(),
            monitor_id,
            x: rel_x,
            y: rel_y,
            width: w,
            height: h,
        };

        let mut guard = self.lock_states()?;
        if let Some(entry) = guard.get_mut(id) {
            entry.edit_mode = enabled;
            entry.bounds = bounds.clone();
        }

        Ok(bounds)
    }

    pub fn reassert_all_topmost(&self, app: &tauri::AppHandle) -> Result<(), AppError> {
        let ids: Vec<String> = {
            let guard = self.lock_states()?;
            guard.keys().cloned().collect()
        };

        for id in ids {
            if let Some(window) = app.get_webview_window(&id) {
                windows_native::reassert_topmost(&window)?;
            }
        }
        Ok(())
    }

    pub fn diagnostics(&self, app: &tauri::AppHandle) -> Result<Vec<OverlayDiagnostic>, AppError> {
        let entries: Vec<(String, OverlayRuntimeState)> = {
            let guard = self.lock_states()?;
            let mut items: Vec<_> = guard.iter().map(|(k, v)| (k.clone(), v.clone())).collect();
            items.sort_by(|a, b| a.0.cmp(&b.0));
            items
        };

        let mut result = Vec::with_capacity(entries.len());
        for (id, state) in entries {
            if let Some(window) = app.get_webview_window(&id) {
                let flags = windows_native::inspect_window_styles(&window)?;
                result.push(OverlayDiagnostic {
                    id,
                    edit_mode: state.edit_mode,
                    disconnected: state.disconnected,
                    bounds: state.bounds,
                    flags,
                });
            }
        }
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_clamp_to_monitor() {
        let monitor = MonitorRect {
            x: 1920,
            y: 0,
            width: 1920,
            height: 1080,
        };

        assert_eq!(clamp_to_monitor(-50, -10, 320, 140, monitor), (0, 0));
        assert_eq!(clamp_to_monitor(5000, 5000, 320, 140, monitor), (1600, 940));
        assert_eq!(clamp_to_monitor(100, 200, 320, 140, monitor), (100, 200));
    }

    #[test]
    fn test_compute_relative_bounds() {
        let monitor = MonitorRect {
            x: 1920,
            y: 120,
            width: 1920,
            height: 1080,
        };

        let (rx, ry, rw, rh) = compute_relative_bounds(2020, 220, 320, 140, monitor);
        assert_eq!((rx, ry, rw, rh), (100, 100, 320, 140));
    }

    #[test]
    fn test_find_monitor_by_id_does_not_relocate_disconnected() {
        let primary = DisplayInfo {
            id: r"\\.\DISPLAY1".to_string(),
            name: "Primary".to_string(),
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
            is_primary: true,
        };
        let secondary = DisplayInfo {
            id: r"\\.\DISPLAY2".to_string(),
            name: "Secondary".to_string(),
            x: 1920,
            y: 0,
            width: 1366,
            height: 768,
            scale_factor: 1.0,
            is_primary: false,
        };

        // Empty monitor_id defaults to secondary first
        assert_eq!(
            find_monitor_by_id(&[primary.clone(), secondary.clone()], "")
                .unwrap()
                .id,
            r"\\.\DISPLAY2"
        );

        // Missing secondary monitor returns None (never relocates onto primary)
        assert!(find_monitor_by_id(&[primary], r"\\.\DISPLAY2").is_none());
    }
}
