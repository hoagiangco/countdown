use serde::Serialize;
use thiserror::Error;

/// Structured business and infrastructure errors returned by Tauri commands.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Lỗi cơ sở dữ liệu: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("Không tìm thấy đồng hồ: {0}")]
    ClockNotFound(String),

    #[error("Thao tác không hợp lệ: {0}")]
    InvalidTransition(String),

    #[error("Đã đạt tối đa 4 đồng hồ")]
    MaxClocksReached,

    #[error("{0}")]
    HotkeyConflict(String),

    #[error("{0}")]
    InvalidHotkey(String),

    #[error("Lỗi hệ thống: {0}")]
    Internal(String),
}

#[derive(Debug, Serialize)]
struct SerializedError {
    code: &'static str,
    message: String,
}

impl AppError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Database(_) => "DATABASE_ERROR",
            Self::ClockNotFound(_) => "CLOCK_NOT_FOUND",
            Self::InvalidTransition(_) => "INVALID_TRANSITION",
            Self::MaxClocksReached => "MAX_CLOCKS_REACHED",
            Self::HotkeyConflict(_) => "HOTKEY_CONFLICT",
            Self::InvalidHotkey(_) => "INVALID_HOTKEY",
            Self::Internal(_) => "INTERNAL_ERROR",
        }
    }
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        SerializedError {
            code: self.code(),
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}
