use rusqlite::{params, Row};

use crate::clock::state::{ClockConfig, ClockMode, ClockStyle};
use crate::error::AppError;

fn map_clock_row(row: &Row<'_>) -> rusqlite::Result<ClockConfig> {
    let mode_raw: String = row.get(3)?;
    let style_raw: String = row.get(7)?;
    let allow_overtime_int: i64 = row.get(5)?;
    let visible_int: i64 = row.get(13)?;
    let bg_opacity_raw: i64 = row.get(14)?;
    let font_size_raw: i64 = row.get(15)?;

    let mode = ClockMode::from_db(&mode_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            3,
            rusqlite::types::Type::Text,
            format!("Invalid clock mode: {mode_raw}").into(),
        )
    })?;

    let style = ClockStyle::from_db(&style_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            7,
            rusqlite::types::Type::Text,
            format!("Invalid clock style: {style_raw}").into(),
        )
    })?;

    Ok(ClockConfig {
        id: row.get(0)?,
        slot: row.get(1)?,
        name: row.get(2)?,
        mode,
        duration_ms: row.get(4)?,
        allow_overtime: allow_overtime_int != 0,
        warning_ms: row.get(6)?,
        style,
        monitor_id: row.get(8)?,
        x: row.get(9)?,
        y: row.get(10)?,
        width: row.get(11)?,
        height: row.get(12)?,
        visible: visible_int != 0,
        bg_opacity: bg_opacity_raw.clamp(0, 100) as u8,
        font_size: font_size_raw.clamp(0, 300) as u16,
    })
}

pub fn list_clocks(conn: &rusqlite::Connection) -> Result<Vec<ClockConfig>, AppError> {
    let mut stmt = conn.prepare(
        "SELECT id, slot, name, mode, duration_ms, allow_overtime, warning_ms, style,
                monitor_id, x, y, width, height, visible, bg_opacity, font_size
         FROM clocks
         ORDER BY slot ASC",
    )?;

    let rows = stmt.query_map([], map_clock_row)?;
    let mut clocks = Vec::new();
    for row in rows {
        clocks.push(row?);
    }
    Ok(clocks)
}

pub fn insert_clock(conn: &rusqlite::Connection, clock: &ClockConfig) -> Result<(), AppError> {
    conn.execute(
        "INSERT INTO clocks (
            id, slot, name, mode, duration_ms, allow_overtime, warning_ms, style,
            monitor_id, x, y, width, height, visible, bg_opacity, font_size
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
        params![
            clock.id,
            clock.slot,
            clock.name,
            clock.mode.as_str(),
            clock.duration_ms,
            i32::from(clock.allow_overtime),
            clock.warning_ms,
            clock.style.as_str(),
            clock.monitor_id,
            clock.x,
            clock.y,
            clock.width,
            clock.height,
            i32::from(clock.visible),
            i32::from(clock.bg_opacity.min(100)),
            i32::from(if clock.font_size == 0 {
                0
            } else {
                clock.font_size.clamp(16, 300)
            }),
        ],
    )?;
    Ok(())
}

pub fn update_clock(conn: &rusqlite::Connection, clock: &ClockConfig) -> Result<(), AppError> {
    let updated = conn.execute(
        "UPDATE clocks
         SET slot = ?2, name = ?3, mode = ?4, duration_ms = ?5, allow_overtime = ?6,
             warning_ms = ?7, style = ?8, monitor_id = ?9, x = ?10, y = ?11,
             width = ?12, height = ?13, visible = ?14, bg_opacity = ?15, font_size = ?16
         WHERE id = ?1",
        params![
            clock.id,
            clock.slot,
            clock.name,
            clock.mode.as_str(),
            clock.duration_ms,
            i32::from(clock.allow_overtime),
            clock.warning_ms,
            clock.style.as_str(),
            clock.monitor_id,
            clock.x,
            clock.y,
            clock.width,
            clock.height,
            i32::from(clock.visible),
            i32::from(clock.bg_opacity.min(100)),
            i32::from(if clock.font_size == 0 {
                0
            } else {
                clock.font_size.clamp(16, 300)
            }),
        ],
    )?;

    if updated == 0 {
        return Err(AppError::ClockNotFound(clock.id.clone()));
    }
    Ok(())
}

pub fn delete_clock(conn: &rusqlite::Connection, id: &str) -> Result<(), AppError> {
    let deleted = conn.execute("DELETE FROM clocks WHERE id = ?1", params![id])?;
    if deleted == 0 {
        return Err(AppError::ClockNotFound(id.to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::connection::Database;

    fn sample_clock(id: &str, slot: u8) -> ClockConfig {
        ClockConfig {
            id: id.to_string(),
            slot,
            name: "Phiên chính".to_string(),
            mode: ClockMode::Countdown,
            duration_ms: 1_500_000,
            allow_overtime: true,
            warning_ms: 60_000,
            style: ClockStyle::Digital,
            monitor_id: "monitor-1".to_string(),
            x: 100,
            y: 50,
            width: 320,
            height: 140,
            visible: true,
            bg_opacity: 75,
            font_size: 0,
        }
    }

    #[test]
    fn test_clock_repo_crud() {
        let db = Database::open_in_memory().expect("db init");
        db.with_conn(|conn| {
            assert!(list_clocks(conn)?.is_empty());

            let mut clock = sample_clock("clock-1", 1);
            insert_clock(conn, &clock)?;

            let listed = list_clocks(conn)?;
            assert_eq!(listed.len(), 1);
            assert_eq!(listed[0], clock);

            clock.name = "Diễn giả A".to_string();
            clock.style = ClockStyle::Analog;
            clock.allow_overtime = false;
            clock.bg_opacity = 35;
            clock.font_size = 72;
            update_clock(conn, &clock)?;

            let updated = list_clocks(conn)?;
            assert_eq!(updated[0].name, "Diễn giả A");
            assert_eq!(updated[0].style, ClockStyle::Analog);
            assert!(!updated[0].allow_overtime);
            assert_eq!(updated[0].bg_opacity, 35);
            assert_eq!(updated[0].font_size, 72);

            delete_clock(conn, "clock-1")?;
            assert!(list_clocks(conn)?.is_empty());

            Ok(())
        })
        .expect("crud flow should succeed");
    }
}
