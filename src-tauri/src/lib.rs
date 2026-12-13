pub mod clock;
pub mod commands;
pub mod database;
pub mod display;
pub mod error;
pub mod focus;
pub mod hotkeys;
pub mod overlay;

use std::time::Duration;

use tauri::webview::PageLoadEvent;
use tauri::{Emitter, Manager, PhysicalPosition, WindowEvent};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::clock::manager::ClockManager;
use crate::database::{clock_repo, connection::Database, hotkey_repo};
use crate::focus::FocusManager;
use crate::hotkeys::HotkeyManager;
use crate::overlay::manager::OverlayManager;

#[cfg(debug_assertions)]
fn spawn_prototype_verify_task(app_handle: tauri::AppHandle, app_data_dir: std::path::PathBuf) {
    use std::sync::mpsc;
    use std::time::Duration;

    use serde::Serialize;

    use crate::overlay::manager::OverlayDiagnostic;
    use crate::overlay::windows_native::get_foreground_hwnd_raw;

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct ControlDiagnostic {
        url: String,
        visible: bool,
        pos: (i32, i32),
        size: (u32, u32),
    }

    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct PrototypeReport {
        monitor_count: usize,
        target_monitor_index: usize,
        control: Option<ControlDiagnostic>,
        fg_before: isize,
        fg_after_spawn: isize,
        focus_stolen_on_spawn: bool,
        overlays: Vec<OverlayDiagnostic>,
        edit_mode_on_clock1: Option<OverlayDiagnostic>,
        edit_mode_off_clock1: Option<OverlayDiagnostic>,
        fg_after_edit_toggle: isize,
    }

    fn run_on_main<T, F>(app: &tauri::AppHandle, f: F) -> Result<T, String>
    where
        T: Send + 'static,
        F: FnOnce(&tauri::AppHandle) -> Result<T, String> + Send + 'static,
    {
        let (tx, rx) = mpsc::channel();
        let cloned = app.clone();
        app.run_on_main_thread(move || {
            let _ = tx.send(f(&cloned));
        })
        .map_err(|e| e.to_string())?;
        rx.recv().map_err(|e| e.to_string())?
    }

    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(1200));

        let result: Result<(), String> = (|| {
            let fg_before = get_foreground_hwnd_raw();
            let (monitor_count, target_idx, control_diag) = run_on_main(&app_handle, |h| {
                let monitors = h.available_monitors().map_err(|e| e.to_string())?;
                let primary_name = h
                    .primary_monitor()
                    .ok()
                    .flatten()
                    .and_then(|m| m.name().cloned());

                let target = monitors
                    .iter()
                    .position(|m| m.name().cloned() != primary_name)
                    .unwrap_or(0);

                let control_diag = if let Some(ctrl) = h.get_webview_window("control") {
                    let url = ctrl.url().map(|u| u.to_string()).unwrap_or_default();
                    let visible = ctrl.is_visible().unwrap_or(false);
                    let pos = ctrl.outer_position().map(|p| (p.x, p.y)).unwrap_or((0, 0));
                    let size = ctrl
                        .outer_size()
                        .map(|s| (s.width, s.height))
                        .unwrap_or((0, 0));
                    Some(ControlDiagnostic {
                        url,
                        visible,
                        pos,
                        size,
                    })
                } else {
                    None
                };

                let mgr = h.state::<OverlayManager>();
                let positions = [(40, 40), (390, 40), (40, 210), (390, 210)];
                for (i, (x, y)) in positions.iter().enumerate() {
                    let id = format!("clock-{}", i + 1);
                    mgr.spawn_or_show(h, &id, target, *x, *y, 320, 140)
                        .map_err(|e| e.to_string())?;
                }
                Ok((monitors.len(), target, control_diag))
            })?;

            std::thread::sleep(Duration::from_millis(800));
            let fg_after_spawn = get_foreground_hwnd_raw();

            let overlays = run_on_main(&app_handle, |h| {
                let mgr = h.state::<OverlayManager>();
                mgr.diagnostics(h).map_err(|e| e.to_string())
            })?;

            run_on_main(&app_handle, |h| {
                let mgr = h.state::<OverlayManager>();
                mgr.set_edit_mode(h, "clock-1", true)
                    .map_err(|e| e.to_string())?;
                Ok(())
            })?;
            std::thread::sleep(Duration::from_millis(300));
            let edit_on = run_on_main(&app_handle, |h| {
                let mgr = h.state::<OverlayManager>();
                mgr.diagnostics(h).map_err(|e| e.to_string())
            })?
            .into_iter()
            .find(|d| d.id == "clock-1");

            run_on_main(&app_handle, |h| {
                let mgr = h.state::<OverlayManager>();
                mgr.set_edit_mode(h, "clock-1", false)
                    .map_err(|e| e.to_string())?;
                Ok(())
            })?;
            std::thread::sleep(Duration::from_millis(300));
            let edit_off = run_on_main(&app_handle, |h| {
                let mgr = h.state::<OverlayManager>();
                mgr.diagnostics(h).map_err(|e| e.to_string())
            })?
            .into_iter()
            .find(|d| d.id == "clock-1");

            let fg_after_edit_toggle = get_foreground_hwnd_raw();

            let report = PrototypeReport {
                monitor_count,
                target_monitor_index: target_idx,
                control: control_diag,
                fg_before,
                fg_after_spawn,
                focus_stolen_on_spawn: fg_before != 0 && fg_after_spawn != fg_before,
                overlays,
                edit_mode_on_clock1: edit_on,
                edit_mode_off_clock1: edit_off,
                fg_after_edit_toggle,
            };

            let json = serde_json::to_string_pretty(&report).map_err(|e| e.to_string())?;
            std::fs::write(app_data_dir.join("prototype_verify.json"), json)
                .map_err(|e| e.to_string())?;
            Ok(())
        })();

        if let Err(err) = result {
            let _ = std::fs::write(
                app_data_dir.join("prototype_verify_error.txt"),
                format!("prototype_verify failed: {err}"),
            );
        }
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, shortcut, event| {
                    if event.state() == ShortcutState::Pressed {
                        hotkeys::handle_shortcut_pressed(app, *shortcut);
                    }
                })
                .build(),
        )
        .on_page_load(|webview, payload| {
            if matches!(payload.event(), PageLoadEvent::Finished) {
                eprintln!(
                    "[Countdown Presenter] Page loaded: label={} url={}",
                    webview.label(),
                    payload.url()
                );
            }
        })
        .on_window_event(|window, event| {
            if window.label() == "control"
                && matches!(
                    event,
                    WindowEvent::CloseRequested { .. } | WindowEvent::Destroyed
                )
            {
                let app = window.app_handle();
                let _ = app.global_shortcut().unregister_all();
                let overlay_mgr = app.state::<OverlayManager>();
                let _ = overlay_mgr.close_all(app);
                for (label, win) in app.webview_windows() {
                    if label != "control" {
                        let _ = win.close();
                    }
                }
                app.exit(0);
            }
        })
        .setup(|app| {
            let app_data_dir = app
                .path()
                .app_data_dir()
                .map_err(|e| format!("Không xác định được thư mục dữ liệu ứng dụng: {e}"))?;

            let db = Database::open_default(&app_data_dir)
                .map_err(|e| format!("Không thể khởi tạo SQLite: {e}"))?;

            let saved_clocks = db
                .with_conn(clock_repo::list_clocks)
                .map_err(|e| format!("Không thể nạp cấu hình đồng hồ: {e}"))?;
            let saved_hotkeys = db
                .with_conn(hotkey_repo::list_hotkeys)
                .map_err(|e| format!("Không thể nạp cấu hình phím tắt: {e}"))?;

            let clock_manager = ClockManager::new_with_configs(saved_clocks.clone());
            let overlay_manager = OverlayManager::default();
            let hotkey_manager = HotkeyManager::default();
            let focus_manager = FocusManager::default();

            let conflicts = hotkey_manager.register_all(app.handle(), &saved_hotkeys);
            eprintln!(
                "[Countdown Presenter] Hotkeys registered: total={}, conflicts={}",
                saved_hotkeys.len(),
                conflicts.len()
            );
            if !conflicts.is_empty() {
                let _ = app.handle().emit("hotkey:conflict", &conflicts);
            }

            let is_prototype_verify = cfg!(debug_assertions)
                && std::env::args().any(|arg| arg == "--prototype-verify");

            app.manage(db);
            app.manage(clock_manager);
            app.manage(overlay_manager);
            app.manage(hotkey_manager);
            app.manage(focus_manager);

            if !is_prototype_verify {
                let handle = app.handle().clone();
                let clocks_for_startup = saved_clocks;
                let _ = app.handle().run_on_main_thread(move || {
                    let mgr = handle.state::<OverlayManager>();
                    mgr.sync_all(&handle, &clocks_for_startup);
                });
                display::start_display_watcher(app.handle().clone());
            }

            let ticker_handle = app.handle().clone();
            std::thread::Builder::new()
                .name("clock-ticker".to_string())
                .spawn(move || loop {
                    std::thread::sleep(Duration::from_millis(200));
                    let mgr = ticker_handle.state::<ClockManager>();
                    if let Ok(dispatches) = mgr.tick_running() {
                        for item in dispatches {
                            if item.state_changed {
                                let _ = ticker_handle.emit("clock:state-changed", &item.tick);
                            }
                            let _ = ticker_handle.emit("clock:tick", &item.tick);
                        }
                    }
                })
                .map_err(|e| format!("Không thể khởi tạo luồng đếm giờ: {e}"))?;

            if let Some(control) = app.get_webview_window("control") {
                if let Ok(Some(mon)) = app.primary_monitor() {
                    let mon_pos = mon.position();
                    let mon_size = mon.size();
                    let win_size = control.outer_size().unwrap_or(tauri::PhysicalSize {
                        width: 960,
                        height: 680,
                    });
                    let x = mon_pos.x + ((mon_size.width as i32 - win_size.width as i32) / 2).max(0);
                    let y =
                        mon_pos.y + ((mon_size.height as i32 - win_size.height as i32) / 2).max(0);
                    let _ = control.set_position(PhysicalPosition::new(x, y));
                }
                let _ = control.unminimize();
                let _ = control.show();
                let _ = control.set_focus();

                let control_hwnd = crate::overlay::windows_native::get_window_hwnd_raw(&control);
                app.state::<FocusManager>().set_control_hwnd(control_hwnd);
                crate::focus::start_focus_watcher(app.handle().clone());

                let url = control
                    .url()
                    .map(|u| u.to_string())
                    .unwrap_or_else(|_| "<unknown>".to_string());
                let visible = control.is_visible().unwrap_or(false);
                let pos = control
                    .outer_position()
                    .map(|p| (p.x, p.y))
                    .unwrap_or((0, 0));
                let size = control
                    .outer_size()
                    .map(|s| (s.width, s.height))
                    .unwrap_or((0, 0));
                let monitors = app.available_monitors().map(|m| m.len()).unwrap_or(0);

                eprintln!(
                    "[Countdown Presenter] Ready | url={url} | visible={visible} | pos=({},{}) | size=({},{}) | monitors={monitors}",
                    pos.0, pos.1, size.0, size.1
                );
            }

            #[cfg(debug_assertions)]
            if is_prototype_verify {
                spawn_prototype_verify_task(app.handle().clone(), app_data_dir);
            }

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::clock_list,
            commands::clock_get_ticks,
            commands::clock_create,
            commands::clock_update,
            commands::clock_delete,
            commands::clock_edit_position,
            commands::clock_start,
            commands::clock_pause,
            commands::clock_resume,
            commands::clock_reset,
            commands::clock_stop,
            commands::display_list,
            commands::display_status,
            commands::health_check,
            commands::hotkey_list,
            commands::hotkey_update,
            commands::hotkey_reset_defaults,
            commands::overlay_spawn,
            commands::overlay_close,
            commands::overlay_close_all,
            commands::overlay_set_edit_mode,
            commands::overlay_reassert_topmost,
            commands::overlay_diagnostics,
            commands::control_focus_status,
            commands::control_set_focus_lock,
            commands::control_restore_external_focus,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
