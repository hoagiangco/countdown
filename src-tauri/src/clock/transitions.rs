use crate::clock::state::ClockStatus;
use crate::error::AppError;

/// Actions that transition a clock's state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockAction {
    Start,
    Pause,
    Resume,
    Reset,
    Stop,
}

/// Validates whether `action` is permitted from `current` state (PRD §4).
pub fn validate_transition(
    current: ClockStatus,
    action: ClockAction,
    resume_target: Option<ClockStatus>,
) -> Result<ClockStatus, AppError> {
    match (current, action) {
        (ClockStatus::Idle, ClockAction::Start) => Ok(ClockStatus::Running),
        (ClockStatus::Running, ClockAction::Pause) => Ok(ClockStatus::Paused),
        (ClockStatus::Overtime, ClockAction::Pause) => Ok(ClockStatus::Paused),
        (ClockStatus::Paused, ClockAction::Resume) => {
            let target = match resume_target {
                Some(ClockStatus::Overtime) => ClockStatus::Overtime,
                _ => ClockStatus::Running,
            };
            Ok(target)
        }
        (ClockStatus::Running | ClockStatus::Paused | ClockStatus::Overtime, ClockAction::Stop) => {
            Ok(ClockStatus::Finished)
        }
        (
            ClockStatus::Running
            | ClockStatus::Paused
            | ClockStatus::Overtime
            | ClockStatus::Finished,
            ClockAction::Reset,
        ) => Ok(ClockStatus::Idle),
        _ => Err(AppError::InvalidTransition(format!(
            "Không thể thực hiện thao tác {:?} khi đồng hồ đang ở trạng thái {:?}",
            action, current
        ))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_all_transition_combinations() {
        let statuses = [
            ClockStatus::Idle,
            ClockStatus::Running,
            ClockStatus::Paused,
            ClockStatus::Overtime,
            ClockStatus::Finished,
        ];
        let actions = [
            ClockAction::Start,
            ClockAction::Pause,
            ClockAction::Resume,
            ClockAction::Reset,
            ClockAction::Stop,
        ];

        let mut results = Vec::new();
        for status in statuses {
            for action in actions {
                let res = validate_transition(status, action, None);
                results.push((status, action, res.ok()));
            }
        }

        let expected_ok = [
            (ClockStatus::Idle, ClockAction::Start, ClockStatus::Running),
            (
                ClockStatus::Running,
                ClockAction::Pause,
                ClockStatus::Paused,
            ),
            (ClockStatus::Running, ClockAction::Reset, ClockStatus::Idle),
            (
                ClockStatus::Running,
                ClockAction::Stop,
                ClockStatus::Finished,
            ),
            (
                ClockStatus::Paused,
                ClockAction::Resume,
                ClockStatus::Running,
            ),
            (ClockStatus::Paused, ClockAction::Reset, ClockStatus::Idle),
            (
                ClockStatus::Paused,
                ClockAction::Stop,
                ClockStatus::Finished,
            ),
            (
                ClockStatus::Overtime,
                ClockAction::Pause,
                ClockStatus::Paused,
            ),
            (ClockStatus::Overtime, ClockAction::Reset, ClockStatus::Idle),
            (
                ClockStatus::Overtime,
                ClockAction::Stop,
                ClockStatus::Finished,
            ),
            (ClockStatus::Finished, ClockAction::Reset, ClockStatus::Idle),
        ];

        assert_eq!(results.len(), 25);
        for (status, action, actual) in results {
            let expected = expected_ok
                .iter()
                .find(|(s, a, _)| *s == status && *a == action)
                .map(|(_, _, next)| *next);
            assert_eq!(actual, expected, "Mismatch for ({status:?}, {action:?})");
        }
    }

    #[test]
    fn test_resume_into_overtime_when_target_is_overtime() {
        let next = validate_transition(
            ClockStatus::Paused,
            ClockAction::Resume,
            Some(ClockStatus::Overtime),
        )
        .expect("resume should succeed");
        assert_eq!(next, ClockStatus::Overtime);
    }
}
