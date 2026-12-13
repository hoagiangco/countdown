use std::fs;
use std::path::Path;
use std::sync::Mutex;

use rusqlite::Connection;

use crate::database::migrations;
use crate::error::AppError;

/// Thread-safe SQLite connection wrapper managed by Tauri state.
pub struct Database {
    conn: Mutex<Connection>,
}

impl Database {
    /// Opens or creates `countdown.db` inside `app_data_dir` and runs migrations.
    pub fn open_default(app_data_dir: &Path) -> Result<Self, AppError> {
        fs::create_dir_all(app_data_dir)
            .map_err(|e| AppError::Internal(format!("Không tạo được thư mục dữ liệu: {e}")))?;

        let db_path = app_data_dir.join("countdown.db");
        let conn = Connection::open(db_path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    /// Creates an in-memory database for unit tests.
    pub fn open_in_memory() -> Result<Self, AppError> {
        let conn = Connection::open_in_memory()?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        let db = Self {
            conn: Mutex::new(conn),
        };
        db.migrate()?;
        Ok(db)
    }

    pub fn with_conn<F, T>(&self, f: F) -> Result<T, AppError>
    where
        F: FnOnce(&Connection) -> Result<T, AppError>,
    {
        let guard = self
            .conn
            .lock()
            .map_err(|_| AppError::Internal("Database mutex bị khóa lỗi".to_string()))?;
        f(&guard)
    }

    fn migrate(&self) -> Result<(), AppError> {
        self.with_conn(migrations::run_all)
    }
}
