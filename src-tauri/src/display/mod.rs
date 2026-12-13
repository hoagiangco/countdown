use std::time::Duration;

use serde::Serialize;
use tauri::{Emitter, Manager};

use crate::clock::manager::ClockManager;
use crate::clock::state::ClockConfig;
use crate::error::AppError;
use crate::overlay::manager::OverlayManager;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayInfo {
    pub id: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale_factor: f64,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DisplayStatus {
    pub displays: Vec<DisplayInfo>,
    pub disconnected_clock_ids: Vec<String>,
}

/// Lists all available monitors detected by Tauri with stable OS monitor IDs.
pub fn list_displays(app: &tauri::AppHandle) -> Result<Vec<DisplayInfo>, AppError> {
    let primary_name = app
        .primary_monitor()
        .map_err(|e| AppError::Internal(e.to_string()))?
        .and_then(|m| m.name().cloned());

    let monitors = app
        .available_monitors()
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let displays = monitors
        .into_iter()
        .enumerate()
        .map(|(index, monitor)| {
            let pos = monitor.position();
            let size = monitor.size();
            let raw_name = monitor.name().cloned();
            let id = raw_name
                .clone()
                .unwrap_or_else(|| format!("monitor-{}-{}x{}", index, pos.x, pos.y));
            let name = raw_name.unwrap_or_else(|| format!("Màn hình {}", index + 1));
            let is_primary = primary_name.as_deref() == monitor.name().map(String::as_str);

            DisplayInfo {
                id,
                name,
                x: pos.x,
                y: pos.y,
                width: size.width,
                height: size.height,
                scale_factor: monitor.scale_factor(),
                is_primary,
            }
        })
        .collect();

    Ok(displays)
}

/// Returns IDs of visible clocks whose assigned monitor is no longer connected.
pub fn compute_disconnected_clocks(
    configs: &[ClockConfig],
    displays: &[DisplayInfo],
) -> Vec<String> {
    configs
        .iter()
        .filter(|cfg| cfg.visible)
        .filter(|cfg| {
            if cfg.monitor_id.is_empty() {
                displays.is_empty()
            } else {
                !displays.iter().any(|d| d.id == cfg.monitor_id)
            }
        })
        .map(|cfg| cfg.id.clone())
        .collect()
}

pub fn build_display_status(
    app: &tauri::AppHandle,
    configs: &[ClockConfig],
) -> Result<DisplayStatus, AppError> {
    let displays = list_displays(app)?;
    let disconnected_clock_ids = compute_disconnected_clocks(configs, &displays);
    Ok(DisplayStatus {
        displays,
        disconnected_clock_ids,
    })
}

type DisplaySignature = Vec<(String, i32, i32, u32, u32, bool)>;

fn topology_signature(displays: &[DisplayInfo]) -> DisplaySignature {
    displays
        .iter()
        .map(|d| (d.id.clone(), d.x, d.y, d.width, d.height, d.is_primary))
        .collect()
}

/// Polls monitor topology and automatically hides/restores overlays when displays disconnect or reconnect.
pub fn start_display_watcher(app_handle: tauri::AppHandle) {
    let _ = std::thread::Builder::new()
        .name("display-watcher".to_string())
        .spawn(move || {
            let mut last_sig = list_displays(&app_handle)
                .map(|d| topology_signature(&d))
                .unwrap_or_default();

            loop {
                std::thread::sleep(Duration::from_millis(1500));
                let Ok(current) = list_displays(&app_handle) else {
                    continue;
                };
                let sig = topology_signature(&current);
                if sig == last_sig {
                    continue;
                }
                last_sig = sig;

                let handle_for_main = app_handle.clone();
                let _ = app_handle.run_on_main_thread(move || {
                    let configs = handle_for_main
                        .state::<ClockManager>()
                        .list_configs()
                        .unwrap_or_default();
                    let overlay_mgr = handle_for_main.state::<OverlayManager>();
                    overlay_mgr.sync_all(&handle_for_main, &configs);

                    if let Ok(status) = build_display_status(&handle_for_main, &configs) {
                        let _ = handle_for_main.emit("display:changed", &status);
                    }
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::state::{ClockMode, ClockStyle};

    fn display(id: &str, is_primary: bool) -> DisplayInfo {
        DisplayInfo {
            id: id.to_string(),
            name: id.to_string(),
            x: if is_primary { 0 } else { 1920 },
            y: 0,
            width: 1920,
            height: 1080,
            scale_factor: 1.0,
            is_primary,
        }
    }

    fn clock(id: &str, monitor_id: &str, visible: bool) -> ClockConfig {
        ClockConfig {
            id: id.to_string(),
            slot: 1,
            name: "Test".to_string(),
            mode: ClockMode::Countdown,
            duration_ms: 60_000,
            allow_overtime: true,
            warning_ms: 10_000,
            style: ClockStyle::Digital,
            monitor_id: monitor_id.to_string(),
            x: 40,
            y: 40,
            width: 320,
            height: 140,
            visible,
            bg_opacity: 75,
            font_size: 0,
        }
    }

    #[test]
    fn test_compute_disconnected_clocks_on_unplug_and_reconnect() {
        let primary = display(r"\\.\DISPLAY1", true);
        let secondary = display(r"\\.\DISPLAY2", false);

        let configs = vec![
            clock("clock-1", r"\\.\DISPLAY2", true),
            clock("clock-2", r"\\.\DISPLAY1", true),
            clock("clock-3", r"\\.\DISPLAY2", false),
        ];

        // Both connected -> none disconnected
        assert!(
            compute_disconnected_clocks(&configs, &[primary.clone(), secondary.clone()]).is_empty()
        );

        // Secondary unplugged -> only visible clock-1 is disconnected
        assert_eq!(
            compute_disconnected_clocks(&configs, std::slice::from_ref(&primary)),
            vec!["clock-1".to_string()]
        );

        // Secondary reconnected -> recovered
        assert!(compute_disconnected_clocks(&configs, &[primary, secondary]).is_empty());
    }
}
