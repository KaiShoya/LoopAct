//! アプリ内更新（`docs/03_spec/updater.md`）。
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::Serialize;
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use super::{tray, Desktop};
use crate::automation::error::{AppError, ErrorCode};
use crate::updates::{ensure_can_install, FAILED};

/// 起動してから自動で確認するまでの時間。
const STARTUP_DELAY: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Updates {
    pending: Mutex<Option<Update>>,
    installing: AtomicBool,
}

#[derive(Clone, Serialize)]
pub struct UpdateCheck {
    available: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    notes: Option<String>,
}

#[derive(Clone, Serialize)]
pub struct Available {
    version: String,
    notes: String,
}

#[derive(Clone, Serialize)]
pub struct Progress {
    downloaded: u64,
    total: Option<u64>,
}

fn failed<E: std::fmt::Display>(e: E) -> AppError {
    eprintln!("更新に失敗しました: {e}");
    AppError::new(ErrorCode::UpdateFailed, FAILED)
}

pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry, tauri_plugin_updater::Config> {
    tauri_plugin_updater::Builder::new().build()
}

/// 更新を確認し、あれば次の適用のために覚えておく。
pub async fn check(app: &AppHandle) -> Result<UpdateCheck, AppError> {
    let update = app
        .updater()
        .map_err(failed)?
        .check()
        .await
        .map_err(failed)?;
    let result = match &update {
        Some(u) => {
            tray::set_update(app, Some(&u.version));
            UpdateCheck {
                available: true,
                version: Some(u.version.clone()),
                notes: Some(u.body.clone().unwrap_or_default()),
            }
        }
        None => UpdateCheck {
            available: false,
            version: None,
            notes: None,
        },
    };
    *app.state::<Updates>().pending.lock().unwrap() = update;
    Ok(result)
}

/// 起動して少し待ってから1回確認する。失敗は画面に出さない。
pub fn check_on_startup(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(STARTUP_DELAY);
        if let Ok(UpdateCheck {
            available: true,
            version: Some(version),
            notes,
        }) = tauri::async_runtime::block_on(check(&app))
        {
            let _ = app.emit(
                "update-available",
                Available {
                    version,
                    notes: notes.unwrap_or_default(),
                },
            );
        }
    });
}

/// 取得して適用し、再起動する。
pub async fn install(app: &AppHandle, on_progress: Channel<Progress>) -> Result<(), AppError> {
    let desktop = app.state::<Desktop>();
    ensure_can_install(&desktop.core.run_state())?;
    let updates = app.state::<Updates>();
    if updates.installing.swap(true, Ordering::SeqCst) {
        return Err(AppError::new(
            ErrorCode::UpdateFailed,
            "更新を適用しています。",
        ));
    }
    let result = async {
        let pending = updates.pending.lock().unwrap().clone();
        let update = match pending {
            Some(u) => u,
            None => app
                .updater()
                .map_err(failed)?
                .check()
                .await
                .map_err(failed)?
                .ok_or_else(|| failed("適用できる更新がありません"))?,
        };
        let mut downloaded = 0u64;
        update
            .download_and_install(
                |chunk, total| {
                    downloaded += chunk as u64;
                    let _ = on_progress.send(Progress { downloaded, total });
                },
                || {},
            )
            .await
            .map_err(failed)
    }
    .await;
    if let Err(e) = result {
        updates.installing.store(false, Ordering::SeqCst);
        return Err(e);
    }
    desktop.core.shutdown();
    app.restart();
}
