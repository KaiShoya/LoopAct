//! 連打の実行（`docs/03_spec/automation.md` のタイミング・停止条件・状態遷移）。
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::Serialize;

use super::config::{validate, Action, ActionConfig, Hotkey, Position, StopCondition};
use super::error::{AppError, ErrorCode};
use super::input::Input;
use super::signal::StopSignal;
use crate::platform::{Clock, InputSender, PermissionChecker, ScreenSpace, WaitResult};

pub mod messages {
    pub const BLOCKED: &str = "開始できません。上の表示を確認してください。";
    pub const PERMISSION: &str =
        "クリックやキー入力を送るには、システム設定でLoopActにアクセシビリティを許可してください。";
    pub const OFFSCREEN: &str = "指定した座標がどの画面にもありません。もう一度指定してください。";
    pub const PICKING: &str = "座標の指定中は開始できません。";
    pub const SEND_FAILED: &str = "入力を送れなかったため停止しました。もう一度開始してください。";
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopRule {
    Manual,
    Count(u64),
    Duration(Duration),
}

/// 開始できると確かめた連打の内容。
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub input: Input,
    pub interval: Duration,
    pub stop: StopRule,
}

/// 開始前の確認。設定の検証・権限・座標の順に確かめる。
pub fn prepare(
    config: &ActionConfig,
    hotkey: &Hotkey,
    permission: &dyn PermissionChecker,
    screens: &dyn ScreenSpace,
) -> Result<Plan, AppError> {
    if !validate(config, hotkey).is_empty() {
        return Err(AppError::new(ErrorCode::InvalidConfig, messages::BLOCKED));
    }
    if !permission.granted() {
        return Err(AppError::new(
            ErrorCode::PermissionRequired,
            messages::PERMISSION,
        ));
    }
    if let Action::Click {
        position: Position::Fixed {
            x: Some(x),
            y: Some(y),
        },
        ..
    } = &config.action
    {
        if !screens.contains(*x, *y) {
            return Err(AppError::new(
                ErrorCode::PositionOffscreen,
                messages::OFFSCREEN,
            ));
        }
    }
    let input = Input::from_config(config)
        .ok_or_else(|| AppError::new(ErrorCode::InvalidConfig, messages::BLOCKED))?;
    let stop = match config.stop {
        StopCondition::Manual => StopRule::Manual,
        StopCondition::Count { count } => StopRule::Count(count as u64),
        StopCondition::Duration { seconds } => {
            StopRule::Duration(Duration::from_secs(seconds as u64))
        }
    };
    Ok(Plan {
        input,
        interval: Duration::from_millis(config.interval_ms as u64),
        stop,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Completed,
    Stopped,
    Failed,
}

/// 連打を1回分実行する。停止条件を満たすか、停止要求・送信失敗で戻る。
/// n回目（0始まり）の予定時刻は `t0 + n × interval`。過ぎた予定時刻は飛ばす。
pub fn run_loop(
    plan: &Plan,
    sender: &mut dyn InputSender,
    clock: &dyn Clock,
    stop: &StopSignal,
    mut on_sent: impl FnMut(u64),
) -> Outcome {
    let t0 = clock.now();
    let end = match plan.stop {
        StopRule::Duration(d) => Some(t0 + d),
        _ => None,
    };
    let interval = plan.interval.as_nanos().max(1);
    let mut n: u128 = 0;
    let mut sent: u64 = 0;
    loop {
        if stop.is_requested() {
            return Outcome::Stopped;
        }
        if sender.send(&plan.input).is_err() {
            return Outcome::Failed;
        }
        sent += 1;
        on_sent(sent);
        if let StopRule::Count(c) = plan.stop {
            if sent >= c {
                return Outcome::Completed;
            }
        }
        // 次の予定時刻。過ぎていれば、まだ来ていない最初の予定時刻へ進める。
        let elapsed = clock.now().saturating_sub(t0).as_nanos();
        n = (n + 1).max(elapsed.div_ceil(interval));
        let next = t0 + Duration::from_nanos((n * interval) as u64);
        if let Some(end) = end {
            if next >= end {
                return match clock.wait_until(end, stop) {
                    WaitResult::Elapsed => Outcome::Completed,
                    WaitResult::Stopped => Outcome::Stopped,
                };
            }
        }
        if clock.wait_until(next, stop) == WaitResult::Stopped {
            return Outcome::Stopped;
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum RunState {
    Idle {
        #[serde(rename = "lastError", skip_serializing_if = "Option::is_none")]
        last_error: Option<AppError>,
    },
    Running {
        /// 開始時刻（UNIXエポックからのミリ秒）。
        #[serde(rename = "startedAt")]
        started_at: u64,
        sent: u64,
    },
    Picking,
}

impl RunState {
    pub fn idle() -> Self {
        RunState::Idle { last_error: None }
    }
}

type Listener = dyn Fn(&RunState) + Send + Sync;

/// 連打スレッドを1本だけ動かす。UI・メニュー・ホットキーから同じ値を共有する。
pub struct Runner {
    clock: Arc<dyn Clock>,
    sender: Arc<Mutex<Box<dyn InputSender>>>,
    listener: Arc<Listener>,
    state: Arc<Mutex<RunState>>,
    current: Mutex<Option<(Arc<StopSignal>, JoinHandle<()>)>>,
}

impl Runner {
    pub fn new(
        clock: Arc<dyn Clock>,
        sender: Box<dyn InputSender>,
        listener: Arc<Listener>,
    ) -> Self {
        Self {
            clock,
            sender: Arc::new(Mutex::new(sender)),
            listener,
            state: Arc::new(Mutex::new(RunState::idle())),
            current: Mutex::new(None),
        }
    }

    pub fn state(&self) -> RunState {
        self.state.lock().unwrap().clone()
    }

    fn set_state(state: &Mutex<RunState>, listener: &Listener, next: RunState) {
        *state.lock().unwrap() = next.clone();
        listener(&next);
    }

    /// 開始する。停止中のときだけ開始でき、連打中・座標指定中は何もせずエラーを返す。
    pub fn start(&self, plan: Plan) -> Result<(), AppError> {
        let mut current = self.current.lock().unwrap();
        match self.state() {
            RunState::Idle { .. } => {}
            RunState::Picking => return Err(AppError::new(ErrorCode::Picking, messages::PICKING)),
            RunState::Running { .. } => return Ok(()),
        }
        if let Some((_, handle)) = current.take() {
            let _ = handle.join();
        }
        let started_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0);
        Self::set_state(
            &self.state,
            &*self.listener,
            RunState::Running {
                started_at,
                sent: 0,
            },
        );

        let stop = Arc::new(StopSignal::new());
        let (clock, sender, listener, state, signal) = (
            self.clock.clone(),
            self.sender.clone(),
            self.listener.clone(),
            self.state.clone(),
            stop.clone(),
        );
        let handle = std::thread::Builder::new()
            .name("loopact-runner".into())
            .spawn(move || {
                let mut sender = sender.lock().unwrap();
                let outcome = run_loop(&plan, sender.as_mut(), clock.as_ref(), &signal, |sent| {
                    let next = RunState::Running { started_at, sent };
                    *state.lock().unwrap() = next.clone();
                    listener(&next);
                });
                let last_error = (outcome == Outcome::Failed)
                    .then(|| AppError::new(ErrorCode::SendFailed, messages::SEND_FAILED));
                Self::set_state(&state, &*listener, RunState::Idle { last_error });
            })
            .map_err(|_| AppError::new(ErrorCode::Internal, "連打を開始できませんでした。"))?;
        *current = Some((stop, handle));
        Ok(())
    }

    /// 停止を要求する。送信中の1回は最後まで送る。
    pub fn stop(&self) {
        if let Some((stop, _)) = self.current.lock().unwrap().as_ref() {
            stop.request();
        }
    }

    /// 停止を要求し、連打スレッドの終了を待つ（アプリ終了時）。
    pub fn stop_and_wait(&self) {
        if let Some((stop, handle)) = self.current.lock().unwrap().take() {
            stop.request();
            let _ = handle.join();
        }
    }

    /// 座標指定モードに入る・出る。連打中は入れない。
    pub fn set_picking(&self, picking: bool) -> Result<(), AppError> {
        let _current = self.current.lock().unwrap();
        match (self.state(), picking) {
            (RunState::Idle { .. }, true) => {
                Self::set_state(&self.state, &*self.listener, RunState::Picking)
            }
            (RunState::Picking, true) => {
                return Err(AppError::new(ErrorCode::Picking, messages::PICKING))
            }
            (RunState::Picking, false) => {
                Self::set_state(&self.state, &*self.listener, RunState::idle())
            }
            (RunState::Running { .. }, true) => {
                return Err(AppError::new(
                    ErrorCode::Internal,
                    "連打中は座標を指定できません。",
                ))
            }
            _ => {}
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automation::config::{ClickCount, Modifier, MouseButton};
    use crate::platform::fake::{FakeClock, FakePermission, FakeScreens, FakeSender};

    fn ms(v: u64) -> Duration {
        Duration::from_millis(v)
    }

    fn plan(interval: u64, stop: StopRule) -> Plan {
        Plan {
            input: Input::Click {
                button: MouseButton::Left,
                double: false,
                at: None,
            },
            interval: ms(interval),
            stop,
        }
    }

    fn run(plan: &Plan, sender: &mut FakeSender, clock: &FakeClock) -> Outcome {
        run_loop(plan, sender, clock, &StopSignal::new(), |_| {})
    }

    #[test]
    fn 開始直後に送り間隔ごとに送る() {
        let clock = FakeClock::new();
        let mut s = FakeSender::new(clock.clone());
        assert_eq!(
            run(&plan(100, StopRule::Count(4)), &mut s, &clock),
            Outcome::Completed
        );
        assert_eq!(s.times_ms(), vec![0, 100, 200, 300]);
    }

    #[test]
    fn 送信にかかった時間で予定がずれない() {
        let clock = FakeClock::new();
        let mut s = FakeSender::new(clock.clone());
        s.cost = ms(3);
        run(&plan(10, StopRule::Count(5)), &mut s, &clock);
        assert_eq!(s.times_ms(), vec![0, 10, 20, 30, 40]);
    }

    #[test]
    fn 過ぎた予定時刻はまとめて送らず飛ばす() {
        let clock = FakeClock::new();
        let mut s = FakeSender::new(clock.clone());
        s.cost = ms(25); // 1回の送信で予定を2つ過ぎる
        run(&plan(10, StopRule::Count(3)), &mut s, &clock);
        assert_eq!(s.times_ms(), vec![0, 30, 60]);
    }

    #[test]
    fn 予定時刻ちょうどに終わった送信の次は次の予定時刻() {
        let clock = FakeClock::new();
        let mut s = FakeSender::new(clock.clone());
        s.cost = ms(10);
        run(&plan(10, StopRule::Count(3)), &mut s, &clock);
        assert_eq!(s.times_ms(), vec![0, 10, 20]);
    }

    #[test]
    fn 時間の停止条件は経過後の予定時刻で送らない() {
        let clock = FakeClock::new();
        let mut s = FakeSender::new(clock.clone());
        let outcome = run(
            &plan(300, StopRule::Duration(Duration::from_secs(1))),
            &mut s,
            &clock,
        );
        assert_eq!(outcome, Outcome::Completed);
        assert_eq!(s.times_ms(), vec![0, 300, 600, 900]);
        assert_eq!(clock.now(), Duration::from_secs(1));
    }

    #[test]
    fn 時間ちょうどの予定時刻では送らない() {
        let clock = FakeClock::new();
        let mut s = FakeSender::new(clock.clone());
        run(
            &plan(250, StopRule::Duration(Duration::from_secs(1))),
            &mut s,
            &clock,
        );
        assert_eq!(s.times_ms(), vec![0, 250, 500, 750]);
    }

    #[test]
    fn 停止操作で新しい送信を始めない() {
        let clock = FakeClock::new();
        clock.stop_at(ms(250));
        let mut s = FakeSender::new(clock.clone());
        assert_eq!(
            run(&plan(100, StopRule::Manual), &mut s, &clock),
            Outcome::Stopped
        );
        assert_eq!(s.times_ms(), vec![0, 100, 200]);
    }

    #[test]
    fn 送信に失敗したら止まる() {
        let clock = FakeClock::new();
        let mut s = FakeSender::new(clock.clone());
        s.fail_on = Some(3);
        assert_eq!(
            run(&plan(10, StopRule::Manual), &mut s, &clock),
            Outcome::Failed
        );
        assert_eq!(s.times_ms().len(), 2);
    }

    #[test]
    fn 送信のたびに回数を知らせる() {
        let clock = FakeClock::new();
        let mut s = FakeSender::new(clock.clone());
        let mut seen = vec![];
        run_loop(
            &plan(10, StopRule::Count(3)),
            &mut s,
            clock.as_ref(),
            &StopSignal::new(),
            |n| seen.push(n),
        );
        assert_eq!(seen, vec![1, 2, 3]);
    }

    fn fixed(x: f64, y: f64) -> ActionConfig {
        ActionConfig {
            action: Action::Click {
                button: MouseButton::Left,
                clicks: ClickCount::Double,
                position: Position::Fixed {
                    x: Some(x),
                    y: Some(y),
                },
            },
            ..ActionConfig::default()
        }
    }

    #[test]
    fn 開始前の確認() {
        let screens = FakeScreens(vec![
            (0.0, 0.0, 1800.0, 1169.0),
            (1800.0, 0.0, 1920.0, 1080.0),
        ]);
        let hk = Hotkey::default();
        let ok = prepare(&fixed(2000.0, 500.0), &hk, &FakePermission(true), &screens).unwrap();
        assert_eq!(
            ok.input,
            Input::Click {
                button: MouseButton::Left,
                double: true,
                at: Some((2000.0, 500.0))
            }
        );
        assert_eq!(ok.interval, ms(100));

        let off = prepare(&fixed(4000.0, 10.0), &hk, &FakePermission(true), &screens).unwrap_err();
        assert_eq!(off.code, ErrorCode::PositionOffscreen);
        let perm = prepare(&fixed(10.0, 10.0), &hk, &FakePermission(false), &screens).unwrap_err();
        assert_eq!(perm.code, ErrorCode::PermissionRequired);
        let bad = ActionConfig {
            interval_ms: 1.0,
            ..ActionConfig::default()
        };
        assert_eq!(
            prepare(&bad, &hk, &FakePermission(false), &screens)
                .unwrap_err()
                .code,
            ErrorCode::InvalidConfig
        );
    }

    #[test]
    fn キー入力の修飾キーは重複を除いて並べる() {
        let c = ActionConfig {
            action: Action::Key {
                key: Some("Enter".into()),
                modifiers: vec![Modifier::Shift, Modifier::Ctrl, Modifier::Shift],
            },
            stop: StopCondition::Count { count: 5.0 },
            ..ActionConfig::default()
        };
        let p = prepare(
            &c,
            &Hotkey::default(),
            &FakePermission(true),
            &FakeScreens(vec![]),
        )
        .unwrap();
        assert_eq!(
            p.input,
            Input::Key {
                key: "Enter".into(),
                modifiers: vec![Modifier::Ctrl, Modifier::Shift]
            }
        );
        assert_eq!(p.stop, StopRule::Count(5));
    }

    fn runner(clock: Arc<FakeClock>, sender: FakeSender) -> (Runner, Arc<Mutex<Vec<RunState>>>) {
        let events: Arc<Mutex<Vec<RunState>>> = Arc::default();
        let e = events.clone();
        let r = Runner::new(
            clock,
            Box::new(sender),
            Arc::new(move |s: &RunState| e.lock().unwrap().push(s.clone())),
        );
        (r, events)
    }

    fn wait_idle(r: &Runner) {
        for _ in 0..500 {
            if matches!(r.state(), RunState::Idle { .. }) {
                return;
            }
            std::thread::sleep(ms(2));
        }
        panic!("停止しない");
    }

    #[test]
    fn 連打スレッドは終わると停止中に戻る() {
        let clock = FakeClock::new();
        let sender = FakeSender::new(clock.clone());
        let sent = sender.sent.clone();
        let (r, events) = runner(clock, sender);
        r.start(plan(10, StopRule::Count(3))).unwrap();
        wait_idle(&r);
        r.stop_and_wait();
        assert_eq!(sent.lock().unwrap().len(), 3);
        let ev = events.lock().unwrap();
        assert!(matches!(
            ev.first(),
            Some(RunState::Running { sent: 0, .. })
        ));
        assert!(matches!(
            ev[ev.len() - 2],
            RunState::Running { sent: 3, .. }
        ));
        assert_eq!(ev.last(), Some(&RunState::idle()));
    }

    #[test]
    fn 送信失敗は停止中の最後のエラーとして残る() {
        let clock = FakeClock::new();
        let mut sender = FakeSender::new(clock.clone());
        sender.fail_on = Some(1);
        let (r, _) = runner(clock, sender);
        r.start(plan(10, StopRule::Manual)).unwrap();
        wait_idle(&r);
        r.stop_and_wait();
        match r.state() {
            RunState::Idle {
                last_error: Some(e),
            } => assert_eq!(e.code, ErrorCode::SendFailed),
            s => panic!("{s:?}"),
        }
    }

    #[test]
    fn 座標指定中は開始できず連打中は座標指定に入れない() {
        let clock = FakeClock::new();
        clock.stop_at(Duration::from_secs(3600));
        let (r, _) = runner(clock.clone(), FakeSender::new(clock));
        r.set_picking(true).unwrap();
        assert_eq!(r.set_picking(true).unwrap_err().code, ErrorCode::Picking);
        assert_eq!(
            r.start(plan(10, StopRule::Manual)).unwrap_err().code,
            ErrorCode::Picking
        );
        r.set_picking(false).unwrap();
        assert_eq!(r.state(), RunState::idle());
    }

    #[test]
    fn 実時間の時計で停止操作がすぐ効く() {
        let clock: Arc<dyn Clock> = Arc::new(crate::platform::StdClock::new());
        struct Null;
        impl InputSender for Null {
            fn send(&mut self, _: &Input) -> Result<(), crate::platform::SendError> {
                Ok(())
            }
        }
        let r = Runner::new(clock, Box::new(Null), Arc::new(|_: &RunState| {}));
        r.start(plan(60_000, StopRule::Manual)).unwrap();
        std::thread::sleep(ms(20));
        let t = std::time::Instant::now();
        r.stop_and_wait();
        assert!(t.elapsed() < Duration::from_secs(1));
        assert_eq!(r.state(), RunState::idle());
    }
}
