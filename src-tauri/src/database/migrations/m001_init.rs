use rusqlite::Connection;

use crate::error::AppError;

pub fn apply(conn: &Connection) -> Result<(), AppError> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL DEFAULT (datetime('now'))
        );

        CREATE TABLE IF NOT EXISTS clocks (
            id TEXT PRIMARY KEY,
            slot INTEGER NOT NULL UNIQUE CHECK (slot BETWEEN 1 AND 4),
            name TEXT NOT NULL,
            mode TEXT NOT NULL CHECK (mode IN ('countdown', 'countup')),
            duration_ms INTEGER NOT NULL CHECK (duration_ms >= 0),
            allow_overtime INTEGER NOT NULL CHECK (allow_overtime IN (0, 1)),
            warning_ms INTEGER NOT NULL CHECK (warning_ms >= 0),
            style TEXT NOT NULL CHECK (style IN ('digital', 'analog')),
            monitor_id TEXT NOT NULL,
            x INTEGER NOT NULL,
            y INTEGER NOT NULL,
            width INTEGER NOT NULL CHECK (width > 0),
            height INTEGER NOT NULL CHECK (height > 0),
            visible INTEGER NOT NULL CHECK (visible IN (0, 1))
        );

        CREATE TABLE IF NOT EXISTS hotkeys (
            slot INTEGER NOT NULL CHECK (slot BETWEEN 1 AND 4),
            action TEXT NOT NULL CHECK (action IN ('toggle', 'reset')),
            accelerator TEXT NOT NULL,
            PRIMARY KEY (slot, action)
        );

        CREATE TABLE IF NOT EXISTS app_settings (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        INSERT OR IGNORE INTO hotkeys (slot, action, accelerator) VALUES
            (1, 'toggle', 'Ctrl+Alt+1'),
            (1, 'reset', 'Ctrl+Alt+Shift+1'),
            (2, 'toggle', 'Ctrl+Alt+2'),
            (2, 'reset', 'Ctrl+Alt+Shift+2'),
            (3, 'toggle', 'Ctrl+Alt+3'),
            (3, 'reset', 'Ctrl+Alt+Shift+3'),
            (4, 'toggle', 'Ctrl+Alt+4'),
            (4, 'reset', 'Ctrl+Alt+Shift+4');

        INSERT OR IGNORE INTO schema_version (version) VALUES (1);
        ",
    )?;

    Ok(())
}
