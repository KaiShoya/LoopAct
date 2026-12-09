//! アプリ内更新のうち、OSやTauriに依存しない決まり（`docs/03_spec/updater.md`）。
use crate::automation::error::{AppError, ErrorCode};
use crate::automation::runner::RunState;

pub const RUNNING: &str = "連打中は更新できません。停止してからもう一度お試しください。";
pub const PICKING: &str = "座標の指定中は更新できません。指定を終えてからもう一度お試しください。";
pub const FAILED: &str = "更新できませんでした。通信を確認して、もう一度お試しください。";

/// 連打中・座標指定中は更新を適用しない。
pub fn ensure_can_install(state: &RunState) -> Result<(), AppError> {
    match state {
        RunState::Idle { .. } => Ok(()),
        RunState::Running { .. } => Err(AppError::new(ErrorCode::UpdateFailed, RUNNING)),
        RunState::Picking => Err(AppError::new(ErrorCode::UpdateFailed, PICKING)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 停止中だけ更新を適用できる() {
        assert!(ensure_can_install(&RunState::Idle { last_error: None }).is_ok());
        let running = RunState::Running {
            started_at: 0,
            sent: 3,
        };
        let err = ensure_can_install(&running).unwrap_err();
        assert_eq!(err.code, ErrorCode::UpdateFailed);
        assert_eq!(err.message, RUNNING);
        let err = ensure_can_install(&RunState::Picking).unwrap_err();
        assert_eq!(err.code, ErrorCode::UpdateFailed);
        assert_eq!(err.message, PICKING);
    }
}
