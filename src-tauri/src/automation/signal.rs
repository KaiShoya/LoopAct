//! 停止要求。待機中のスレッドをすぐに起こす。
use std::sync::{Condvar, Mutex};
use std::time::Duration;

#[derive(Default)]
pub struct StopSignal {
    stopped: Mutex<bool>,
    cv: Condvar,
}

impl StopSignal {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn request(&self) {
        *self.stopped.lock().unwrap() = true;
        self.cv.notify_all();
    }

    pub fn is_requested(&self) -> bool {
        *self.stopped.lock().unwrap()
    }

    /// 停止要求か時間切れまで待つ。停止要求があれば true。
    pub fn wait_for(&self, timeout: Duration) -> bool {
        let guard = self.stopped.lock().unwrap();
        let (guard, _) = self
            .cv
            .wait_timeout_while(guard, timeout, |stopped| !*stopped)
            .unwrap();
        *guard
    }
}
