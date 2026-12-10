//! Tauriとの接続。UI・メニューバー・ホットキーからの操作を同じ `AppCore` へ渡す。
mod commands;
mod hotkey;
mod picker;
mod tray;
mod updater;

use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager, RunEvent, WindowEvent};

use crate::app::{AppCore, Parts};
use crate::automation::error::AppError;
use crate::automation::runner::RunState;
use crate::platform;
use crate::settings::SettingsStore;

pub use hotkey::HotkeyStatus;

/// 連打中の `run-state` を送る最短の間隔。
const PROGRESS_INTERVAL: Duration = Duration::from_millis(250);

pub struct Desktop {
    pub core: AppCore,
    pub system_locale: Option<String>,
    pub picker_setup: Mutex<()>,
    pub hotkey_status: Mutex<HotkeyStatus>,
    /// キーの記録中で、ホットキーの登録を外しているか。
    pub hotkey_suspended: Mutex<bool>,
}

/// メイン画面を表示して前面に出す。
pub fn show_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

/// 連打の開始・停止。メニューバーとホットキーから呼ぶ。開始できなければメイン画面で理由を示す。
pub fn toggle_from_background(app: &AppHandle) {
    let desktop = app.state::<Desktop>();
    if let Err(error) = desktop.core.toggle() {
        show_main(app);
        emit_failed_start(app, error);
    }
}

/// 開始できなかった理由を、停止中の状態として画面へ送る。
pub fn emit_failed_start(app: &AppHandle, error: AppError) {
    let _ = app.emit(
        "run-state",
        RunState::Idle {
            last_error: Some(error),
        },
    );
}

fn run_state_listener(app: Arc<OnceLock<AppHandle>>) -> Arc<dyn Fn(&RunState) + Send + Sync> {
    let last = Mutex::new(Instant::now() - PROGRESS_INTERVAL);
    let last_kind = Mutex::new(String::new());
    Arc::new(move |state: &RunState| {
        let Some(app) = app.get() else { return };
        let kind = match state {
            RunState::Idle { .. } => "idle",
            RunState::Running { .. } => "running",
            RunState::Picking => "picking",
        };
        let changed = {
            let mut k = last_kind.lock().unwrap();
            let changed = *k != kind;
            *k = kind.to_string();
            changed
        };
        // 連打中の回数は間引き、状態が変わったときは必ず送る。
        if !changed {
            let mut l = last.lock().unwrap();
            if l.elapsed() < PROGRESS_INTERVAL {
                return;
            }
            *l = Instant::now();
        }
        let _ = app.emit("run-state", state);
        if changed {
            tray::update(app, state);
        }
    })
}

pub fn run() {
    let handle: Arc<OnceLock<AppHandle>> = Arc::default();
    let listener = run_state_listener(handle.clone());
    let app = tauri::Builder::default()
        .plugin(hotkey::plugin())
        .plugin(updater::plugin())
        .invoke_handler(commands::handler())
        .setup(move |app| {
            let _ = handle.set(app.handle().clone());
            let dir = app.path().app_config_dir()?;
            let (store, settings, notice) = SettingsStore::load(dir.join("settings.json"));
            let native = platform::native();
            let system_locale = native.locale.locale();
            let parts = Parts {
                sender: native.sender,
                permission: native.permission,
                screens: native.screens,
                clock: native.clock,
            };
            let core = AppCore::new(store, settings, notice, parts, listener.clone());
            let status = hotkey::register(app.handle(), None, &core.hotkey());
            app.manage(Desktop {
                core,
                system_locale,
                picker_setup: Mutex::new(()),
                hotkey_status: Mutex::new(status),
                hotkey_suspended: Mutex::new(false),
            });
            app.manage(updater::Updates::default());
            tray::create(app.handle())?;
            updater::check_on_startup(app.handle());
            Ok(())
        })
        .on_window_event(|window, event| {
            // メイン画面を閉じても常駐を続ける。
            if let WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    api.prevent_close();
                    let _ = window.hide();
                } else if picker::is_picker(window.label()) {
                    api.prevent_close();
                    picker::cancel(window.app_handle());
                }
            }
        })
        .build(tauri::generate_context!())
        .expect("LoopActを起動できませんでした");
    app.run(|app, event| {
        if let RunEvent::ExitRequested { .. } = event {
            if let Some(desktop) = app.try_state::<Desktop>() {
                desktop.core.shutdown();
            }
        }
    });
}
