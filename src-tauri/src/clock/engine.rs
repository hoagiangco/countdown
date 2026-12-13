use crate::clock::state::{ClockConfig, ClockMode, ClockStatus, ClockTick, WarningLevel};
use crate::clock::transitions::{validate_transition, ClockAction};
use crate::error::AppError;

/// Deadline-based monotonic engine for a single clock (countdown or countup).
#[derive(Debug, Clone)]
pub struct ClockEngine {
    pub config: ClockConfig,
    pub status: ClockStatus,
    paused_from: Option<ClockStatus>,
    pub sequence: u64,
    deadline_ms: Option<i128>,
    started_at_ms: Option<u64>,
    frozen_remaining_ms: u64,
    frozen_overtime_ms: u64,
    frozen_elapsed_ms: u64,
}

impl ClockEngine {
    pub fn new(config: ClockConfig) -> Self {
        let initial_remaining = match config.mode {
            ClockMode::Countdown => config.duration_ms,
            ClockMode::Countup => 0,
        };
        Self {
            config,
            status: ClockStatus::Idle,
            paused_from: None,
            sequence: 0,
            deadline_ms: None,
            started_at_ms: None,
            frozen_remaining_ms: initial_remaining,
            frozen_overtime_ms: 0,
            frozen_elapsed_ms: 0,
        }
    }

    /// Advances automatic countdown transitions (`Running -> Overtime | Finished`).
    /// Returns `true` if `status` changed.
    pub fn advance(&mut self, now_ms: u64) -> bool {
        if self.config.mode != ClockMode::Countdown || self.status != ClockStatus::Running {
            return false;
        }
        let Some(deadline) = self.deadline_ms else {
            return false;
        };

        let now_i = i128::from(now_ms);
        if now_i < deadline {
            return false;
        }

        if self.config.allow_overtime {
            self.status = ClockStatus::Overtime;
        } else {
            self.status = ClockStatus::Finished;
            self.deadline_ms = None;
            self.frozen_remaining_ms = 0;
            self.frozen_overtime_ms = 0;
            self.frozen_elapsed_ms = self.config.duration_ms;
        }
        true
    }

    /// Computes `(elapsed_ms, remaining_ms, overtime_ms, level)` at `now_ms` without mutating state.
    fn compute_metrics(&self, now_ms: u64) -> (u64, u64, u64, WarningLevel) {
        match self.config.mode {
            ClockMode::Countup => {
                let elapsed = match self.status {
                    ClockStatus::Idle => 0,
                    ClockStatus::Running => {
                        let delta = self
                            .started_at_ms
                            .map(|s| now_ms.saturating_sub(s))
                            .unwrap_or(0);
                        self.frozen_elapsed_ms.saturating_add(delta)
                    }
                    ClockStatus::Paused | ClockStatus::Finished | ClockStatus::Overtime => {
                        self.frozen_elapsed_ms
                    }
                };
                // Countup does not have color warning milestones (PRD CLK-002 / OVT-002).
                (elapsed, 0, 0, WarningLevel::Normal)
            }
            ClockMode::Countdown => {
                let (elapsed, remaining, overtime) = match self.status {
                    ClockStatus::Idle => (0, self.config.duration_ms, 0),
                    ClockStatus::Running | ClockStatus::Overtime => {
                        if let Some(deadline) = self.deadline_ms {
                            let now_i = i128::from(now_ms);
                            if now_i < deadline {
                                let rem = (deadline - now_i) as u64;
                                let el = self.config.duration_ms.saturating_sub(rem);
                                (el, rem, 0)
                            } else {
                                let ot = (now_i - deadline) as u64;
                                if self.config.allow_overtime {
                                    (self.config.duration_ms.saturating_add(ot), 0, ot)
                                } else {
                                    (self.config.duration_ms, 0, 0)
                                }
                            }
                        } else {
                            (
                                self.frozen_elapsed_ms,
                                self.frozen_remaining_ms,
                                self.frozen_overtime_ms,
                            )
                        }
                    }
                    ClockStatus::Paused => (
                        self.frozen_elapsed_ms,
                        self.frozen_remaining_ms,
                        self.frozen_overtime_ms,
                    ),
                    ClockStatus::Finished => (self.config.duration_ms, 0, 0),
                };

                let level = match self.status {
                    ClockStatus::Overtime => WarningLevel::Overtime,
                    ClockStatus::Finished => WarningLevel::Ended,
                    ClockStatus::Paused if self.paused_from == Some(ClockStatus::Overtime) => {
                        WarningLevel::Overtime
                    }
                    ClockStatus::Running | ClockStatus::Paused => {
                        if overtime > 0 {
                            WarningLevel::Overtime
                        } else if self.config.warning_ms > 0 && remaining <= self.config.warning_ms
                        {
                            WarningLevel::Warning
                        } else {
                            WarningLevel::Normal
                        }
                    }
                    ClockStatus::Idle => WarningLevel::Normal,
                };

                (elapsed, remaining, overtime, level)
            }
        }
    }

    pub fn snapshot(&self, now_ms: u64) -> ClockTick {
        let (elapsed_ms, remaining_ms, overtime_ms, level) = self.compute_metrics(now_ms);
        ClockTick {
            id: self.config.id.clone(),
            status: self.status,
            elapsed_ms,
            remaining_ms,
            overtime_ms,
            level,
            sequence: self.sequence,
        }
    }

    pub fn tick(&mut self, now_ms: u64) -> (ClockTick, bool) {
        let state_changed = self.advance(now_ms);
        self.sequence = self.sequence.saturating_add(1);
        (self.snapshot(now_ms), state_changed)
    }

    pub fn apply_action(
        &mut self,
        action: ClockAction,
        now_ms: u64,
    ) -> Result<ClockTick, AppError> {
        self.advance(now_ms);

        let resume_target = if self.status == ClockStatus::Paused {
            Some(self.paused_from.unwrap_or(ClockStatus::Running))
        } else {
            None
        };

        let next_status = validate_transition(self.status, action, resume_target)?;

        match action {
            ClockAction::Start => {
                self.paused_from = None;
                match self.config.mode {
                    ClockMode::Countdown => {
                        if self.config.duration_ms == 0 {
                            if self.config.allow_overtime {
                                self.status = ClockStatus::Overtime;
                                self.deadline_ms = Some(i128::from(now_ms));
                                self.frozen_remaining_ms = 0;
                                self.frozen_overtime_ms = 0;
                                self.frozen_elapsed_ms = 0;
                            } else {
                                self.status = ClockStatus::Finished;
                                self.deadline_ms = None;
                                self.frozen_remaining_ms = 0;
                                self.frozen_overtime_ms = 0;
                                self.frozen_elapsed_ms = 0;
                            }
                        } else {
                            self.status = ClockStatus::Running;
                            self.deadline_ms =
                                Some(i128::from(now_ms) + i128::from(self.config.duration_ms));
                            self.frozen_remaining_ms = self.config.duration_ms;
                            self.frozen_overtime_ms = 0;
                            self.frozen_elapsed_ms = 0;
                        }
                    }
                    ClockMode::Countup => {
                        self.status = ClockStatus::Running;
                        self.started_at_ms = Some(now_ms);
                        self.frozen_elapsed_ms = 0;
                        self.frozen_remaining_ms = 0;
                        self.frozen_overtime_ms = 0;
                    }
                }
            }
            ClockAction::Pause => {
                let (elapsed, remaining, overtime, _) = self.compute_metrics(now_ms);
                self.paused_from = Some(self.status);
                self.status = ClockStatus::Paused;
                self.deadline_ms = None;
                self.started_at_ms = None;
                self.frozen_elapsed_ms = elapsed;
                self.frozen_remaining_ms = remaining;
                self.frozen_overtime_ms = overtime;
            }
            ClockAction::Resume => {
                self.status = next_status;
                self.paused_from = None;
                match self.config.mode {
                    ClockMode::Countdown => {
                        if next_status == ClockStatus::Overtime {
                            self.deadline_ms =
                                Some(i128::from(now_ms) - i128::from(self.frozen_overtime_ms));
                        } else {
                            self.deadline_ms =
                                Some(i128::from(now_ms) + i128::from(self.frozen_remaining_ms));
                        }
                    }
                    ClockMode::Countup => {
                        self.started_at_ms = Some(now_ms);
                    }
                }
            }
            ClockAction::Stop => {
                let (elapsed, remaining, overtime, _) = self.compute_metrics(now_ms);
                self.status = ClockStatus::Finished;
                self.paused_from = None;
                self.deadline_ms = None;
                self.started_at_ms = None;
                self.frozen_elapsed_ms = elapsed;
                self.frozen_remaining_ms = remaining;
                self.frozen_overtime_ms = overtime;
            }
            ClockAction::Reset => {
                self.status = ClockStatus::Idle;
                self.paused_from = None;
                self.deadline_ms = None;
                self.started_at_ms = None;
                self.frozen_elapsed_ms = 0;
                self.frozen_overtime_ms = 0;
                self.frozen_remaining_ms = match self.config.mode {
                    ClockMode::Countdown => self.config.duration_ms,
                    ClockMode::Countup => 0,
                };
            }
        }

        self.sequence = self.sequence.saturating_add(1);
        Ok(self.snapshot(now_ms))
    }

    pub fn update_config(&mut self, new_config: ClockConfig, now_ms: u64) -> Result<(), AppError> {
        if new_config.mode != self.config.mode && self.status != ClockStatus::Idle {
            return Err(AppError::InvalidTransition(
                "Hãy đặt lại đồng hồ về trạng thái sẵn sàng trước khi đổi chế độ đếm.".to_string(),
            ));
        }

        self.advance(now_ms);
        let old_duration = self.config.duration_ms;
        let old_allow_overtime = self.config.allow_overtime;
        let duration_changed = new_config.duration_ms != old_duration;

        self.config = new_config;

        match self.status {
            ClockStatus::Idle => {
                self.frozen_remaining_ms = match self.config.mode {
                    ClockMode::Countdown => self.config.duration_ms,
                    ClockMode::Countup => 0,
                };
            }
            ClockStatus::Running | ClockStatus::Overtime => {
                if self.config.mode == ClockMode::Countdown {
                    if duration_changed {
                        let delta = i128::from(self.config.duration_ms) - i128::from(old_duration);
                        if let Some(deadline) = self.deadline_ms {
                            let new_deadline = deadline + delta;
                            self.deadline_ms = Some(new_deadline);
                            let now_i = i128::from(now_ms);
                            if now_i < new_deadline {
                                self.status = ClockStatus::Running;
                            } else if self.config.allow_overtime {
                                self.status = ClockStatus::Overtime;
                            } else {
                                self.status = ClockStatus::Finished;
                                self.deadline_ms = None;
                                self.frozen_remaining_ms = 0;
                                self.frozen_overtime_ms = 0;
                            }
                        }
                    } else if old_allow_overtime
                        && !self.config.allow_overtime
                        && self.status == ClockStatus::Overtime
                    {
                        self.status = ClockStatus::Finished;
                        self.deadline_ms = None;
                        self.frozen_remaining_ms = 0;
                        self.frozen_overtime_ms = 0;
                    }
                }
            }
            ClockStatus::Paused => {
                if self.config.mode == ClockMode::Countdown && duration_changed {
                    let delta = i128::from(self.config.duration_ms) - i128::from(old_duration);
                    let signed_rem = i128::from(self.frozen_remaining_ms)
                        - i128::from(self.frozen_overtime_ms)
                        + delta;
                    if signed_rem > 0 {
                        self.frozen_remaining_ms = signed_rem as u64;
                        self.frozen_overtime_ms = 0;
                        self.paused_from = Some(ClockStatus::Running);
                    } else {
                        self.frozen_remaining_ms = 0;
                        if self.config.allow_overtime {
                            self.frozen_overtime_ms = (-signed_rem) as u64;
                            self.paused_from = Some(ClockStatus::Overtime);
                        } else {
                            self.frozen_overtime_ms = 0;
                            self.status = ClockStatus::Finished;
                            self.paused_from = None;
                        }
                    }
                }
            }
            ClockStatus::Finished => {}
        }

        self.sequence = self.sequence.saturating_add(1);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clock::state::ClockStyle;

    fn countdown_cfg(duration_ms: u64, allow_overtime: bool) -> ClockConfig {
        ClockConfig {
            id: "clock-1".to_string(),
            slot: 1,
            name: "Chính".to_string(),
            mode: ClockMode::Countdown,
            duration_ms,
            allow_overtime,
            warning_ms: 60_000,
            style: ClockStyle::Digital,
            monitor_id: "monitor-0".to_string(),
            x: 0,
            y: 0,
            width: 320,
            height: 140,
            visible: true,
            bg_opacity: 75,
            font_size: 0,
        }
    }

    fn countup_cfg() -> ClockConfig {
        ClockConfig {
            mode: ClockMode::Countup,
            duration_ms: 0,
            allow_overtime: false,
            warning_ms: 60_000,
            ..countdown_cfg(0, false)
        }
    }

    #[test]
    fn test_countdown_deadline_and_overtime_independent_of_ticks() {
        let mut engine = ClockEngine::new(countdown_cfg(120_000, true));
        let t0 = engine
            .apply_action(ClockAction::Start, 1_000)
            .expect("start");
        assert_eq!(t0.status, ClockStatus::Running);
        assert_eq!(t0.remaining_ms, 120_000);
        assert_eq!(t0.level, WarningLevel::Normal);

        // Jump straight to 50s remaining (within 60s warning threshold) without intermediate ticks
        let (t1, changed1) = engine.tick(71_000);
        assert!(!changed1);
        assert_eq!(t1.remaining_ms, 50_000);
        assert_eq!(t1.elapsed_ms, 70_000);
        assert_eq!(t1.level, WarningLevel::Warning);

        // Jump 15s past deadline
        let (t2, changed2) = engine.tick(136_000);
        assert!(changed2);
        assert_eq!(t2.status, ClockStatus::Overtime);
        assert_eq!(t2.remaining_ms, 0);
        assert_eq!(t2.overtime_ms, 15_000);
        assert_eq!(t2.level, WarningLevel::Overtime);
    }

    #[test]
    fn test_countdown_finishes_when_overtime_disabled() {
        let mut engine = ClockEngine::new(countdown_cfg(60_000, false));
        engine.apply_action(ClockAction::Start, 500).expect("start");

        let (t_end, changed) = engine.tick(75_000);
        assert!(changed);
        assert_eq!(t_end.status, ClockStatus::Finished);
        assert_eq!(t_end.remaining_ms, 0);
        assert_eq!(t_end.overtime_ms, 0);
        assert_eq!(t_end.level, WarningLevel::Ended);
    }

    #[test]
    fn test_pause_and_resume_in_running_and_overtime() {
        let mut engine = ClockEngine::new(countdown_cfg(90_000, true));
        engine
            .apply_action(ClockAction::Start, 1_000)
            .expect("start");

        let paused = engine
            .apply_action(ClockAction::Pause, 21_000)
            .expect("pause");
        assert_eq!(paused.status, ClockStatus::Paused);
        assert_eq!(paused.remaining_ms, 70_000);

        // Idle for 50s while paused -> remaining time must remain frozen
        let snap = engine.snapshot(71_000);
        assert_eq!(snap.remaining_ms, 70_000);

        let resumed = engine
            .apply_action(ClockAction::Resume, 71_000)
            .expect("resume");
        assert_eq!(resumed.status, ClockStatus::Running);
        assert_eq!(resumed.remaining_ms, 70_000);

        // Advance into overtime (70s later = 141_000, plus 10s = 151_000)
        let (ot, changed) = engine.tick(151_000);
        assert!(changed);
        assert_eq!(ot.status, ClockStatus::Overtime);
        assert_eq!(ot.overtime_ms, 10_000);

        // Pause during overtime
        let ot_paused = engine
            .apply_action(ClockAction::Pause, 156_000)
            .expect("pause ot");
        assert_eq!(ot_paused.status, ClockStatus::Paused);
        assert_eq!(ot_paused.overtime_ms, 15_000);
        assert_eq!(ot_paused.level, WarningLevel::Overtime);

        // Resume returns to Overtime and continues from 15s
        let ot_resumed = engine
            .apply_action(ClockAction::Resume, 200_000)
            .expect("resume ot");
        assert_eq!(ot_resumed.status, ClockStatus::Overtime);
        assert_eq!(ot_resumed.overtime_ms, 15_000);

        let (ot_after, _) = engine.tick(205_000);
        assert_eq!(ot_after.overtime_ms, 20_000);
    }

    #[test]
    fn test_stop_reset_and_invalid_transition_preserves_state() {
        let mut engine = ClockEngine::new(countdown_cfg(60_000, true));
        let seq_before = engine.sequence;

        let err = engine
            .apply_action(ClockAction::Pause, 1_000)
            .expect_err("pause from idle must fail");
        assert_eq!(err.code(), "INVALID_TRANSITION");
        assert_eq!(engine.status, ClockStatus::Idle);
        assert_eq!(engine.sequence, seq_before);

        engine
            .apply_action(ClockAction::Start, 1_000)
            .expect("start");
        let stopped = engine
            .apply_action(ClockAction::Stop, 11_000)
            .expect("stop");
        assert_eq!(stopped.status, ClockStatus::Finished);

        let err_resume = engine
            .apply_action(ClockAction::Resume, 12_000)
            .expect_err("resume from finished must fail");
        assert_eq!(err_resume.code(), "INVALID_TRANSITION");
        assert_eq!(engine.status, ClockStatus::Finished);

        let reset = engine
            .apply_action(ClockAction::Reset, 13_000)
            .expect("reset");
        assert_eq!(reset.status, ClockStatus::Idle);
        assert_eq!(reset.remaining_ms, 60_000);
        assert_eq!(reset.overtime_ms, 0);
    }

    #[test]
    fn test_countup_accumulation_and_normal_color() {
        let mut engine = ClockEngine::new(countup_cfg());
        engine
            .apply_action(ClockAction::Start, 1_000)
            .expect("start");

        let (t1, changed) = engine.tick(61_000);
        assert!(!changed);
        assert_eq!(t1.elapsed_ms, 60_000);
        assert_eq!(t1.remaining_ms, 0);
        assert_eq!(t1.level, WarningLevel::Normal);

        let paused = engine
            .apply_action(ClockAction::Pause, 71_000)
            .expect("pause");
        assert_eq!(paused.elapsed_ms, 70_000);

        engine
            .apply_action(ClockAction::Resume, 100_000)
            .expect("resume");
        let (t2, _) = engine.tick(130_000);
        assert_eq!(t2.elapsed_ms, 100_000);
        assert_eq!(t2.level, WarningLevel::Normal);
    }

    #[test]
    fn test_update_style_while_running_keeps_exact_time_and_rejects_mode_change() {
        let mut engine = ClockEngine::new(countdown_cfg(100_000, true));
        engine
            .apply_action(ClockAction::Start, 1_000)
            .expect("start");

        let mut style_update = engine.config.clone();
        style_update.style = ClockStyle::Analog;
        style_update.x = 500;
        engine
            .update_config(style_update, 21_000)
            .expect("style update while running should succeed");
        let snap = engine.snapshot(21_000);
        assert_eq!(snap.remaining_ms, 80_000);
        assert_eq!(engine.config.style, ClockStyle::Analog);

        let mut mode_update = engine.config.clone();
        mode_update.mode = ClockMode::Countup;
        let err = engine
            .update_config(mode_update, 22_000)
            .expect_err("mode change while running must fail");
        assert_eq!(err.code(), "INVALID_TRANSITION");
    }
}
