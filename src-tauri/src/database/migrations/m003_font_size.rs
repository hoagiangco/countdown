use rusqlite::Connection;

use crate::error::AppError;

pub fn apply(conn: &Connection) -> Result<(), AppError> {
    let has_column: bool = {
        let mut stmt = conn.prepare("PRAGMA table_info(clocks)")?;
        let mut rows = stmt.query([])?;
        let mut found = false;
        while let Some(row) = rows.next()? {
            let name: String = row.get(1)?;
            if name == "font_size" {
                found = true;
                break;
            }
        }
        found
    };

    if !has_column {
        conn.execute_batch(
            "
            ALTER TABLE clocks ADD COLUMN font_size INTEGER NOT NULL DEFAULT 0 CHECK (font_size BETWEEN 0 AND 300);
            ",
        )?;
    }

    conn.execute(
        "INSERT OR IGNORE INTO schema_version (version) VALUES (3)",
        [],
    )?;

    Ok(())
}
