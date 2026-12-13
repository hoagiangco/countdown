use serde::Serialize;
use tauri::{Emitter, Manager, State};

use crate::clock::manager::{ClockManager, CreateClockInput};
use crate::clock::state::{ClockConfig, ClockTick};
use crate::clock::transitions::ClockAction;
use crate::database::{clock_repo, connection::Database};
use crate::display::{self, DisplayInfo, DisplayStatus};
use crate::error::AppError;
use crate::focus::{FocusManager, FocusStatus};
use crate::hotkeys::{HotkeyAction, HotkeyManager, HotkeyStateResponse};
use crate::overlay::manager::{OverlayBounds, OverlayDiagnostic, OverlayManager};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthStatus {
    pub status: String,
    pub clock_count: usize,
    pub db_ready: bool,
}

async fn on_main_thread<T, F>(app: &tauri::AppHandle, f: F) -> Result<T, AppError>
where
    T: Send + 'static,
    F: FnOnce(&tauri::AppHandle) -> Result<T, AppError> + Send + 'static,
{
    let (tx, rx) = std::sync::mpsc::channel();
    let app_for_closure = app.clone();
    app.run_on_main_thread(move || {
        let res = f(&app_for_closure);
        let _ = tx.send(res);
    })
    .map_err(|e| AppError::Internal(format!("Không chuyển được tác vụ về luồng chính: {e}")))?;

    tauri::async_runtime::spawn_blocking(move || rx.recv())
        .await
        .map_err(|e| AppError::Internal(format!("Lỗi tác vụ nền: {e}")))?
        .map_err(|_| AppError::Internal("Tác vụ trên luồng chính bị hủy".to_string()))?
}

fn emit_clock_tick_and_state(app: &tauri::AppHandle, tick: &ClockTick) {
    let _ = app.emit("clock:state-changed", tick);
    let _ = app.emit("clock:tick", tick);
}

#[tauri::command]
pub fn clock_list(mgr: State<'_, ClockManager>) -> Result<Vec<ClockConfig>, AppError> {
    mgr.list_configs()
}

#[tauri::command]
pub fn clock_get_ticks(mgr: State<'_, ClockManager>) -> Result<Vec<ClockTick>, AppError> {
    mgr.get_all_ticks()
}

#[tauri::command]
pub async fn clock_create(
    app: tauri::AppHandle,
    input: CreateClockInput,
) -> Result<ClockConfig, AppError> {
    let (config, tick) = {
        let mgr = app.state::<ClockManager>();
        mgr.create(input)?
    };

    let db = app.state::<Database>();
    if let Err(err) = db.with_conn(|conn| clock_repo::insert_clock(conn, &config)) {
        let mgr = app.state::<ClockManager>();
        let _ = mgr.delete(&config.id);
        return Err(err);
    }

    let mgr = app.state::<ClockManager>();
    let configs = mgr.list_configs()?;
    let _ = app.emit("clock:config-changed", &configs);
    let _ = app.emit("clock:tick", &tick);

    let cfg_for_overlay = config.clone();
    if let Err(err) = on_main_thread(&app, move |handle| {
        let overlay = handle.state::<OverlayManager>();
        let _ = overlay.sync_clock(handle, &cfg_for_overlay)?;
        Ok(())
    })
    .await
    {
        eprintln!("[Countdown Presenter] Overlay sync on create failed: {err}");
    }

    if let Ok(status) = display::build_display_status(&app, &configs) {
        let _ = app.emit("display:changed", &status);
    }

    Ok(config)
}

#[tauri::command]
pub async fn clock_update(
    app: tauri::AppHandle,
    config: ClockConfig,
) -> Result<ClockConfig, AppError> {
    let (updated, tick) = {
        let mgr = app.state::<ClockManager>();
        mgr.update(config)?
    };

    let db = app.state::<Database>();
    db.with_conn(|conn| clock_repo::update_clock(conn, &updated))?;

    let mgr = app.state::<ClockManager>();
    let configs = mgr.list_configs()?;
    let _ = app.emit("clock:config-changed", &configs);
    let _ = app.emit("clock:tick", &tick);

    let cfg_for_overlay = updated.clone();
    if let Err(err) = on_main_thread(&app, move |handle| {
        let overlay = handle.state::<OverlayManager>();
        let _ = overlay.sync_clock(handle, &cfg_for_overlay)?;
        Ok(())
    })
    .await
    {
        eprintln!("[Countdown Presenter] Overlay sync on update failed: {err}");
    }

    if let Ok(status) = display::build_display_status(&app, &configs) {
        let _ = app.emit("display:changed", &status);
    }

    Ok(updated)
}

#[tauri::command]
pub async fn clock_delete(app: tauri::AppHandle, id: String) -> Result<(), AppError> {
    let removed = {
        let mgr = app.state::<ClockManager>();
        mgr.delete(&id)?
    };

    let db = app.state::<Database>();
    if let Err(err) = db.with_conn(|conn| clock_repo::delete_clock(conn, &id)) {
        let mgr = app.state::<ClockManager>();
        let _ = mgr.restore_config(removed);
        return Err(err);
    }

    let id_for_close = id.clone();
    on_main_thread(&app, move |handle| {
        let overlay = handle.state::<OverlayManager>();
        overlay.close(handle, &id_for_close)
    })
    .await?;

    let mgr = app.state::<ClockManager>();
    if let Ok(configs) = mgr.list_configs() {
        let _ = app.emit("clock:config-changed", &configs);
        if let Ok(status) = display::build_display_status(&app, &configs) {
            let _ = app.emit("display:changed", &status);
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn clock_edit_position(
    app: tauri::AppHandle,
    id: String,
    enabled: bool,
) -> Result<ClockConfig, AppError> {
    if enabled {
        let current = {
            let mgr = app.state::<ClockManager>();
            mgr.list_configs()?
                .into_iter()
                .find(|c| c.id == id)
                .ok_or_else(|| AppError::ClockNotFound(id.clone()))?
        };

        let cfg_for_sync = current.clone();
        let id_for_edit = id.clone();
        on_main_thread(&app, move |handle| {
            let overlay = handle.state::<OverlayManager>();
            let shown = overlay.sync_clock(handle, &cfg_for_sync)?;
            if !shown {
                return Err(AppError::Internal(
                    "Không tìm thấy màn hình đích hoặc đồng hồ đang bị ẩn nên chưa thể kéo thả."
                        .to_string(),
                ));
            }
            let _ = overlay.set_edit_mode(handle, &id_for_edit, true)?;
            if let Some(clock_win) = handle.get_webview_window(&id_for_edit) {
                let clock_hwnd = crate::overlay::windows_native::get_window_hwnd_raw(&clock_win);
                let focus_mgr = handle.state::<FocusManager>();
                focus_mgr.begin_overlay_edit(handle, &id_for_edit, clock_hwnd);
                let _ = crate::overlay::windows_native::activate_webview_window(&clock_win);
                let _ = focus_mgr.refresh_and_emit(handle);
            }
            Ok(())
        })
        .await?;
        return Ok(current);
    }

    finish_overlay_position_edit(app, id).await
}

pub async fn finish_overlay_position_edit(
    app: tauri::AppHandle,
    id: String,
) -> Result<ClockConfig, AppError> {
    let current = {
        let mgr = app.state::<ClockManager>();
        mgr.list_configs()?
            .into_iter()
            .find(|c| c.id == id)
            .ok_or_else(|| AppError::ClockNotFound(id.clone()))?
    };

    let pre_edit_hwnd = app.state::<FocusManager>().clear_overlay_edit(&id);
    let id_for_finish = id.clone();
    let bounds = on_main_thread(&app, move |handle| {
        let mgr = handle.state::<OverlayManager>();
        let bounds = mgr.set_edit_mode(handle, &id_for_finish, false)?;
        let focus_mgr = handle.state::<FocusManager>();
        focus_mgr.on_overlay_edit_finished(handle, pre_edit_hwnd);
        Ok(bounds)
    })
    .await?;

    let mut updated_cfg = current;
    if !bounds.monitor_id.is_empty() {
        updated_cfg.monitor_id = bounds.monitor_id;
    }
    updated_cfg.x = bounds.x;
    updated_cfg.y = bounds.y;
    updated_cfg.width = bounds.width;
    updated_cfg.height = bounds.height;

    let (saved, tick) = {
        let mgr = app.state::<ClockManager>();
        mgr.update(updated_cfg)?
    };
    let db = app.state::<Database>();
    db.with_conn(|conn| clock_repo::update_clock(conn, &saved))?;

    let mgr = app.state::<ClockManager>();
    if let Ok(configs) = mgr.list_configs() {
        let _ = app.emit("clock:config-changed", &configs);
    }
    let _ = app.emit("clock:tick", &tick);

    Ok(saved)
}

#[tauri::command]
pub fn clock_start(
    app: tauri::AppHandle,
    mgr: State<'_, ClockManager>,
    id: String,
) -> Result<ClockTick, AppError> {
    let tick = mgr.dispatch_action(&id, ClockAction::Start)?;
    emit_clock_tick_and_state(&app, &tick);
    Ok(tick)
}

#[tauri::command]
pub fn clock_pause(
    app: tauri::AppHandle,
    mgr: State<'_, ClockManager>,
    id: String,
) -> Result<ClockTick, AppError> {
    let tick = mgr.dispatch_action(&id, ClockAction::Pause)?;
    emit_clock_tick_and_state(&app, &tick);
    Ok(tick)
}

#[tauri::command]
pub fn clock_resume(
    app: tauri::AppHandle,
    mgr: State<'_, ClockManager>,
    id: String,
) -> Result<ClockTick, AppError> {
    let tick = mgr.dispatch_action(&id, ClockAction::Resume)?;
    emit_clock_tick_and_state(&app, &tick);
    Ok(tick)
}

#[tauri::command]
pub fn clock_reset(
    app: tauri::AppHandle,
    mgr: State<'_, ClockManager>,
    id: String,
) -> Result<ClockTick, AppError> {
    let tick = mgr.dispatch_action(&id, ClockAction::Reset)?;
    emit_clock_tick_and_state(&app, &tick);
    Ok(tick)
}

#[tauri::command]
pub fn clock_stop(
    app: tauri::AppHandle,
    mgr: State<'_, ClockManager>,
    id: String,
) -> Result<ClockTick, AppError> {
    let tick = mgr.dispatch_action(&id, ClockAction::Stop)?;
    emit_clock_tick_and_state(&app, &tick);
    Ok(tick)
}

#[tauri::command]
pub fn display_list(app: tauri::AppHandle) -> Result<Vec<DisplayInfo>, AppError> {
    display::list_displays(&app)
}

#[tauri::command]
pub fn display_status(
    app: tauri::AppHandle,
    mgr: State<'_, ClockManager>,
) -> Result<DisplayStatus, AppError> {
    let configs = mgr.list_configs()?;
    display::build_display_status(&app, &configs)
}

#[tauri::command]
pub fn health_check(mgr: State<'_, ClockManager>) -> Result<HealthStatus, AppError> {
    Ok(HealthStatus {
        status: "ok".to_string(),
        clock_count: mgr.count(),
        db_ready: true,
    })
}

#[tauri::command]
pub fn hotkey_list(
    db: State<'_, Database>,
    hotkey_mgr: State<'_, HotkeyManager>,
) -> Result<HotkeyStateResponse, AppError> {
    hotkey_mgr.get_state(&db)
}

#[tauri::command]
pub async fn hotkey_update(
    app: tauri::AppHandle,
    slot: u8,
    action: HotkeyAction,
    accelerator: String,
) -> Result<HotkeyStateResponse, AppError> {
    on_main_thread(&app, move |handle| {
        let db = handle.state::<Database>();
        let hotkey_mgr = handle.state::<HotkeyManager>();
        hotkey_mgr.update_hotkey(handle, &db, slot, action, &accelerator)
    })
    .await
}

#[tauri::command]
pub async fn hotkey_reset_defaults(app: tauri::AppHandle) -> Result<HotkeyStateResponse, AppError> {
    on_main_thread(&app, move |handle| {
        let db = handle.state::<Database>();
        let hotkey_mgr = handle.state::<HotkeyManager>();
        hotkey_mgr.reset_defaults(handle, &db)
    })
    .await
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn overlay_spawn(
    app: tauri::AppHandle,
    id: String,
    monitor_index: usize,
    x: i32,
    y: i32,
    width: u32,
    height: u32,
) -> Result<OverlayBounds, AppError> {
    on_main_thread(&app, move |handle| {
        let mgr = handle.state::<OverlayManager>();
        mgr.spawn_or_show(handle, &id, monitor_index, x, y, width, height)
    })
    .await
}

#[tauri::command]
pub async fn overlay_close(app: tauri::AppHandle, id: String) -> Result<(), AppError> {
    on_main_thread(&app, move |handle| {
        let mgr = handle.state::<OverlayManager>();
        mgr.close(handle, &id)
    })
    .await
}

#[tauri::command]
pub async fn overlay_close_all(app: tauri::AppHandle) -> Result<(), AppError> {
    on_main_thread(&app, move |handle| {
        let mgr = handle.state::<OverlayManager>();
        mgr.close_all(handle)
    })
    .await
}

#[tauri::command]
pub async fn overlay_set_edit_mode(
    app: tauri::AppHandle,
    id: String,
    enabled: bool,
) -> Result<OverlayBounds, AppError> {
    on_main_thread(&app, move |handle| {
        let mgr = handle.state::<OverlayManager>();
        let bounds = mgr.set_edit_mode(handle, &id, enabled)?;
        if !enabled {
            let focus_mgr = handle.state::<FocusManager>();
            let pre_edit = focus_mgr.clear_overlay_edit(&id);
            focus_mgr.on_overlay_edit_finished(handle, pre_edit);
        }
        Ok(bounds)
    })
    .await
}

#[tauri::command]
pub async fn overlay_reassert_topmost(app: tauri::AppHandle) -> Result<(), AppError> {
    on_main_thread(&app, move |handle| {
        let mgr = handle.state::<OverlayManager>();
        mgr.reassert_all_topmost(handle)
    })
    .await
}

#[tauri::command]
pub async fn overlay_diagnostics(
    app: tauri::AppHandle,
) -> Result<Vec<OverlayDiagnostic>, AppError> {
    on_main_thread(&app, move |handle| {
        let mgr = handle.state::<OverlayManager>();
        mgr.diagnostics(handle)
    })
    .await
}

#[tauri::command]
pub fn control_focus_status(focus_mgr: State<'_, FocusManager>) -> Result<FocusStatus, AppError> {
    focus_mgr.get_status()
}

#[tauri::command]
pub async fn control_set_focus_lock(
    app: tauri::AppHandle,
    locked: bool,
) -> Result<FocusStatus, AppError> {
    on_main_thread(&app, move |handle| {
        let mgr = handle.state::<FocusManager>();
        mgr.set_focus_lock(handle, locked)
    })
    .await
}

#[tauri::command]
pub async fn control_restore_external_focus(
    app: tauri::AppHandle,
) -> Result<FocusStatus, AppError> {
    on_main_thread(&app, move |handle| {
        let mgr = handle.state::<FocusManager>();
        mgr.restore_external_focus(handle)
    })
    .await
}
