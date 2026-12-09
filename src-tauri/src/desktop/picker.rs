//! 座標指定オーバーレイ（`docs/03_spec/screens/point-picker.md`）。ディスプレイごとに1枚表示する。
use serde::Serialize;
use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindowBuilder,
};

use super::{show_main, Desktop};
use crate::automation::error::{AppError, ErrorCode};

const LABEL_PREFIX: &str = "picker-";

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
pub enum PickResult {
    Point { x: f64, y: f64 },
    Cancelled { cancelled: bool },
}

pub fn begin(app: &AppHandle) -> Result<(), AppError> {
    let desktop = app.state::<Desktop>();
    desktop.core.begin_pick()?;
    let internal = |_| {
        AppError::new(
            ErrorCode::Internal,
            "座標指定の画面を表示できませんでした。",
        )
    };
    let monitors = app.available_monitors().map_err(internal)?;
    if let Some(main) = app.get_webview_window("main") {
        let _ = main.hide();
    }
    for (i, monitor) in monitors.iter().enumerate() {
        let built = WebviewWindowBuilder::new(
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
        .build();
        let window = match built {
            Ok(w) => w,
            Err(e) => {
                cancel(app);
                return Err(internal(e));
            }
        };
        let pos: PhysicalPosition<i32> = *monitor.position();
        let size: PhysicalSize<u32> = *monitor.size();
        let _ = window.set_position(pos);
        let _ = window.set_size(size);
        let _ = window.show();
    }
    if let Some(first) = app.get_webview_window(&format!("{LABEL_PREFIX}0")) {
        let _ = first.set_focus();
    }
    Ok(())
}

fn close_all(app: &AppHandle) {
    for (label, window) in app.webview_windows() {
        if label.starts_with(LABEL_PREFIX) {
            let _ = window.destroy();
        }
    }
    show_main(app);
}

/// オーバーレイ上のクリック位置を画面座標にして保存する。
pub fn pick(app: &AppHandle, window: &tauri::Window, client: (f64, f64)) -> Result<(), AppError> {
    let desktop = app.state::<Desktop>();
    let internal = |_| AppError::new(ErrorCode::Internal, "クリック位置を読み取れませんでした。");
    let outer = window.outer_position().map_err(internal)?;
    let scale = window.scale_factor().map_err(internal)?;
    let (x, y) =
        desktop
            .core
            .screens()
            .window_point((outer.x as f64, outer.y as f64), scale, client);
    let result = desktop.core.set_fixed_position(x, y);
    close_all(app);
    let config = result?;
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
