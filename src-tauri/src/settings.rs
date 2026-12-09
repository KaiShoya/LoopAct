//! 設定ファイルの読み書き（`docs/03_spec/settings.md`）。Tauriに依存しない。
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::automation::config::{ActionConfig, Hotkey};
use crate::automation::presets::Preset;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    System,
    Ja,
    En,
}

impl Language {
    pub fn resolve(self, system: Option<&str>) -> &'static str {
        match self {
            Self::Ja => "ja",
            Self::En => "en",
            Self::System
                if system.is_some_and(|s| {
                    s.split(['-', '_'])
                        .next()
                        .is_some_and(|s| s.eq_ignore_ascii_case("ja"))
                }) =>
            {
                "ja"
            }
            Self::System => "en",
        }
    }
}

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub schema_version: u32,
    #[serde(default)]
    pub language: Language,
    pub config: ActionConfig,
    pub hotkey: Hotkey,
    pub presets: Vec<Preset>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: SCHEMA_VERSION,
            language: Language::System,
            config: ActionConfig::default(),
            hotkey: Hotkey::default(),
            presets: vec![],
        }
    }
}

/// 読み込み時に画面へ一度だけ知らせること。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadNotice {
    /// 読めなかったファイルを `backup` へ改名し、初期値で起動した。
    Reset { backup: PathBuf },
    /// 新しい版のアプリが書いたファイル。読み取り専用で起動した。
    NewerVersion,
}

pub struct SettingsStore {
    path: PathBuf,
    read_only: bool,
    write: Mutex<()>,
}

impl SettingsStore {
    /// 読み込む。ファイルがなければ初期値。
    pub fn load(path: impl Into<PathBuf>) -> (Self, Settings, Option<LoadNotice>) {
        let path = path.into();
        let store = |read_only| Self {
            path: path.clone(),
            read_only,
            write: Mutex::new(()),
        };
        let text = match fs::read_to_string(&path) {
            Ok(t) => t,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return (store(false), Settings::default(), None)
            }
            Err(_) => return Self::reset(&path, store(false)),
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            return Self::reset(&path, store(false));
        };
        let version = value.get("schemaVersion").and_then(|v| v.as_u64());
        if version.is_some_and(|v| v > u64::from(SCHEMA_VERSION)) {
            // 新しい形式は読めた範囲で使い、書き込まない。
            let settings = serde_json::from_value(value).unwrap_or_default();
            return (store(true), settings, Some(LoadNotice::NewerVersion));
        }
        match serde_json::from_value::<Settings>(value) {
            Ok(s) if version == Some(u64::from(SCHEMA_VERSION)) => (store(false), s, None),
            _ => Self::reset(&path, store(false)),
        }
    }

    fn reset(path: &Path, store: Self) -> (Self, Settings, Option<LoadNotice>) {
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let backup = path.with_file_name(format!("settings.broken-{secs}.json"));
        let notice = fs::rename(path, &backup)
            .ok()
            .map(|_| LoadNotice::Reset { backup });
        (
            store,
            Settings::default(),
            notice.or(Some(LoadNotice::Reset {
                backup: PathBuf::new(),
            })),
        )
    }

    pub fn read_only(&self) -> bool {
        self.read_only
    }

    /// 一時ファイルへ書いてから置き換える。書き込みは直列化する。
    pub fn save(&self, settings: &Settings) -> io::Result<()> {
        if self.read_only {
            return Ok(());
        }
        let _guard = self.write.lock().unwrap();
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir)?;
        }
        let tmp = self.path.with_extension("json.tmp");
        {
            let mut f = fs::File::create(&tmp)?;
            f.write_all(&serde_json::to_vec_pretty(settings).map_err(io::Error::other)?)?;
            f.sync_all()?;
        }
        fs::rename(&tmp, &self.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automation::presets;

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(name: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let p = std::env::temp_dir().join(format!("loopact-test-{name}-{nanos}"));
            fs::create_dir_all(&p).unwrap();
            Self(p)
        }
        fn file(&self) -> PathBuf {
            self.0.join("settings.json")
        }
        fn entries(&self) -> Vec<String> {
            let mut v: Vec<String> = fs::read_dir(&self.0)
                .unwrap()
                .map(|e| e.unwrap().file_name().into_string().unwrap())
                .collect();
            v.sort();
            v
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn 言語の解決は日本語以外を英語にする() {
        for tag in [Some("ja"), Some("ja-JP"), Some("JA_jp")] {
            assert_eq!(Language::System.resolve(tag), "ja");
        }
        for tag in [None, Some("en-US"), Some("zh-CN"), Some("javanese")] {
            assert_eq!(Language::System.resolve(tag), "en");
        }
        assert_eq!(Language::Ja.resolve(None), "ja");
        assert_eq!(Language::En.resolve(Some("ja")), "en");
    }

    #[test]
    fn 既存設定は言語なしでも読み込める() {
        let dir = TempDir::new("old-language");
        let mut value = serde_json::to_value(Settings::default()).unwrap();
        value.as_object_mut().unwrap().remove("language");
        fs::write(dir.file(), value.to_string()).unwrap();
        let (_, s, notice) = SettingsStore::load(dir.file());
        assert_eq!(s.language, Language::System);
        assert_eq!(notice, None);
    }

    #[test]
    fn 言語の保存復元と不正値の拒否() {
        let dir = TempDir::new("language");
        let (store, mut s, _) = SettingsStore::load(dir.file());
        s.language = Language::En;
        store.save(&s).unwrap();
        assert_eq!(SettingsStore::load(dir.file()).1.language, Language::En);
        assert!(serde_json::from_str::<Language>("\"fr\"").is_err());
    }

    #[test]
    fn ファイルがなければ初期値() {
        let dir = TempDir::new("missing");
        let (_, s, notice) = SettingsStore::load(dir.file());
        assert_eq!(s, Settings::default());
        assert_eq!(s.hotkey.key, "F6");
        assert_eq!(notice, None);
    }

    #[test]
    fn 保存した内容を読み戻せる() {
        let dir = TempDir::new("roundtrip");
        let (store, mut s, _) = SettingsStore::load(dir.file());
        s.config.interval_ms = 50.0;
        presets::save(&mut s.presets, "A", &s.config.clone()).unwrap();
        store.save(&s).unwrap();
        assert_eq!(dir.entries(), vec!["settings.json"]);
        let (_, loaded, notice) = SettingsStore::load(dir.file());
        assert_eq!(loaded, s);
        assert_eq!(notice, None);
    }

    #[test]
    fn 壊れたファイルは改名して残し初期値で起動する() {
        let dir = TempDir::new("broken");
        fs::write(dir.file(), "{not json").unwrap();
        let (_, s, notice) = SettingsStore::load(dir.file());
        assert_eq!(s, Settings::default());
        let Some(LoadNotice::Reset { backup }) = notice else {
            panic!("{notice:?}")
        };
        assert_eq!(fs::read_to_string(backup).unwrap(), "{not json");
        let entries = dir.entries();
        assert_eq!(entries.len(), 1);
        assert!(entries[0].starts_with("settings.broken-"));
    }

    #[test]
    fn 形式が違うファイルも初期化する() {
        let dir = TempDir::new("shape");
        fs::write(dir.file(), r#"{"schemaVersion":1,"config":42}"#).unwrap();
        let (_, _, notice) = SettingsStore::load(dir.file());
        assert!(matches!(notice, Some(LoadNotice::Reset { .. })));
    }

    #[test]
    fn 新しい版のファイルは読み取り専用で書き込まない() {
        let dir = TempDir::new("newer");
        let original = r#"{"schemaVersion":2,"config":{"action":{"kind":"click","button":"left","clicks":1,"position":{"mode":"cursor"}},"intervalMs":30,"stop":{"kind":"manual"}},"hotkey":{"key":"F7","modifiers":[]},"presets":[],"extra":true}"#;
        fs::write(dir.file(), original).unwrap();
        let (store, s, notice) = SettingsStore::load(dir.file());
        assert_eq!(notice, Some(LoadNotice::NewerVersion));
        assert!(store.read_only());
        assert_eq!(s.hotkey.key, "F7");
        store.save(&Settings::default()).unwrap();
        assert_eq!(fs::read_to_string(dir.file()).unwrap(), original);
    }
}
