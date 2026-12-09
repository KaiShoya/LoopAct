//! 画面・メニュー・ホットキーから呼ぶ操作をまとめた、Tauriに依存しない中核。
//! 設定の保存・連打の開始と停止・プリセットを扱い、OS依存の処理は `platform` のtraitで受け取る。
use std::sync::{Arc, Mutex};

use serde::Serialize;

use crate::automation::config::{
    validate, validate_hotkey, Action, ActionConfig, Hotkey, Issue, Position,
};
use crate::automation::error::{AppError, ErrorCode};
use crate::automation::presets::{self, Preset};
use crate::automation::runner::{prepare, RunState, Runner};
use crate::platform::{Clock, InputSender, PermissionChecker, ScreenSpace};
use crate::settings::{Language, LoadNotice, Settings, SettingsStore};

pub mod messages {
    pub const SAVE_FAILED: &str = "設定を保存できませんでした。";
    pub const RUNNING: &str = "連打中は変更できません。停止してから操作してください。";
}

/// 起動時に一度だけ画面へ知らせること。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StartupNotice {
    SettingsReset,
    NewerSettings,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub language: Language,
    pub config: ActionConfig,
    pub issues: Vec<Issue>,
    pub hotkey: Hotkey,
    pub presets: Vec<Preset>,
    pub run: RunState,
    pub permission: Permission,
    pub notice: Option<StartupNotice>,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct Permission {
    pub granted: bool,
}

pub struct AppCore {
    store: SettingsStore,
    settings: Mutex<Settings>,
    runner: Runner,
    permission: Box<dyn PermissionChecker>,
    screens: Box<dyn ScreenSpace>,
    notice: Option<StartupNotice>,
}

pub struct Parts {
    pub sender: Box<dyn InputSender>,
    pub permission: Box<dyn PermissionChecker>,
    pub screens: Box<dyn ScreenSpace>,
    pub clock: Arc<dyn Clock>,
}

impl AppCore {
    pub fn new(
        store: SettingsStore,
        settings: Settings,
        notice: Option<LoadNotice>,
        parts: Parts,
        on_run_state: Arc<dyn Fn(&RunState) + Send + Sync>,
    ) -> Self {
        let notice = notice.map(|n| match n {
            LoadNotice::Reset { .. } => StartupNotice::SettingsReset,
            LoadNotice::NewerVersion => StartupNotice::NewerSettings,
        });
        Self {
            store,
            settings: Mutex::new(settings),
            runner: Runner::new(parts.clock, parts.sender, on_run_state),
            permission: parts.permission,
            screens: parts.screens,
            notice,
        }
    }

    pub fn snapshot(&self) -> Snapshot {
        let s = self.settings.lock().unwrap();
        Snapshot {
            language: s.language,
            issues: validate(&s.config, &s.hotkey),
            config: s.config.clone(),
            hotkey: s.hotkey.clone(),
            presets: s.presets.clone(),
            run: self.runner.state(),
            permission: Permission {
                granted: self.permission.granted(),
            },
            notice: self.notice.clone(),
        }
    }

    pub fn run_state(&self) -> RunState {
        self.runner.state()
    }

    pub fn language(&self) -> Language {
        self.settings.lock().unwrap().language
    }

    pub fn set_language(&self, language: Language) -> Result<(), AppError> {
        self.update(|s| {
            s.language = language;
            Ok(())
        })
    }

    pub fn hotkey(&self) -> Hotkey {
        self.settings.lock().unwrap().hotkey.clone()
    }

    pub fn permission(&self) -> &dyn PermissionChecker {
        self.permission.as_ref()
    }

    pub fn screens(&self) -> &dyn ScreenSpace {
        self.screens.as_ref()
    }

    fn update<T>(
        &self,
        f: impl FnOnce(&mut Settings) -> Result<T, AppError>,
    ) -> Result<T, AppError> {
        let mut s = self.settings.lock().unwrap();
        let mut next = s.clone();
        let out = f(&mut next)?;
        self.store
            .save(&next)
            .map_err(|_| AppError::new(ErrorCode::Internal, messages::SAVE_FAILED))?;
        *s = next;
        Ok(out)
    }

    fn ensure_idle(&self) -> Result<(), AppError> {
        match self.runner.state() {
            RunState::Running { .. } => Err(AppError::new(ErrorCode::Internal, messages::RUNNING)),
            _ => Ok(()),
        }
    }

    /// 設定を保存し、検証結果を返す。検証に失敗した設定も保存する。
    /// 連打中に保存した設定は、次回の開始から使う。
    pub fn save_config(&self, config: ActionConfig) -> Result<Vec<Issue>, AppError> {
        self.update(|s| {
            s.config = config;
            Ok(validate(&s.config, &s.hotkey))
        })
    }

    /// ホットキーを保存する。登録はTauri側で行い、成功してから呼ぶ。
    pub fn set_hotkey(&self, hotkey: Hotkey) -> Result<(), AppError> {
        validate_hotkey(&hotkey).map_err(|m| AppError::new(ErrorCode::HotkeyInvalid, m))?;
        self.update(|s| {
            s.hotkey = hotkey;
            Ok(())
        })
    }

    /// 停止中なら開始し、連打中なら停止する。
    pub fn toggle(&self) -> Result<RunState, AppError> {
        if let RunState::Running { .. } = self.runner.state() {
            self.runner.stop();
            return Ok(self.runner.state());
        }
        let plan = {
            let s = self.settings.lock().unwrap();
            prepare(
                &s.config,
                &s.hotkey,
                self.permission.as_ref(),
                self.screens.as_ref(),
            )?
        };
        self.runner.start(plan)?;
        Ok(self.runner.state())
    }

    pub fn stop(&self) -> RunState {
        self.runner.stop();
        self.runner.state()
    }

    /// アプリ終了時。連打中なら止めてから戻る。
    pub fn shutdown(&self) {
        self.runner.stop_and_wait();
    }

    pub fn begin_pick(&self) -> Result<(), AppError> {
        self.runner.set_picking(true)
    }

    pub fn end_pick(&self) {
        let _ = self.runner.set_picking(false);
    }

    /// 座標指定の結果を「座標を指定」の設定として保存する。
    pub fn set_fixed_position(&self, x: f64, y: f64) -> Result<ActionConfig, AppError> {
        self.end_pick();
        self.update(|s| {
            if let Action::Click { position, .. } = &mut s.config.action {
                *position = Position::Fixed {
                    x: Some(x.round()),
                    y: Some(y.round()),
                };
            }
            Ok(s.config.clone())
        })
    }

    pub fn save_preset(&self, name: &str) -> Result<Vec<Preset>, AppError> {
        self.update(|s| {
            let config = s.config.clone();
            presets::save(&mut s.presets, name, &config)?;
            Ok(s.presets.clone())
        })
    }

    pub fn apply_preset(&self, id: &str) -> Result<ActionConfig, AppError> {
        self.ensure_idle()?;
        self.update(|s| {
            s.config = presets::find(&s.presets, id)?.config.clone();
            Ok(s.config.clone())
        })
    }

    pub fn rename_preset(&self, id: &str, name: &str) -> Result<Vec<Preset>, AppError> {
        self.update(|s| {
            presets::rename(&mut s.presets, id, name)?;
            Ok(s.presets.clone())
        })
    }

    pub fn delete_preset(&self, id: &str) -> Result<Vec<Preset>, AppError> {
        self.update(|s| {
            presets::delete(&mut s.presets, id)?;
            Ok(s.presets.clone())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automation::config::{ClickCount, MouseButton, StopCondition};
    use crate::platform::fake::{FakeClock, FakePermission, FakeScreens, FakeSender};
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime, UNIX_EPOCH};

    struct Env {
        core: AppCore,
        dir: PathBuf,
        sent: Arc<Mutex<Vec<(Duration, crate::automation::input::Input)>>>,
    }

    impl Drop for Env {
        fn drop(&mut self) {
            self.core.shutdown();
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn env(granted: bool) -> Env {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!(
            "loopact-app-{nanos}-{:?}",
            std::thread::current().id()
        ));
        let (store, settings, notice) = SettingsStore::load(dir.join("settings.json"));
        let clock = FakeClock::new();
        let sender = FakeSender::new(clock.clone());
        let sent = sender.sent.clone();
        let parts = Parts {
            sender: Box::new(sender),
            permission: Box::new(FakePermission(granted)),
            screens: Box::new(FakeScreens(vec![(0.0, 0.0, 1800.0, 1169.0)])),
            clock,
        };
        Env {
            core: AppCore::new(store, settings, notice, parts, Arc::new(|_: &RunState| {})),
            dir,
            sent,
        }
    }

    fn wait_idle(core: &AppCore) {
        for _ in 0..500 {
            if matches!(core.run_state(), RunState::Idle { .. }) {
                return;
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        panic!("停止しない");
    }

    fn reload(e: &Env) -> Settings {
        SettingsStore::load(e.dir.join("settings.json")).1
    }

    #[test]
    fn 検証に失敗した設定も保存して問題を返す() {
        let e = env(true);
        let bad = ActionConfig {
            interval_ms: 3.0,
            ..ActionConfig::default()
        };
        let issues = e.core.save_config(bad.clone()).unwrap();
        assert_eq!(issues[0].field, "intervalMs");
        assert_eq!(reload(&e).config, bad);
        assert_eq!(e.core.snapshot().issues, issues);
        assert_eq!(e.core.toggle().unwrap_err().code, ErrorCode::InvalidConfig);
    }

    #[test]
    fn 権限がなければ開始しない() {
        let e = env(false);
        assert_eq!(
            e.core.toggle().unwrap_err().code,
            ErrorCode::PermissionRequired
        );
        assert!(!e.core.snapshot().permission.granted);
    }

    #[test]
    fn 開始して回数で止まる() {
        let e = env(true);
        let c = ActionConfig {
            stop: StopCondition::Count { count: 3.0 },
            ..ActionConfig::default()
        };
        e.core.save_config(c).unwrap();
        assert!(matches!(e.core.toggle().unwrap(), RunState::Running { .. }));
        wait_idle(&e.core);
        assert_eq!(e.sent.lock().unwrap().len(), 3);
    }

    #[test]
    fn 座標指定の結果を保存する() {
        let e = env(true);
        e.core.begin_pick().unwrap();
        assert_eq!(e.core.run_state(), RunState::Picking);
        let c = e.core.set_fixed_position(1240.4, 679.6).unwrap();
        assert_eq!(
            c.action,
            Action::Click {
                button: MouseButton::Left,
                clicks: ClickCount::Single,
                position: Position::Fixed {
                    x: Some(1240.0),
                    y: Some(680.0)
                }
            }
        );
        assert_eq!(e.core.run_state(), RunState::idle());
        assert_eq!(reload(&e).config, c);
    }

    #[test]
    fn ホットキーは使えるキーだけ保存する() {
        let e = env(true);
        assert_eq!(
            e.core
                .set_hotkey(Hotkey {
                    key: "KeyA".into(),
                    modifiers: vec![]
                })
                .unwrap_err()
                .code,
            ErrorCode::HotkeyInvalid
        );
        assert_eq!(e.core.hotkey().key, "F6");
        e.core
            .set_hotkey(Hotkey {
                key: "F8".into(),
                modifiers: vec![],
            })
            .unwrap();
        assert_eq!(reload(&e).hotkey.key, "F8");
    }

    #[test]
    fn プリセットの保存と適用() {
        let e = env(true);
        let c = ActionConfig {
            interval_ms: 250.0,
            ..ActionConfig::default()
        };
        e.core.save_config(c.clone()).unwrap();
        let ps = e.core.save_preset("A").unwrap();
        e.core.save_config(ActionConfig::default()).unwrap();
        assert_eq!(e.core.apply_preset(&ps[0].id).unwrap(), c);
        assert_eq!(reload(&e).config, c);
        let ps = e.core.rename_preset(&ps[0].id, "B").unwrap();
        assert_eq!(ps[0].name, "B");
        assert!(e.core.delete_preset(&ps[0].id).unwrap().is_empty());
        assert!(reload(&e).presets.is_empty());
    }

    #[test]
    fn 言語を保存して実行設定とプリセットを保つ() {
        let e = env(true);
        e.core.save_preset("自分の設定").unwrap();
        e.core.set_language(Language::En).unwrap();
        assert_eq!(reload(&e).language, Language::En);
        assert_eq!(e.core.snapshot().presets[0].name, "自分の設定");
        assert_eq!(e.core.snapshot().config, ActionConfig::default());
    }

    #[test]
    fn 保存に失敗したら変更しない() {
        let e = env(true);
        std::fs::create_dir_all(e.dir.join("settings.json")).unwrap(); // 置き換え先がディレクトリ
        assert_eq!(
            e.core.save_preset("A").unwrap_err().message,
            messages::SAVE_FAILED
        );
        assert!(e.core.snapshot().presets.is_empty());
        assert!(e.core.set_language(Language::En).is_err());
        assert_eq!(e.core.snapshot().language, Language::System);
    }
}
