//! メニューバー／通知領域（`docs/03_spec/screens/tray.md`）。
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Emitter, Manager};

use super::{show_main, toggle_from_background, Desktop};
use crate::automation::runner::RunState;

const TRAY_ID: &str = "main";
const IDLE_ICON: &[u8] = include_bytes!("../../icons/tray-idle.png");
const RUNNING_ICON: &[u8] = include_bytes!("../../icons/tray-running.png");

struct TrayItems {
    toggle: MenuItem<tauri::Wry>,
    update: MenuItem<tauri::Wry>,
}

fn accelerator(app: &AppHandle) -> String {
    let hk = app.state::<Desktop>().core.hotkey();
    let mut parts: Vec<&str> = hk
        .modifiers
        .iter()
        .map(|m| match m {
            crate::automation::config::Modifier::Ctrl => "Ctrl",
            crate::automation::config::Modifier::Shift => "Shift",
            crate::automation::config::Modifier::Alt => "Alt",
            crate::automation::config::Modifier::Meta => "Super",
        })
        .collect();
    let key = hk
        .key
        .strip_prefix("Key")
        .or_else(|| hk.key.strip_prefix("Digit"))
        .unwrap_or(&hk.key)
        .to_string();
    parts.push(&key);
    parts.join("+")
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let acc = accelerator(app);
    let toggle = MenuItem::with_id(app, "toggle", "開始", true, Some(acc.as_str()))?;
    let open = MenuItem::with_id(app, "open", "設定を開く", true, None::<&str>)?;
    let update = MenuItem::with_id(app, "update", "アップデートを確認", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "LoopAct を終了", true, Some("CmdOrCtrl+Q"))?;
    let menu = Menu::with_items(
        app,
        &[
            &toggle,
            &open,
            &update,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )?;
    TrayIconBuilder::with_id(TRAY_ID)
        .icon_templated(Image::from_bytes(IDLE_ICON)?)
        .tooltip("LoopAct（停止中）")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "toggle" => toggle_from_background(app),
            "open" => show_main(app),
            // 確認の結果はメイン画面に出す。
            "update" => {
                show_main(app);
                let _ = app.emit_to("main", "update-check-requested", ());
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    app.manage(TrayItems { toggle, update });
    Ok(())
}

/// 状態に合わせてアイコン・ツールチップ・1行目を変える。
pub fn update(app: &AppHandle, state: &RunState) {
    let running = matches!(state, RunState::Running { .. });
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        if let Ok(icon) = Image::from_bytes(if running { RUNNING_ICON } else { IDLE_ICON }) {
            let _ = tray.set_icon_templated(Some(icon));
        }
        let _ = tray.set_tooltip(Some(if running {
            "LoopAct（連打中）"
        } else {
            "LoopAct（停止中）"
        }));
    }
    if let Some(items) = app.try_state::<TrayItems>() {
        let _ = items.toggle.set_text(if running { "停止" } else { "開始" });
    }
}

/// ホットキーを変えたときに、メニューの表示を合わせる。
pub fn refresh_accelerator(app: &AppHandle) {
    if let Some(items) = app.try_state::<TrayItems>() {
        let _ = items
            .toggle
            .set_accelerator(Some(accelerator(app).as_str()));
    }
}

/// 更新があるときは3行目に版を出す。
pub fn set_update(app: &AppHandle, version: Option<&str>) {
    if let Some(items) = app.try_state::<TrayItems>() {
        let text = match version {
            Some(v) => format!("v{v} に更新…"),
            None => "アップデートを確認".to_string(),
        };
        let _ = items.update.set_text(text);
    }
}
