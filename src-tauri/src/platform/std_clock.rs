use std::time::{Duration, Instant};

use super::{Clock, WaitResult};
use crate::automation::signal::StopSignal;

/// 標準のスレッド待機（条件変数のタイムアウト）を使う時計。
pub struct StdClock {
    origin: Instant,
}

impl StdClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

impl Default for StdClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for StdClock {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }

    fn wait_until(&self, deadline: Duration, stop: &StopSignal) -> WaitResult {
        loop {
            if stop.is_requested() {
                return WaitResult::Stopped;
            }
            let now = self.now();
            if now >= deadline {
                return WaitResult::Elapsed;
            }
            if stop.wait_for(deadline - now) {
                return WaitResult::Stopped;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    #[test]
    fn 期限まで待つ() {
        let clock = StdClock::new();
        let stop = StopSignal::new();
        let deadline = clock.now() + Duration::from_millis(20);
        assert_eq!(clock.wait_until(deadline, &stop), WaitResult::Elapsed);
        assert!(clock.now() >= deadline);
    }

    #[test]
    fn 停止要求で待機中に起きる() {
        let clock = StdClock::new();
        let stop = Arc::new(StopSignal::new());
        let s = stop.clone();
        let t = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(20));
            s.request();
        });
        let started = clock.now();
        assert_eq!(
            clock.wait_until(Duration::from_secs(10), &stop),
            WaitResult::Stopped
        );
        assert!(clock.now() - started < Duration::from_secs(2));
        t.join().unwrap();
    }
}
