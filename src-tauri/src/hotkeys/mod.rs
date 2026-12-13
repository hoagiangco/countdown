use std::collections::HashMap;
use std::str::FromStr;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use tauri::{Emitter, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Modifiers, Shortcut};

use crate::clock::manager::ClockManager;
use crate::database::{connection::Database, hotkey_repo};
use crate::error::AppError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HotkeyAction {
    Toggle,
    Reset,
}

impl HotkeyAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Toggle => "toggle",
            Self::Reset => "reset",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "toggle" => Some(Self::Toggle),
            "reset" => Some(Self::Reset),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyConfig {
    pub slot: u8,
    pub action: HotkeyAction,
    pub accelerator: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyConflict {
    pub slot: u8,
    pub action: HotkeyAction,
    pub accelerator: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HotkeyStateResponse {
    pub hotkeys: Vec<HotkeyConfig>,
    pub conflicts: Vec<HotkeyConflict>,
}

/// Validates and parses a shortcut string.
/// Requires Ctrl, Alt, or Win/Super modifier so PowerPoint slide navigation keys cannot be hijacked (KEY-005).
pub fn validate_and_parse_accelerator(raw: &str) -> Result<(String, Shortcut), AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(AppError::InvalidHotkey(
            "Tổ hợp phím tắt không được để trống.".to_string(),
        ));
    }

    let shortcut = Shortcut::from_str(trimmed).map_err(|_| {
        AppError::InvalidHotkey(format!(
            "Tổ hợp phím \"{trimmed}\" không hợp lệ. Hãy chọn tổ hợp như Ctrl+Alt+1."
        ))
    })?;

    let has_safe_modifier = shortcut.mods.contains(Modifiers::CONTROL)
        || shortcut.mods.contains(Modifiers::ALT)
        || shortcut.mods.contains(Modifiers::SUPER);

    if !has_safe_modifier {
        return Err(AppError::InvalidHotkey(
            "Phím tắt phải có Ctrl hoặc Alt để không làm ảnh hưởng các phím chuyển slide PowerPoint."
                .to_string(),
        ));
    }

    Ok((trimmed.to_string(), shortcut))
}

#[derive(Debug, Default)]
struct HotkeyRuntimeState {
    shortcut_to_target: HashMap<Shortcut, (u8, HotkeyAction)>,
    target_to_shortcut: HashMap<(u8, HotkeyAction), Shortcut>,
    conflicts: Vec<HotkeyConflict>,
}

/// Manages OS-level global hotkeys for clock slots 1..4 without stealing focus.
#[derive(Debug, Default)]
pub struct HotkeyManager {
    state: Mutex<HotkeyRuntimeState>,
}

impl HotkeyManager {
    fn lock_state(&self) -> Result<std::sync::MutexGuard<'_, HotkeyRuntimeState>, AppError> {
        self.state
            .lock()
            .map_err(|_| AppError::Internal("HotkeyManager mutex lỗi".to_string()))
    }

    pub fn register_all(
        &self,
        app: &tauri::AppHandle,
        configs: &[HotkeyConfig],
    ) -> Vec<HotkeyConflict> {
        let mut new_s2t = HashMap::new();
        let mut new_t2s = HashMap::new();
        let mut conflicts = Vec::new();
        let gs = app.global_shortcut();

        for cfg in configs {
            match validate_and_parse_accelerator(&cfg.accelerator) {
                Ok((_, shortcut)) => match gs.register(shortcut) {
                    Ok(()) => {
                        new_s2t.insert(shortcut, (cfg.slot, cfg.action));
                        new_t2s.insert((cfg.slot, cfg.action), shortcut);
                    }
                    Err(_) => {
                        conflicts.push(HotkeyConflict {
                            slot: cfg.slot,
                            action: cfg.action,
                            accelerator: cfg.accelerator.clone(),
                            reason: "Phím tắt này đang được ứng dụng khác sử dụng. Hãy chọn tổ hợp khác."
                                .to_string(),
                        });
                    }
                },
                Err(err) => {
                    conflicts.push(HotkeyConflict {
                        slot: cfg.slot,
                        action: cfg.action,
                        accelerator: cfg.accelerator.clone(),
                        reason: err.to_string(),
                    });
                }
            }
        }

        if let Ok(mut guard) = self.lock_state() {
            guard.shortcut_to_target = new_s2t;
            guard.target_to_shortcut = new_t2s;
            guard.conflicts = conflicts.clone();
        }

        conflicts
    }

    pub fn get_state(&self, db: &Database) -> Result<HotkeyStateResponse, AppError> {
        let hotkeys = db.with_conn(hotkey_repo::list_hotkeys)?;
        let conflicts = self.lock_state()?.conflicts.clone();
        Ok(HotkeyStateResponse { hotkeys, conflicts })
    }

    pub fn update_hotkey(
        &self,
        app: &tauri::AppHandle,
        db: &Database,
        slot: u8,
        action: HotkeyAction,
        new_accelerator: &str,
    ) -> Result<HotkeyStateResponse, AppError> {
        if !(1..=4).contains(&slot) {
            return Err(AppError::InvalidHotkey(
                "Vị trí đồng hồ phải từ 1 đến 4.".to_string(),
            ));
        }

        let (canonical, new_shortcut) = validate_and_parse_accelerator(new_accelerator)?;

        let existing_list = db.with_conn(hotkey_repo::list_hotkeys)?;
        if let Some(dup) = existing_list.iter().find(|h| {
            (h.slot != slot || h.action != action)
                && validate_and_parse_accelerator(&h.accelerator)
                    .map(|(_, s)| s == new_shortcut)
                    .unwrap_or(false)
        }) {
            return Err(AppError::HotkeyConflict(format!(
                "Phím tắt này đang được dùng cho đồng hồ #{}. Hãy chọn tổ hợp khác.",
                dup.slot
            )));
        }

        let old_shortcut = {
            let guard = self.lock_state()?;
            guard.target_to_shortcut.get(&(slot, action)).copied()
        };

        // Register new shortcut BEFORE unregistering old one so a failed OS registration
        // never drops the user's working shortcut (KEY-003).
        let gs = app.global_shortcut();
        if old_shortcut != Some(new_shortcut) {
            gs.register(new_shortcut).map_err(|_| {
                AppError::HotkeyConflict(
                    "Phím tắt này đang được ứng dụng khác sử dụng. Hãy chọn tổ hợp khác."
                        .to_string(),
                )
            })?;

            if let Some(prev) = old_shortcut {
                let _ = gs.unregister(prev);
            }
        }

        if let Err(err) =
            db.with_conn(|conn| hotkey_repo::update_hotkey(conn, slot, action, &canonical))
        {
            if old_shortcut != Some(new_shortcut) {
                let _ = gs.unregister(new_shortcut);
                if let Some(prev) = old_shortcut {
                    let _ = gs.register(prev);
                }
            }
            return Err(err);
        }

        let conflicts = {
            let mut guard = self.lock_state()?;
            if let Some(prev) = old_shortcut {
                guard.shortcut_to_target.remove(&prev);
            }
            guard
                .shortcut_to_target
                .insert(new_shortcut, (slot, action));
            guard
                .target_to_shortcut
                .insert((slot, action), new_shortcut);
            guard
                .conflicts
                .retain(|c| !(c.slot == slot && c.action == action));
            guard.conflicts.clone()
        };

        let hotkeys = db.with_conn(hotkey_repo::list_hotkeys)?;
        let _ = app.emit("hotkey:conflict", &conflicts);
        Ok(HotkeyStateResponse { hotkeys, conflicts })
    }

    pub fn reset_defaults(
        &self,
        app: &tauri::AppHandle,
        db: &Database,
    ) -> Result<HotkeyStateResponse, AppError> {
        let _ = app.global_shortcut().unregister_all();
        let hotkeys = db.with_conn(hotkey_repo::reset_default_hotkeys)?;
        let conflicts = self.register_all(app, &hotkeys);
        let _ = app.emit("hotkey:conflict", &conflicts);
        Ok(HotkeyStateResponse { hotkeys, conflicts })
    }

    pub fn target_for(&self, shortcut: &Shortcut) -> Option<(u8, HotkeyAction)> {
        self.lock_state()
            .ok()
            .and_then(|g| g.shortcut_to_target.get(shortcut).copied())
    }
}

/// Dispatches global shortcut key-down events directly to ClockManager without changing window focus.
pub fn handle_shortcut_pressed(app: &tauri::AppHandle, shortcut: Shortcut) {
    let hotkey_mgr = app.state::<HotkeyManager>();
    let Some((slot, action)) = hotkey_mgr.target_for(&shortcut) else {
        return;
    };

    let clock_mgr = app.state::<ClockManager>();
    let res = match action {
        HotkeyAction::Toggle => clock_mgr.toggle_by_slot(slot),
        HotkeyAction::Reset => clock_mgr.reset_by_slot(slot),
    };

    if let Ok(tick) = res {
        let _ = app.emit("clock:state-changed", &tick);
        let _ = app.emit("clock:tick", &tick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::hotkey_repo::DEFAULT_HOTKEYS;

    #[test]
    fn test_default_hotkeys_parse_cleanly() {
        for (_, _, accel) in DEFAULT_HOTKEYS {
            let (canonical, _) = validate_and_parse_accelerator(accel)
                .unwrap_or_else(|e| panic!("default hotkey {accel} should parse: {e}"));
            assert_eq!(canonical, *accel);
        }
    }

    #[test]
    fn test_reject_unmodified_powerpoint_keys() {
        let forbidden = [
            "Space",
            "Enter",
            "Escape",
            "ArrowRight",
            "B",
            "W",
            "PageDown",
        ];
        for key in forbidden {
            let err = validate_and_parse_accelerator(key)
                .expect_err(&format!("unmodified key {key} must be rejected"));
            assert_eq!(err.code(), "INVALID_HOTKEY");
        }
    }
}
