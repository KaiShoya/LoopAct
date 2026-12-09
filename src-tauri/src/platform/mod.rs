//! OS依存の処理のtraitと、ビルド対象OSに応じた実装の選択（`docs/03_spec/platform.md`）。
//! `cfg(target_os)` による実装の選択はこのファイルだけで行う。
use std::time::Duration;

use crate::automation::input::Input;
use crate::automation::signal::StopSignal;

pub mod fake;
pub mod keymap;
mod std_clock;

pub use std_clock::StdClock;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

/// 送信の失敗。理由は開発者向けで、送信内容は含めない。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendError(pub String);

/// クリック・キー入力を1回分送る。
/// 途中で失敗しても、押したボタンや修飾キーを離してから返す。
pub trait InputSender: Send {
    fn send(&mut self, input: &Input) -> Result<(), SendError>;
}

/// 入力送信に必要なOS権限。
pub trait PermissionChecker: Send + Sync {
    fn granted(&self) -> bool;
    fn open_settings(&self) -> Result<(), String>;
}

/// 画面座標（macOSはポイント、Windowsは仮想デスクトップの物理ピクセル）。
pub trait ScreenSpace: Send + Sync {
    /// 座標がどれかのディスプレイの上にあるか。
    fn contains(&self, x: f64, y: f64) -> bool;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitResult {
    Elapsed,
    Stopped,
}

/// 単調増加の時計と、停止で中断できる待機。
pub trait Clock: Send + Sync {
    /// 時計の起点からの経過時間。
    fn now(&self) -> Duration;
    /// `deadline`（起点からの経過時間）まで待つ。停止要求で中断する。
    fn wait_until(&self, deadline: Duration, stop: &StopSignal) -> WaitResult;
}

/// ビルド対象OSの実装一式。
pub struct Native {
    pub sender: Box<dyn InputSender>,
    pub permission: Box<dyn PermissionChecker>,
    pub screens: Box<dyn ScreenSpace>,
    pub clock: std::sync::Arc<dyn Clock>,
}

#[cfg(target_os = "macos")]
pub fn native() -> Native {
    Native {
        sender: Box::new(macos::MacSender::new()),
        permission: Box::new(macos::MacPermission),
        screens: Box::new(macos::MacScreens),
        clock: std::sync::Arc::new(StdClock::new()),
    }
}

#[cfg(target_os = "windows")]
pub fn native() -> Native {
    Native {
        sender: Box::new(windows::WinSender::new()),
        permission: Box::new(windows::WinPermission),
        screens: Box::new(windows::WinScreens),
        clock: std::sync::Arc::new(windows::WinClock::new()),
    }
}
