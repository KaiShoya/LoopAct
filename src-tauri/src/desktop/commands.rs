//! 画面から呼ぶTauriコマンド（`docs/03_spec/commands.md`）。
use serde::Serialize;
use tauri::{AppHandle, State};

use super::hotkey::{self, HotkeyStatus};
use super::updater::{self, Progress, UpdateCheck};
use super::{picker, tray, Desktop};
use crate::app::Snapshot;
use crate::automation::config::{validate_hotkey, ActionConfig, Hotkey, Issue};
use crate::automation::error::{AppError, ErrorCode};
use crate::automation::presets::Preset;
use crate::automation::runner::RunState;
use crate::settings::Language;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppState {
    #[serde(flatten)]
    snapshot: Snapshot,
    hotkey_status: HotkeyStatus,
    version: String,
    locale: String,
}

#[derive(Serialize)]
pub struct Saved {
    issues: Vec<Issue>,
}

#[derive(Serialize)]
pub struct Permission {
    granted: bool,
}

#[tauri::command]
fn get_state(app: AppHandle, desktop: State<Desktop>) -> AppState {
    let snapshot = desktop.core.snapshot();
    AppState {
        locale: snapshot
            .language
            .resolve(desktop.system_locale.as_deref())
            .into(),
        snapshot,
        hotkey_status: desktop.hotkey_status.lock().unwrap().clone(),
        version: app.package_info().version.to_string(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LanguageState {
    language: Language,
    locale: String,
}

#[tauri::command]
fn set_language(
    app: AppHandle,
    desktop: State<Desktop>,
    language: Language,
) -> Result<LanguageState, AppError> {
    desktop.core.set_language(language)?;
    tray::refresh_language(&app);
    Ok(LanguageState {
        language,
        locale: language.resolve(desktop.system_locale.as_deref()).into(),
    })
}

#[tauri::command]
fn save_config(desktop: State<Desktop>, config: ActionConfig) -> Result<Saved, AppError> {
    desktop
        .core
        .save_config(config)
        .map(|issues| Saved { issues })
}

/// 登録できたときだけ保存する。失敗したら元のホットキーを登録し直す。
#[tauri::command]
fn set_hotkey(
    app: AppHandle,
    desktop: State<Desktop>,
    hotkey: Hotkey,
) -> Result<HotkeyStatus, AppError> {
    validate_hotkey(&hotkey).map_err(|m| AppError::new(ErrorCode::HotkeyInvalid, m))?;
    // 新しいホットキーか元のホットキーを登録するので、記録中の一時停止もここで終わる。
    *desktop.hotkey_suspended.lock().unwrap() = false;
    let previous = desktop.core.hotkey();
    let status = hotkey::register(&app, Some(&previous), &hotkey);
    if status == HotkeyStatus::Registered {
        desktop.core.set_hotkey(hotkey)?;
        tray::refresh_accelerator(&app);
    } else {
        hotkey::register(&app, None, &previous);
    }
    *desktop.hotkey_status.lock().unwrap() = status.clone();
    hotkey::emit_status(&app, &status);
    Ok(status)
}

#[tauri::command]
fn suspend_hotkey(app: AppHandle, suspended: bool) -> HotkeyStatus {
    hotkey::suspend(&app, suspended)
}

#[tauri::command]
fn toggle_run(desktop: State<Desktop>) -> Result<RunState, AppError> {
    desktop.core.toggle()
}

#[tauri::command]
fn stop_run(desktop: State<Desktop>) -> RunState {
    desktop.core.stop()
}

// WindowsのWebView2は、同期コマンド内でウィンドウを作るとデッドロックする。
#[tauri::command]
async fn begin_pick(app: AppHandle) -> Result<(), AppError> {
    picker::begin(&app)
}

#[tauri::command]
fn pick_point(app: AppHandle, window: tauri::Window, x: f64, y: f64) -> Result<(), AppError> {
    picker::pick(&app, &window, (x, y))
}

#[tauri::command]
fn cancel_pick(app: AppHandle) {
    picker::cancel(&app);
}

#[tauri::command]
fn save_preset(desktop: State<Desktop>, name: String) -> Result<Vec<Preset>, AppError> {
    desktop.core.save_preset(&name)
}

#[tauri::command]
fn apply_preset(desktop: State<Desktop>, id: String) -> Result<ActionConfig, AppError> {
    desktop.core.apply_preset(&id)
}

#[tauri::command]
fn rename_preset(
    desktop: State<Desktop>,
    id: String,
    name: String,
) -> Result<Vec<Preset>, AppError> {
    desktop.core.rename_preset(&id, &name)
}

#[tauri::command]
fn delete_preset(desktop: State<Desktop>, id: String) -> Result<Vec<Preset>, AppError> {
    desktop.core.delete_preset(&id)
}

#[tauri::command]
fn check_permission(desktop: State<Desktop>) -> Permission {
    Permission {
        granted: desktop.core.permission().granted(),
    }
}

#[tauri::command]
fn open_permission_settings(desktop: State<Desktop>) -> Result<(), AppError> {
    desktop
        .core
        .permission()
        .open_settings()
        .map_err(|_| AppError::new(ErrorCode::Internal, "システム設定を開けませんでした。"))
}

#[tauri::command]
async fn check_update(app: AppHandle) -> Result<UpdateCheck, AppError> {
    updater::check(&app).await
}

#[tauri::command]
async fn install_update(
    app: AppHandle,
    on_progress: tauri::ipc::Channel<Progress>,
) -> Result<(), AppError> {
    updater::install(&app, on_progress).await
}

pub fn handler() -> impl Fn(tauri::ipc::Invoke) -> bool + Send + Sync + 'static {
    tauri::generate_handler![
        get_state,
        set_language,
        save_config,
        set_hotkey,
        suspend_hotkey,
        toggle_run,
        stop_run,
        begin_pick,
        pick_point,
        cancel_pick,
        save_preset,
        apply_preset,
        rename_preset,
        delete_preset,
        check_permission,
        open_permission_settings,
        check_update,
        install_update,
    ]
}
