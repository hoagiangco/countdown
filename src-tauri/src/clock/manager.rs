use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use serde::Deserialize;

use crate::clock::engine::ClockEngine;
use crate::clock::state::{
    default_bg_opacity, ClockConfig, ClockMode, ClockStatus, ClockStyle, ClockTick,
};
use crate::clock::transitions::ClockAction;
use crate::error::AppError;

pub const MAX_CLOCKS: usize = 4;

pub trait MonotonicClock: Send + Sync {
    fn now_ms(&self) -> u64;
}

#[derive(Debug)]
pub struct SystemMonotonicClock {
    origin: Instant,
}

impl SystemMonotonicClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for SystemMonotonicClock {
    fn default() -> Self {
        Self::new()
    }
}

impl MonotonicClock for SystemMonotonicClock {
    fn now_ms(&self) -> u64 {
        self.origin.elapsed().as_millis() as u64
    }
}

pub fn normalize_font_size(raw: u16) -> u16 {
    if raw == 0 {
        0
    } else {
        raw.clamp(16, 300)
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateClockInput {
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

#[derive(Debug, Clone)]
pub struct TickDispatch {
    pub tick: ClockTick,
    pub state_changed: bool,
}

#[derive(Debug, Default)]
struct ClockManagerInner {
    clocks: HashMap<String, ClockEngine>,
    next_id_counter: u64,
}

/// Thread-safe multi-clock manager (Single Source of Truth for up to 4 clocks).
pub struct ClockManager {
    inner: Mutex<ClockManagerInner>,
    clock: Arc<dyn MonotonicClock>,
}

impl Default for ClockManager {
    fn default() -> Self {
        Self::new_with_configs(Vec::new())
    }
}

impl ClockManager {
    pub fn new_with_configs(configs: Vec<ClockConfig>) -> Self {
        Self::with_clock(configs, Arc::new(SystemMonotonicClock::new()))
    }

    pub fn with_clock(configs: Vec<ClockConfig>, clock: Arc<dyn MonotonicClock>) -> Self {
        let mut map = HashMap::new();
        let mut max_suffix: u64 = 0;

        for config in configs.into_iter().take(MAX_CLOCKS) {
            if let Some(suffix) = config
                .id
                .strip_prefix("clock-")
                .and_then(|s| s.parse::<u64>().ok())
            {
                max_suffix = max_suffix.max(suffix);
            }
            map.insert(config.id.clone(), ClockEngine::new(config));
        }

        Self {
            inner: Mutex::new(ClockManagerInner {
                clocks: map,
                next_id_counter: max_suffix,
            }),
            clock,
        }
    }

    fn lock_inner(&self) -> Result<std::sync::MutexGuard<'_, ClockManagerInner>, AppError> {
        self.inner
            .lock()
            .map_err(|_| AppError::Internal("ClockManager mutex lỗi".to_string()))
    }

    pub fn count(&self) -> usize {
        self.inner.lock().map(|g| g.clocks.len()).unwrap_or(0)
    }

    pub fn list_configs(&self) -> Result<Vec<ClockConfig>, AppError> {
        let guard = self.lock_inner()?;
        let mut list: Vec<ClockConfig> = guard.clocks.values().map(|e| e.config.clone()).collect();
        list.sort_by_key(|c| c.slot);
        Ok(list)
    }

    pub fn get_all_ticks(&self) -> Result<Vec<ClockTick>, AppError> {
        let now_ms = self.clock.now_ms();
        let mut guard = self.lock_inner()?;
        let mut pairs: Vec<(u8, ClockTick)> = guard
            .clocks
            .values_mut()
            .map(|engine| {
                engine.advance(now_ms);
                (engine.config.slot, engine.snapshot(now_ms))
            })
            .collect();
        pairs.sort_by_key(|(slot, _)| *slot);
        Ok(pairs.into_iter().map(|(_, tick)| tick).collect())
    }

    pub fn create(&self, input: CreateClockInput) -> Result<(ClockConfig, ClockTick), AppError> {
        let trimmed_name = input.name.trim().to_string();
        if trimmed_name.is_empty() {
            return Err(AppError::InvalidTransition(
                "Tên đồng hồ không được để trống.".to_string(),
            ));
        }

        let now_ms = self.clock.now_ms();
        let mut guard = self.lock_inner()?;
        if guard.clocks.len() >= MAX_CLOCKS {
            return Err(AppError::MaxClocksReached);
        }

        let used_slots: Vec<u8> = guard.clocks.values().map(|e| e.config.slot).collect();
        let slot = (1..=MAX_CLOCKS as u8)
            .find(|candidate| !used_slots.contains(candidate))
            .ok_or(AppError::MaxClocksReached)?;

        let id = loop {
            guard.next_id_counter = guard.next_id_counter.saturating_add(1);
            let candidate = format!("clock-{}", guard.next_id_counter);
            if !guard.clocks.contains_key(&candidate) {
                break candidate;
            }
        };

        let config = ClockConfig {
            id: id.clone(),
            slot,
            name: trimmed_name,
            mode: input.mode,
            duration_ms: match input.mode {
                ClockMode::Countdown => input.duration_ms,
                ClockMode::Countup => 0,
            },
            allow_overtime: match input.mode {
                ClockMode::Countdown => input.allow_overtime,
                ClockMode::Countup => false,
            },
            warning_ms: input.warning_ms,
            style: input.style,
            monitor_id: input.monitor_id,
            x: input.x,
            y: input.y,
            width: input.width.max(120),
            height: input.height.max(64),
            visible: input.visible,
            bg_opacity: input.bg_opacity.min(100),
            font_size: normalize_font_size(input.font_size),
        };

        let engine = ClockEngine::new(config.clone());
        let tick = engine.snapshot(now_ms);
        guard.clocks.insert(id, engine);

        Ok((config, tick))
    }

    pub fn update(&self, mut config: ClockConfig) -> Result<(ClockConfig, ClockTick), AppError> {
        let trimmed_name = config.name.trim().to_string();
        if trimmed_name.is_empty() {
            return Err(AppError::InvalidTransition(
                "Tên đồng hồ không được để trống.".to_string(),
            ));
        }
        config.name = trimmed_name;
        config.width = config.width.max(120);
        config.height = config.height.max(64);
        config.bg_opacity = config.bg_opacity.min(100);
        config.font_size = normalize_font_size(config.font_size);
        if config.mode == ClockMode::Countup {
            config.duration_ms = 0;
            config.allow_overtime = false;
        }

        let now_ms = self.clock.now_ms();
        let mut guard = self.lock_inner()?;
        let engine = guard
            .clocks
            .get_mut(&config.id)
            .ok_or_else(|| AppError::ClockNotFound(config.id.clone()))?;

        // Preserve slot consistency unless validated
        config.slot = engine.config.slot;
        engine.update_config(config.clone(), now_ms)?;
        let tick = engine.snapshot(now_ms);
        Ok((config, tick))
    }

    pub fn delete(&self, id: &str) -> Result<ClockConfig, AppError> {
        let mut guard = self.lock_inner()?;
        guard
            .clocks
            .remove(id)
            .map(|e| e.config)
            .ok_or_else(|| AppError::ClockNotFound(id.to_string()))
    }

    pub fn restore_config(&self, config: ClockConfig) -> Result<(), AppError> {
        let mut guard = self.lock_inner()?;
        if !guard.clocks.contains_key(&config.id) && guard.clocks.len() < MAX_CLOCKS {
            guard
                .clocks
                .insert(config.id.clone(), ClockEngine::new(config));
        }
        Ok(())
    }

    pub fn dispatch_action(&self, id: &str, action: ClockAction) -> Result<ClockTick, AppError> {
        let now_ms = self.clock.now_ms();
        let mut guard = self.lock_inner()?;
        let engine = guard
            .clocks
            .get_mut(id)
            .ok_or_else(|| AppError::ClockNotFound(id.to_string()))?;

        engine.apply_action(action, now_ms)
    }

    pub fn toggle_by_slot(&self, slot: u8) -> Result<ClockTick, AppError> {
        let now_ms = self.clock.now_ms();
        let mut guard = self.lock_inner()?;
        let engine = guard
            .clocks
            .values_mut()
            .find(|e| e.config.slot == slot)
            .ok_or_else(|| AppError::ClockNotFound(format!("slot-{slot}")))?;

        engine.advance(now_ms);
        let action = match engine.status {
            ClockStatus::Idle => ClockAction::Start,
            ClockStatus::Running | ClockStatus::Overtime => ClockAction::Pause,
            ClockStatus::Paused => ClockAction::Resume,
            ClockStatus::Finished => {
                return Err(AppError::InvalidTransition(
                    "Đồng hồ đã kết thúc. Hãy đặt lại trước khi bắt đầu phiên mới.".to_string(),
                ))
            }
        };
        engine.apply_action(action, now_ms)
    }

    pub fn reset_by_slot(&self, slot: u8) -> Result<ClockTick, AppError> {
        let now_ms = self.clock.now_ms();
        let mut guard = self.lock_inner()?;
        let engine = guard
            .clocks
            .values_mut()
            .find(|e| e.config.slot == slot)
            .ok_or_else(|| AppError::ClockNotFound(format!("slot-{slot}")))?;

        engine.apply_action(ClockAction::Reset, now_ms)
    }

    pub fn tick_running(&self) -> Result<Vec<TickDispatch>, AppError> {
        let now_ms = self.clock.now_ms();
        let mut guard = self.lock_inner()?;
        let mut dispatches = Vec::new();

        for engine in guard.clocks.values_mut() {
            if matches!(engine.status, ClockStatus::Running | ClockStatus::Overtime) {
                let (tick, state_changed) = engine.tick(now_ms);
                dispatches.push(TickDispatch {
                    tick,
                    state_changed,
                });
            }
        }

        Ok(dispatches)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicU64, Ordering};

    use super::*;
    use crate::clock::state::WarningLevel;

    struct FakeClock {
        now: AtomicU64,
    }

    impl FakeClock {
        fn new(initial: u64) -> Self {
            Self {
                now: AtomicU64::new(initial),
            }
        }

        fn advance_by(&self, delta_ms: u64) {
            self.now.fetch_add(delta_ms, Ordering::SeqCst);
        }
    }

    impl MonotonicClock for FakeClock {
        fn now_ms(&self) -> u64 {
            self.now.load(Ordering::SeqCst)
        }
    }

    fn input(
        name: &str,
        mode: ClockMode,
        duration_ms: u64,
        allow_overtime: bool,
    ) -> CreateClockInput {
        CreateClockInput {
            name: name.to_string(),
            mode,
            duration_ms,
            allow_overtime,
            warning_ms: 30_000,
            style: ClockStyle::Digital,
            monitor_id: "monitor-0".to_string(),
            x: 40,
            y: 40,
            width: 320,
            height: 140,
            visible: true,
            bg_opacity: 75,
            font_size: 0,
        }
    }

    #[test]
    fn test_max_four_clocks_and_slot_reuse() {
        let clock = Arc::new(FakeClock::new(1_000));
        let mgr = ClockManager::with_clock(Vec::new(), clock);

        let (c1, _) = mgr
            .create(input("A", ClockMode::Countdown, 60_000, true))
            .expect("c1");
        let (c2, _) = mgr
            .create(input("B", ClockMode::Countup, 0, false))
            .expect("c2");
        let (c3, _) = mgr
            .create(input("C", ClockMode::Countdown, 90_000, false))
            .expect("c3");
        let (c4, _) = mgr
            .create(input("D", ClockMode::Countup, 0, false))
            .expect("c4");

        assert_eq!(c1.slot, 1);
        assert_eq!(c2.slot, 2);
        assert_eq!(c3.slot, 3);
        assert_eq!(c4.slot, 4);

        let err = mgr
            .create(input("E", ClockMode::Countdown, 60_000, true))
            .expect_err("5th clock must fail");
        assert_eq!(err.code(), "MAX_CLOCKS_REACHED");

        mgr.delete(&c2.id).expect("delete c2");
        let (c5, _) = mgr
            .create(input("E", ClockMode::Countdown, 45_000, true))
            .expect("c5 reuses slot 2");
        assert_eq!(c5.slot, 2);
        assert_ne!(c5.id, c2.id);
    }

    #[test]
    fn test_concurrent_countdown_and_countup_ticks_and_toggle() {
        let clock = Arc::new(FakeClock::new(10_000));
        let mgr = ClockManager::with_clock(Vec::new(), clock.clone());

        let (down_ot, _) = mgr
            .create(input("Overtime", ClockMode::Countdown, 50_000, true))
            .expect("down_ot");
        let (down_end, _) = mgr
            .create(input("Stop", ClockMode::Countdown, 40_000, false))
            .expect("down_end");
        let (up, _) = mgr
            .create(input("Countup", ClockMode::Countup, 0, false))
            .expect("up");

        mgr.toggle_by_slot(1).expect("start slot 1");
        mgr.dispatch_action(&down_end.id, ClockAction::Start)
            .expect("start down_end");
        mgr.dispatch_action(&up.id, ClockAction::Start)
            .expect("start up");

        clock.advance_by(45_000);
        let ticks = mgr.tick_running().expect("tick");
        assert_eq!(ticks.len(), 3);

        let ot_tick = ticks.iter().find(|t| t.tick.id == down_ot.id).unwrap();
        assert!(!ot_tick.state_changed);
        assert_eq!(ot_tick.tick.remaining_ms, 5_000);
        assert_eq!(ot_tick.tick.level, WarningLevel::Warning);

        let end_tick = ticks.iter().find(|t| t.tick.id == down_end.id).unwrap();
        assert!(end_tick.state_changed);
        assert_eq!(end_tick.tick.status, ClockStatus::Finished);
        assert_eq!(end_tick.tick.level, WarningLevel::Ended);

        let up_tick = ticks.iter().find(|t| t.tick.id == up.id).unwrap();
        assert_eq!(up_tick.tick.elapsed_ms, 45_000);
        assert_eq!(up_tick.tick.level, WarningLevel::Normal);

        // Next tick only ticks the 2 still-running clocks (down_ot and up)
        clock.advance_by(10_000);
        let ticks2 = mgr.tick_running().expect("tick2");
        assert_eq!(ticks2.len(), 2);

        let ot_tick2 = ticks2.iter().find(|t| t.tick.id == down_ot.id).unwrap();
        assert!(ot_tick2.state_changed);
        assert_eq!(ot_tick2.tick.status, ClockStatus::Overtime);
        assert_eq!(ot_tick2.tick.overtime_ms, 5_000);

        // Pause via slot 1 hotkey and resume via slot 1 hotkey
        let paused = mgr.toggle_by_slot(1).expect("pause slot 1");
        assert_eq!(paused.status, ClockStatus::Paused);
        clock.advance_by(20_000);
        let resumed = mgr.toggle_by_slot(1).expect("resume slot 1");
        assert_eq!(resumed.status, ClockStatus::Overtime);
        assert_eq!(resumed.overtime_ms, 5_000);

        let reset = mgr.reset_by_slot(1).expect("reset slot 1");
        assert_eq!(reset.status, ClockStatus::Idle);
        assert_eq!(reset.remaining_ms, 50_000);
    }
}
