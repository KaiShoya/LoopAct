//! テスト用の実装。実際の入力は送らない。
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::{Clock, InputSender, PermissionChecker, ScreenSpace, SendError, WaitResult};
use crate::automation::input::Input;
use crate::automation::signal::StopSignal;

/// 仮想時刻の時計。待機すると時刻を期限まで進める。
#[derive(Default)]
pub struct FakeClock {
    now: Mutex<Duration>,
    stop_at: Mutex<Option<Duration>>,
}

impl FakeClock {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn advance(&self, d: Duration) {
        *self.now.lock().unwrap() += d;
    }

    /// 仮想時刻 `t` に停止操作を受けたことにする。
    pub fn stop_at(&self, t: Duration) {
        *self.stop_at.lock().unwrap() = Some(t);
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Duration {
        *self.now.lock().unwrap()
    }

    fn wait_until(&self, deadline: Duration, stop: &StopSignal) -> WaitResult {
        if stop.is_requested() {
            return WaitResult::Stopped;
        }
        let mut now = self.now.lock().unwrap();
        if let Some(t) = *self.stop_at.lock().unwrap() {
            if deadline >= t {
                *now = (*now).max(t);
                stop.request();
                return WaitResult::Stopped;
            }
        }
        *now = (*now).max(deadline);
        WaitResult::Elapsed
    }
}

/// 送信内容と仮想時刻を記録する。
pub struct FakeSender {
    clock: Arc<FakeClock>,
    pub sent: Arc<Mutex<Vec<(Duration, Input)>>>,
    /// 1回の送信にかかる時間。
    pub cost: Duration,
    /// n回目（1始まり）の送信を失敗させる。
    pub fail_on: Option<usize>,
}

impl FakeSender {
    pub fn new(clock: Arc<FakeClock>) -> Self {
        Self {
            clock,
            sent: Arc::default(),
            cost: Duration::ZERO,
            fail_on: None,
        }
    }

    pub fn times_ms(&self) -> Vec<u64> {
        self.sent
            .lock()
            .unwrap()
            .iter()
            .map(|(t, _)| t.as_millis() as u64)
            .collect()
    }
}

impl InputSender for FakeSender {
    fn send(&mut self, input: &Input) -> Result<(), SendError> {
        let mut sent = self.sent.lock().unwrap();
        if self.fail_on == Some(sent.len() + 1) {
            return Err(SendError("fake failure".into()));
        }
        sent.push((self.clock.now(), input.clone()));
        drop(sent);
        self.clock.advance(self.cost);
        Ok(())
    }
}

pub struct FakePermission(pub bool);

impl PermissionChecker for FakePermission {
    fn granted(&self) -> bool {
        self.0
    }
    fn open_settings(&self) -> Result<(), String> {
        Ok(())
    }
}

/// 左上 (left, top)、幅・高さで表した画面の集まり。
pub struct FakeScreens(pub Vec<(f64, f64, f64, f64)>);

impl ScreenSpace for FakeScreens {
    fn contains(&self, x: f64, y: f64) -> bool {
        self.0
            .iter()
            .any(|&(l, t, w, h)| x >= l && x < l + w && y >= t && y < t + h)
    }

    fn window_point(&self, window: (f64, f64), scale: f64, client: (f64, f64)) -> (f64, f64) {
        super::points_from_window(window, scale, client)
    }
}
