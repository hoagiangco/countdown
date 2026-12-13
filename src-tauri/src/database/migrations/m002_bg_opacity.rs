use rusqlite::Connection;

use crate::error::AppError;

pub fn apply(conn: &Connection) -> Result<(), AppError> {
    let has_column: bool = {
        let mut stmt = conn.prepare("PRAGMA table_info(clocks)")?;
        let mut rows = stmt.query([])?;
        let mut found = false;
        while let Some(row) = rows.next()? {
            let name: String = row.get(1)?;
            if name == "bg_opacity" {
                found = true;
                break;
            }
        }
        found
    };

    if !has_column {
        conn.execute_batch(
            "
            ALTER TABLE clocks ADD COLUMN bg_opacity INTEGER NOT NULL DEFAULT 75 CHECK (bg_opacity BETWEEN 0 AND 100);
            ",
        )?;
    }

    conn.execute(
        "INSERT OR IGNORE INTO schema_version (version) VALUES (2)",
        [],
    )?;

    Ok(())
}
