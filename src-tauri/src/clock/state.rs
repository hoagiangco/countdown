use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClockMode {
    Countdown,
    Countup,
}

impl ClockMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Countdown => "countdown",
            Self::Countup => "countup",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "countdown" => Some(Self::Countdown),
            "countup" => Some(Self::Countup),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClockStyle {
    Digital,
    Analog,
}

impl ClockStyle {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Digital => "digital",
            Self::Analog => "analog",
        }
    }

    pub fn from_db(value: &str) -> Option<Self> {
        match value {
            "digital" => Some(Self::Digital),
            "analog" => Some(Self::Analog),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum ClockStatus {
    Idle,
    Running,
    Paused,
    Overtime,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WarningLevel {
    Normal,
    Warning,
    Ended,
    Overtime,
}

pub fn default_bg_opacity() -> u8 {
    75
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClockConfig {
    pub id: String,
    pub slot: u8,
    pub name: String,
    pub mode: ClockMode,
    pub duration_ms: u64,
    pub allow_overtime: bool,
    pub warning_ms: u64,
    pub style: ClockStyle,
    pub monitor_id: String,
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub visible: bool,
    #[serde(default = "default_bg_opacity")]
    pub bg_opacity: u8,
    #[serde(default)]
    pub font_size: u16,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ClockTick {
    pub id: String,
    pub status: ClockStatus,
    pub elapsed_ms: u64,
    pub remaining_ms: u64,
    pub overtime_ms: u64,
    pub level: WarningLevel,
    pub sequence: u64,
}
