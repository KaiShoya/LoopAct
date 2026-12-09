//! グローバルホットキー（`docs/03_spec/platform.md#ホットキーの重複`）。
use std::str::FromStr;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

use super::{picker, toggle_from_background, Desktop};
use crate::automation::config::{Hotkey, Modifier};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum HotkeyStatus {
    Registered,
    Failed { reason: FailReason },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum FailReason {
    AlreadyRegistered,
    Other,
}

pub fn plugin<R: Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state != ShortcutState::Pressed {
                return;
            }
            let app = app.app_handle().clone();
            let Some(app) = as_wry(&app) else { return };
            on_pressed(app);
        })
        .build()
}

/// ホットキーはメインのランタイムでだけ使う。
fn as_wry<R: Runtime>(app: &AppHandle<R>) -> Option<&AppHandle> {
    (app as &dyn std::any::Any).downcast_ref::<AppHandle>()
}

fn on_pressed(app: &AppHandle) {
    let desktop = app.state::<Desktop>();
    if matches!(
        desktop.core.run_state(),
        crate::automation::runner::RunState::Picking
    ) {
        // 座標指定中は取り消しとして扱い、連打は開始しない。
        picker::cancel(app);
        return;
    }
    toggle_from_background(app);
}

pub fn shortcut(hotkey: &Hotkey) -> Option<Shortcut> {
    let code = Code::from_str(&hotkey.key).ok()?;
    let mut mods = Modifiers::empty();
    for m in &hotkey.modifiers {
        mods |= match m {
            Modifier::Ctrl => Modifiers::CONTROL,
            Modifier::Shift => Modifiers::SHIFT,
            Modifier::Alt => Modifiers::ALT,
            Modifier::Meta => Modifiers::META,
        };
    }
    Some(Shortcut::new(Some(mods), code))
}

/// `next` を登録する。`previous` が登録済みなら先に外す。
pub fn register(app: &AppHandle, previous: Option<&Hotkey>, next: &Hotkey) -> HotkeyStatus {
    let gs = app.global_shortcut();
    if let Some(prev) = previous.and_then(shortcut) {
        let _ = gs.unregister(prev);
    }
    let Some(sc) = shortcut(next) else {
        return HotkeyStatus::Failed {
            reason: FailReason::Other,
        };
    };
    match gs.register(sc) {
        Ok(()) => HotkeyStatus::Registered,
        Err(e) if e.to_string().contains("already registered") => HotkeyStatus::Failed {
            reason: FailReason::AlreadyRegistered,
        },
        Err(_) => HotkeyStatus::Failed {
            reason: FailReason::Other,
        },
    }
}

pub fn emit_status(app: &AppHandle, status: &HotkeyStatus) {
    let _ = app.emit("hotkey-status", status);
}

/// キーの記録中はホットキーの登録を外し、終わったら登録し直す（`docs/03_spec/platform.md#キーの記録中のホットキー`）。
pub fn suspend(app: &AppHandle, suspended: bool) -> HotkeyStatus {
    let desktop = app.state::<Desktop>();
    let mut flag = desktop.hotkey_suspended.lock().unwrap();
    let current = desktop.core.hotkey();
    if *flag == suspended {
        return desktop.hotkey_status.lock().unwrap().clone();
    }
    *flag = suspended;
    if suspended {
        if let Some(sc) = shortcut(&current) {
            let _ = app.global_shortcut().unregister(sc);
        }
        return desktop.hotkey_status.lock().unwrap().clone();
    }
    let status = register(app, None, &current);
    let changed = {
        let mut st = desktop.hotkey_status.lock().unwrap();
        let changed = *st != status;
        *st = status.clone();
        changed
    };
    if changed {
        emit_status(app, &status);
    }
    status
}
