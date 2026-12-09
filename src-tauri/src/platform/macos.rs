//! macOSの実装。マウスはCGEvent、キーはenigo（`docs/04_decisions/2026-12-09-input-backends.md`）。
use core_graphics::display::CGDisplay;
use core_graphics::event::{CGEvent, CGEventTapLocation, CGEventType, CGMouseButton, EventField};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};
use core_graphics::geometry::CGPoint;
use enigo::{Direction, Enigo, Key, Keyboard, Settings};

use super::{keymap, InputSender, PermissionChecker, ScreenSpace, SendError};
use crate::automation::config::{Modifier, MouseButton};
use crate::automation::input::Input;

#[link(name = "ApplicationServices", kind = "framework")]
extern "C" {
    fn AXIsProcessTrusted() -> bool;
}

fn err(what: &str) -> SendError {
    SendError(format!("macOS: {what}"))
}

pub struct MacSender {
    enigo: Option<Enigo>,
}

impl MacSender {
    pub fn new() -> Self {
        Self { enigo: None }
    }

    fn enigo(&mut self) -> Result<&mut Enigo, SendError> {
        if self.enigo.is_none() {
            let settings = Settings {
                open_prompt_to_get_permissions: false,
                ..Settings::default()
            };
            self.enigo = Some(Enigo::new(&settings).map_err(|_| err("enigoを初期化できない"))?);
        }
        Ok(self.enigo.as_mut().expect("初期化済み"))
    }

    fn click(button: MouseButton, double: bool, at: Option<(f64, f64)>) -> Result<(), SendError> {
        let source = || {
            CGEventSource::new(CGEventSourceStateID::HIDSystemState)
                .map_err(|_| err("イベントソース"))
        };
        let position = match at {
            Some((x, y)) => CGPoint::new(x, y),
            None => CGEvent::new(source()?)
                .map_err(|_| err("カーソル位置"))?
                .location(),
        };
        let (down, up, cg_button) = match button {
            MouseButton::Left => (
                CGEventType::LeftMouseDown,
                CGEventType::LeftMouseUp,
                CGMouseButton::Left,
            ),
            MouseButton::Right => (
                CGEventType::RightMouseDown,
                CGEventType::RightMouseUp,
                CGMouseButton::Right,
            ),
            MouseButton::Middle => (
                CGEventType::OtherMouseDown,
                CGEventType::OtherMouseUp,
                CGMouseButton::Center,
            ),
        };
        let event = |kind| {
            CGEvent::new_mouse_event(source()?, kind, position, cg_button)
                .map_err(|_| err("マウスイベント"))
        };
        if at.is_some() {
            event(CGEventType::MouseMoved)?.post(CGEventTapLocation::HID);
        }
        // クリック回数を明示し、前回の送信からの続きとして数えさせない。
        for state in 1..=(if double { 2 } else { 1 }) {
            let (d, u) = (event(down)?, event(up)?);
            d.set_integer_value_field(EventField::MOUSE_EVENT_CLICK_STATE, state);
            u.set_integer_value_field(EventField::MOUSE_EVENT_CLICK_STATE, state);
            d.post(CGEventTapLocation::HID);
            u.post(CGEventTapLocation::HID);
        }
        Ok(())
    }

    fn key(&mut self, code: &str, modifiers: &[Modifier]) -> Result<(), SendError> {
        let keycode = keymap::mac_keycode(code).ok_or_else(|| err("対応表にないキー"))?;
        let enigo = self.enigo()?;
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
        if result.is_ok() && enigo.raw(keycode, Direction::Click).is_err() {
            result = Err(err("キーを送れない"));
        }
        // 失敗しても押した修飾キーは逆順に離す。
        for m in pressed.iter().rev() {
            if enigo.key(*m, Direction::Release).is_err() && result.is_ok() {
                result = Err(err("修飾キーを離せない"));
            }
        }
        result
    }
}

impl InputSender for MacSender {
    fn send(&mut self, input: &Input) -> Result<(), SendError> {
        match input {
            Input::Click { button, double, at } => Self::click(*button, *double, *at),
            Input::Key { key, modifiers } => self.key(key, modifiers),
        }
    }
}

pub struct MacPermission;

impl PermissionChecker for MacPermission {
    fn granted(&self) -> bool {
        // SAFETY: 引数を取らず、プロセスの状態を返すだけのAPI。
        unsafe { AXIsProcessTrusted() }
    }

    fn open_settings(&self) -> Result<(), String> {
        std::process::Command::new("open")
            .arg("x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility")
            .status()
            .map_err(|e| e.to_string())
            .and_then(|s| {
                if s.success() {
                    Ok(())
                } else {
                    Err(format!("open: {s}"))
                }
            })
    }
}

/// グローバル表示座標（ポイント）。
pub struct MacScreens;

impl ScreenSpace for MacScreens {
    fn contains(&self, x: f64, y: f64) -> bool {
        CGDisplay::active_displays()
            .unwrap_or_default()
            .into_iter()
            .any(|id| {
                let b = CGDisplay::new(id).bounds();
                x >= b.origin.x
                    && x < b.origin.x + b.size.width
                    && y >= b.origin.y
                    && y < b.origin.y + b.size.height
            })
    }

    fn window_point(&self, window: (f64, f64), scale: f64, client: (f64, f64)) -> (f64, f64) {
        super::points_from_window(window, scale, client)
    }
}

pub struct MacLocale;
impl super::LocaleProvider for MacLocale {
    fn locale(&self) -> Option<String> {
        sys_locale::get_locale()
    }
}
