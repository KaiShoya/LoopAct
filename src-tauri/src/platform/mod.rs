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
    /// 座標指定オーバーレイのウィンドウ位置（物理ピクセル）と倍率、ウィンドウ内のクリック位置（CSSピクセル）から画面座標を求める。
    fn window_point(&self, window: (f64, f64), scale: f64, client: (f64, f64)) -> (f64, f64);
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

pub trait LocaleProvider: Send + Sync {
    fn locale(&self) -> Option<String>;
}

/// ビルド対象OSの実装一式。
pub struct Native {
    pub locale: Box<dyn LocaleProvider>,
    pub sender: Box<dyn InputSender>,
    pub permission: Box<dyn PermissionChecker>,
    pub screens: Box<dyn ScreenSpace>,
    pub clock: std::sync::Arc<dyn Clock>,
}

#[cfg(target_os = "macos")]
pub fn native() -> Native {
    Native {
        locale: Box::new(macos::MacLocale),
        sender: Box::new(macos::MacSender::new()),
        permission: Box::new(macos::MacPermission),
        screens: Box::new(macos::MacScreens),
        clock: std::sync::Arc::new(StdClock::new()),
    }
}

#[cfg(target_os = "windows")]
pub fn native() -> Native {
    Native {
        locale: Box::new(windows::WinLocale),
        sender: Box::new(windows::WinSender::new()),
        permission: Box::new(windows::WinPermission),
        screens: Box::new(windows::WinScreens),
        clock: std::sync::Arc::new(windows::WinClock::new()),
    }
}

/// macOS: ポイント = ウィンドウ位置 ÷ 倍率 + ウィンドウ内の位置（検証記録 S1）。
pub fn points_from_window(window: (f64, f64), scale: f64, client: (f64, f64)) -> (f64, f64) {
    (window.0 / scale + client.0, window.1 / scale + client.1)
}

/// Windows: 物理ピクセル = ウィンドウ位置 + ウィンドウ内の位置 × 倍率。
pub fn pixels_from_window(window: (f64, f64), scale: f64, client: (f64, f64)) -> (f64, f64) {
    (window.0 + client.0 * scale, window.1 + client.1 * scale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 倍率の異なるディスプレイでのウィンドウ内の位置の変換() {
        // 内蔵2倍（1800×1169pt）の右に外部1倍（x=1800pt）を置いた構成（S1）。
        assert_eq!(
            points_from_window((3600.0, 0.0), 1.0, (10.0, 20.0)),
            (3610.0, 20.0)
        );
        assert_eq!(
            points_from_window((0.0, 0.0), 2.0, (900.0, 500.0)),
            (900.0, 500.0)
        );
        assert_eq!(
            points_from_window((1000.0, 200.0), 2.0, (10.0, 10.0)),
            (510.0, 110.0)
        );
        assert_eq!(
            pixels_from_window((-1920.0, 0.0), 1.5, (100.0, 40.0)),
            (-1770.0, 60.0)
        );
    }
}
