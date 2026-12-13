pub mod m001_init;
pub mod m002_bg_opacity;
pub mod m003_font_size;

use rusqlite::Connection;

use crate::error::AppError;

pub fn run_all(conn: &Connection) -> Result<(), AppError> {
    m001_init::apply(conn)?;
    m002_bg_opacity::apply(conn)?;
    m003_font_size::apply(conn)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::database::connection::Database;

    #[test]
    fn test_migration_001_idempotent() {
        let db = Database::open_in_memory().expect("in-memory db should initialize");
        db.with_conn(|conn| {
            super::run_all(conn)?;
            let version: i64 =
                conn.query_row("SELECT MAX(version) FROM schema_version", [], |row| {
                    row.get(0)
                })?;
            assert_eq!(version, 3);

            let hotkey_count: i64 =
                conn.query_row("SELECT COUNT(*) FROM hotkeys", [], |row| row.get(0))?;
            assert_eq!(hotkey_count, 8);
            Ok(())
        })
        .expect("re-running migrations should remain idempotent");
    }
}
