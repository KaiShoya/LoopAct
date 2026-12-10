//! 座標指定オーバーレイ（`docs/03_spec/screens/point-picker.md`）。ディスプレイごとに1枚表示する。
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
};

use super::{emit_failed_start, show_main, Desktop};
use crate::automation::error::{AppError, ErrorCode};
use crate::automation::runner::{messages, RunState};

const LABEL_PREFIX: &str = "picker-";

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum PickResult {
    Point { x: f64, y: f64 },
    Cancelled { cancelled: bool },
}

pub fn is_picker(label: &str) -> bool {
    label.starts_with(LABEL_PREFIX)
}

pub fn begin(app: &AppHandle) -> Result<(), AppError> {
    let desktop = app.state::<Desktop>();
    let _setup = desktop
        .picker_setup
        .try_lock()
        .map_err(|_| AppError::new(ErrorCode::Picking, messages::PICKING))?;
    desktop.core.begin_pick()?;
    let result = open_overlays(app, &desktop);
    if result.is_err() || desktop.core.run_state() != RunState::Picking {
        cancel(app);
    }
    result
}

fn open_overlays(app: &AppHandle, desktop: &Desktop) -> Result<(), AppError> {
    let unavailable = || {
        AppError::new(
            ErrorCode::Internal,
            "座標指定の画面を表示できませんでした。",
        )
    };
    let internal = |_| unavailable();
    let main = app.get_webview_window("main").ok_or_else(unavailable)?;
    let monitors = app.available_monitors().map_err(internal)?;
    if monitors.is_empty() {
        return Err(unavailable());
    }
    let mut overlays = Vec::with_capacity(monitors.len());
    for (i, monitor) in monitors.iter().enumerate() {
        if desktop.core.run_state() != RunState::Picking {
            return Ok(());
        }
        let window = WebviewWindowBuilder::new(
            app,
            format!("{LABEL_PREFIX}{i}"),
            WebviewUrl::App("index.html#picker".into()),
        )
        .title(
            if desktop
                .core
                .language()
                .resolve(desktop.system_locale.as_deref())
                == "ja"
            {
                "LoopAct 座標指定"
            } else {
                "LoopAct — Pick a position"
            },
        )
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .visible(false)
        .build()
        .map_err(internal)?;
        let pos: PhysicalPosition<i32> = *monitor.position();
        let size: PhysicalSize<u32> = *monitor.size();
        window.set_position(pos).map_err(internal)?;
        window.set_size(size).map_err(internal)?;
        overlays.push(window);
    }
    // 作成やサイズ設定に失敗したときに、操作できる画面が消えないようにする。
    if desktop.core.run_state() != RunState::Picking {
        return Ok(());
    }
    for window in &overlays {
        window.show().map_err(internal)?;
    }
    main.hide().map_err(internal)?;
    let _ = overlays[0].set_focus();
    Ok(())
}

fn close_all(app: &AppHandle) {
    show_main(app);
    for (label, window) in app.webview_windows() {
        if is_picker(&label) {
            let _ = window.destroy();
        }
    }
}

/// オーバーレイ上のクリック位置を画面座標にして保存する。
pub fn pick(app: &AppHandle, window: &tauri::Window, client: (f64, f64)) -> Result<(), AppError> {
    let desktop = app.state::<Desktop>();
    if !is_picker(window.label()) || desktop.core.run_state() != RunState::Picking {
        return Ok(());
    }
    let position = (|| {
        let outer = window.outer_position()?;
        let scale = window.scale_factor()?;
        Ok::<_, tauri::Error>(desktop.core.screens().window_point(
            (outer.x as f64, outer.y as f64),
            scale,
            client,
        ))
    })();
    let (x, y) = match position {
        Ok(position) => position,
        Err(_) => {
            let error = AppError::new(ErrorCode::Internal, "クリック位置を読み取れませんでした。");
            cancel(app);
            emit_failed_start(app, error.clone());
            return Err(error);
        }
    };
    let result = desktop.core.set_fixed_position(x, y);
    close_all(app);
    let config = result.inspect_err(|error| emit_failed_start(app, error.clone()))?;
    let _ = app.emit("config", &config);
    let _ = app.emit(
        "pick-result",
        PickResult::Point {
            x: x.round(),
            y: y.round(),
        },
    );
    Ok(())
}

pub fn cancel(app: &AppHandle) {
    app.state::<Desktop>().core.end_pick();
    close_all(app);
    let _ = app.emit("pick-result", PickResult::Cancelled { cancelled: true });
}
