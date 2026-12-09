//! Windowsの実装。マウスはSendInput、キーはenigo、待機は高分解能タイマー。
use std::time::{Duration, Instant};

use enigo::{Direction, Enigo, Key, Keyboard, Settings};
use windows::Win32::Foundation::{CloseHandle, HANDLE, POINT};
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MONITOR_DEFAULTTONULL};
use windows::Win32::System::Threading::{
    CreateWaitableTimerExW, SetWaitableTimer, WaitForSingleObject,
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, INFINITE, TIMER_ALL_ACCESS,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYBD_EVENT_FLAGS,
    KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE, MOUSEEVENTF_ABSOLUTE,
    MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP,
    MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_VIRTUALDESK,
    MOUSEINPUT, MOUSE_EVENT_FLAGS, VIRTUAL_KEY,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
};

use super::keymap::{self, WinKey};
use super::{Clock, InputSender, PermissionChecker, ScreenSpace, SendError, WaitResult};
use crate::automation::config::{Modifier, MouseButton};
use crate::automation::input::Input;
use crate::automation::signal::StopSignal;

fn err(what: &str) -> SendError {
    SendError(format!("Windows: {what}"))
}

fn keyboard(scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// 拡張キーの印を付けたスキャンコードで、押して離す。
fn extended_scan(scan: u16) -> Result<(), SendError> {
    let down = KEYEVENTF_SCANCODE | KEYEVENTF_EXTENDEDKEY;
    let inputs = [keyboard(scan, down), keyboard(scan, down | KEYEVENTF_KEYUP)];
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent as usize == inputs.len() {
        Ok(())
    } else {
        Err(err("SendInputが一部しか送れない"))
    }
}

fn mouse(flags: MOUSE_EVENT_FLAGS, dx: i32, dy: i32) -> INPUT {
    INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx,
                dy,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

pub struct WinSender {
    enigo: Option<Enigo>,
}

impl WinSender {
    pub fn new() -> Self {
        Self { enigo: None }
    }

    fn click(button: MouseButton, double: bool, at: Option<(f64, f64)>) -> Result<(), SendError> {
        let (down, up) = match button {
            MouseButton::Left => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
            MouseButton::Right => (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP),
            MouseButton::Middle => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
        };
        let mut inputs = Vec::with_capacity(5);
        if let Some((x, y)) = at {
            // 仮想デスクトップ全体を 0〜65535 に正規化する。
            // SAFETY: 引数の定数で値を返すだけのAPI。
            let (vx, vy, vw, vh) = unsafe {
                (
                    GetSystemMetrics(SM_XVIRTUALSCREEN),
                    GetSystemMetrics(SM_YVIRTUALSCREEN),
                    GetSystemMetrics(SM_CXVIRTUALSCREEN),
                    GetSystemMetrics(SM_CYVIRTUALSCREEN),
                )
            };
            let norm = |v: f64, origin: i32, size: i32| {
                (((v - origin as f64) * 65535.0) / ((size - 1).max(1) as f64)).round() as i32
            };
            inputs.push(mouse(
                MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK,
                norm(x, vx, vw),
                norm(y, vy, vh),
            ));
        }
        for _ in 0..(if double { 2 } else { 1 }) {
            inputs.push(mouse(down, 0, 0));
            inputs.push(mouse(up, 0, 0));
        }
        // SAFETY: inputs は有効な INPUT の配列。
        let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
        if sent as usize == inputs.len() {
            Ok(())
        } else {
            Err(err("SendInputが一部しか送れない"))
        }
    }

    fn key(&mut self, code: &str, modifiers: &[Modifier]) -> Result<(), SendError> {
        let target = keymap::win_key(code).ok_or_else(|| err("対応表にないキー"))?;
        if self.enigo.is_none() {
            self.enigo =
                Some(Enigo::new(&Settings::default()).map_err(|_| err("enigoを初期化できない"))?);
        }
        let enigo = self.enigo.as_mut().expect("初期化済み");
        let mods: Vec<Key> = modifiers
            .iter()
            .map(|m| match m {
                Modifier::Ctrl => Key::Control,
                Modifier::Shift => Key::Shift,
                Modifier::Alt => Key::Alt,
                Modifier::Meta => Key::Meta,
            })
            .collect();
        let mut pressed = Vec::new();
        let mut result = Ok(());
        for m in &mods {
            if enigo.key(*m, Direction::Press).is_err() {
                result = Err(err("修飾キーを押せない"));
                break;
            }
            pressed.push(*m);
        }
        if result.is_ok() {
            let sent = match target {
                WinKey::Scan(scan) => enigo.raw(scan, Direction::Click).is_ok(),
                WinKey::Vk(vk) => enigo
                    .key(Key::Other(u32::from(vk)), Direction::Click)
                    .is_ok(),
                WinKey::ExtendedScan(scan) => extended_scan(scan).is_ok(),
            };
            if !sent {
                result = Err(err("キーを送れない"));
            }
        }
        for m in pressed.iter().rev() {
            if enigo.key(*m, Direction::Release).is_err() && result.is_ok() {
                result = Err(err("修飾キーを離せない"));
            }
        }
        result
    }
}

impl InputSender for WinSender {
    fn send(&mut self, input: &Input) -> Result<(), SendError> {
        match input {
            Input::Click { button, double, at } => Self::click(*button, *double, *at),
            Input::Key { key, modifiers } => self.key(key, modifiers),
        }
    }
}

/// Windowsでは入力送信の権限を確認しない。
pub struct WinPermission;

impl PermissionChecker for WinPermission {
    fn granted(&self) -> bool {
        true
    }
    fn open_settings(&self) -> Result<(), String> {
        Ok(())
    }
}

/// 仮想デスクトップの物理ピクセル。
pub struct WinScreens;

impl ScreenSpace for WinScreens {
    fn contains(&self, x: f64, y: f64) -> bool {
        let pt = POINT {
            x: x.floor() as i32,
            y: y.floor() as i32,
        };
        // SAFETY: 値で渡した点のモニターを調べるだけのAPI。
        !unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONULL) }.is_invalid()
    }

    fn window_point(&self, window: (f64, f64), scale: f64, client: (f64, f64)) -> (f64, f64) {
        super::pixels_from_window(window, scale, client)
    }
}

/// 高分解能の待機可能タイマーを使う時計。
/// 既定のタイマー分解能（約15.6ms）では10msの間隔を守れないため。
pub struct WinClock {
    origin: Instant,
}

impl WinClock {
    pub fn new() -> Self {
        Self {
            origin: Instant::now(),
        }
    }
}

/// 停止要求を確かめる間隔。
const SLICE: Duration = Duration::from_millis(20);

struct Timer(HANDLE);

impl Drop for Timer {
    fn drop(&mut self) {
        // SAFETY: CreateWaitableTimerExW で得たハンドル。
        let _ = unsafe { CloseHandle(self.0) };
    }
}

impl Clock for WinClock {
    fn now(&self) -> Duration {
        self.origin.elapsed()
    }

    fn wait_until(&self, deadline: Duration, stop: &StopSignal) -> WaitResult {
        // SAFETY: 既定のセキュリティ属性と名前なしでタイマーを作る。
        let timer = unsafe {
            CreateWaitableTimerExW(
                None,
                None,
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS.0,
            )
        }
        .map(Timer);
        loop {
            if stop.is_requested() {
                return WaitResult::Stopped;
            }
            let now = self.now();
            if now >= deadline {
                return WaitResult::Elapsed;
            }
            let wait = (deadline - now).min(SLICE);
            match &timer {
                Ok(t) => {
                    // 相対時間は100ナノ秒単位の負の値。
                    let due = -((wait.as_nanos() / 100).max(1) as i64);
                    // SAFETY: 有効なタイマーハンドルに、期限だけを設定する。
                    let ok = unsafe { SetWaitableTimer(t.0, &due, 0, None, None, false) }.is_ok();
                    if ok {
                        // SAFETY: 有効なハンドルを待つ。
                        unsafe { WaitForSingleObject(t.0, INFINITE) };
                    } else if stop.wait_for(wait) {
                        return WaitResult::Stopped;
                    }
                }
                Err(_) => {
                    if stop.wait_for(wait) {
                        return WaitResult::Stopped;
                    }
                }
            }
        }
    }
}

pub struct WinLocale;
impl super::LocaleProvider for WinLocale {
    fn locale(&self) -> Option<String> {
        sys_locale::get_locale()
    }
}
