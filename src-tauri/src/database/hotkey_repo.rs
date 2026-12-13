use rusqlite::{params, Connection, Row};

use crate::error::AppError;
use crate::hotkeys::{HotkeyAction, HotkeyConfig};

pub const DEFAULT_HOTKEYS: &[(u8, HotkeyAction, &str)] = &[
    (1, HotkeyAction::Toggle, "Ctrl+Alt+1"),
    (1, HotkeyAction::Reset, "Ctrl+Alt+Shift+1"),
    (2, HotkeyAction::Toggle, "Ctrl+Alt+2"),
    (2, HotkeyAction::Reset, "Ctrl+Alt+Shift+2"),
    (3, HotkeyAction::Toggle, "Ctrl+Alt+3"),
    (3, HotkeyAction::Reset, "Ctrl+Alt+Shift+3"),
    (4, HotkeyAction::Toggle, "Ctrl+Alt+4"),
    (4, HotkeyAction::Reset, "Ctrl+Alt+Shift+4"),
];

fn map_hotkey_row(row: &Row<'_>) -> rusqlite::Result<HotkeyConfig> {
    let action_raw: String = row.get(1)?;
    let action = HotkeyAction::from_db(&action_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            1,
            rusqlite::types::Type::Text,
            format!("Invalid hotkey action: {action_raw}").into(),
        )
    })?;

    Ok(HotkeyConfig {
        slot: row.get(0)?,
        action,
        accelerator: row.get(2)?,
    })
}

pub fn list_hotkeys(conn: &Connection) -> Result<Vec<HotkeyConfig>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT slot, action, accelerator
         FROM hotkeys
         ORDER BY slot ASC, CASE action WHEN 'toggle' THEN 0 ELSE 1 END ASC",
    )?;

    let rows = stmt.query_map([], map_hotkey_row)?;
    let mut list = Vec::new();
    for row in rows {
        list.push(row?);
    }
    Ok(list)
}

pub fn update_hotkey(
    conn: &Connection,
    slot: u8,
    action: HotkeyAction,
    accelerator: &str,
) -> Result<(), AppError> {
    let updated = conn.execute(
        "INSERT INTO hotkeys (slot, action, accelerator)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(slot, action) DO UPDATE SET accelerator = excluded.accelerator",
        params![slot, action.as_str(), accelerator],
    )?;

    if updated == 0 {
        return Err(AppError::Internal(
            "Không thể cập nhật phím tắt vào cơ sở dữ liệu.".to_string(),
        ));
    }
    Ok(())
}

pub fn reset_default_hotkeys(conn: &Connection) -> Result<Vec<HotkeyConfig>, AppError> {
    conn.execute("DELETE FROM hotkeys", [])?;
    for (slot, action, accel) in DEFAULT_HOTKEYS {
        conn.execute(
            "INSERT INTO hotkeys (slot, action, accelerator) VALUES (?1, ?2, ?3)",
            params![slot, action.as_str(), accel],
        )?;
    }
    list_hotkeys(conn)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::connection::Database;

    #[test]
    fn test_hotkey_repo_crud_and_reset() {
        let db = Database::open_in_memory().expect("db init");
        db.with_conn(|conn| {
            let initial = list_hotkeys(conn)?;
            assert_eq!(initial.len(), 8);
            assert_eq!(initial[0].slot, 1);
            assert_eq!(initial[0].action, HotkeyAction::Toggle);
            assert_eq!(initial[0].accelerator, "Ctrl+Alt+1");

            update_hotkey(conn, 1, HotkeyAction::Toggle, "Ctrl+Alt+F9")?;
            let after_update = list_hotkeys(conn)?;
            assert_eq!(after_update[0].accelerator, "Ctrl+Alt+F9");

            let reset = reset_default_hotkeys(conn)?;
            assert_eq!(reset.len(), 8);
            assert_eq!(reset[0].accelerator, "Ctrl+Alt+1");
            Ok(())
        })
        .expect("hotkey repo tests should pass");
    }
}
