//! プリセットの操作（`docs/03_spec/settings.md#プリセット`）。
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::config::ActionConfig;
use super::error::{AppError, ErrorCode};

pub const NAME_MAX_CHARS: usize = 40;
pub const MAX_PRESETS: usize = 100;

pub mod messages {
    pub const NAME_EMPTY: &str = "名前を入力してください。";
    pub const NAME_TOO_LONG: &str = "名前は40文字以内で入力してください。";
    pub const NAME_DUPLICATE: &str = "同じ名前のプリセットがあります。別の名前を入力してください。";
    pub const TOO_MANY: &str = "プリセットは100件まで保存できます。不要なものを削除してください。";
    pub const NOT_FOUND: &str = "プリセットが見つかりません。";
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Preset {
    pub id: String,
    pub name: String,
    pub config: ActionConfig,
}

fn name_error(message: &'static str) -> AppError {
    AppError::new(ErrorCode::PresetNameInvalid, message)
}

/// 前後の空白を除いた名前を返す。
pub fn normalize_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(name_error(messages::NAME_EMPTY));
    }
    if name.chars().count() > NAME_MAX_CHARS {
        return Err(name_error(messages::NAME_TOO_LONG));
    }
    Ok(name.to_string())
}

fn new_id() -> String {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{nanos:x}-{:x}", COUNTER.fetch_add(1, Ordering::Relaxed))
}

/// 現在の設定を保存する。同名があれば内容だけ置き換える（上書きの確認は画面で済ませる）。
pub fn save(presets: &mut Vec<Preset>, name: &str, config: &ActionConfig) -> Result<(), AppError> {
    let name = normalize_name(name)?;
    if let Some(p) = presets.iter_mut().find(|p| p.name == name) {
        p.config = config.clone();
        return Ok(());
    }
    if presets.len() >= MAX_PRESETS {
        return Err(name_error(messages::TOO_MANY));
    }
    presets.push(Preset {
        id: new_id(),
        name,
        config: config.clone(),
    });
    Ok(())
}

pub fn rename(presets: &mut [Preset], id: &str, name: &str) -> Result<(), AppError> {
    let name = normalize_name(name)?;
    if presets.iter().any(|p| p.id != id && p.name == name) {
        return Err(name_error(messages::NAME_DUPLICATE));
    }
    let p = presets
        .iter_mut()
        .find(|p| p.id == id)
        .ok_or_else(not_found)?;
    p.name = name;
    Ok(())
}

pub fn delete(presets: &mut Vec<Preset>, id: &str) -> Result<(), AppError> {
    let index = presets
        .iter()
        .position(|p| p.id == id)
        .ok_or_else(not_found)?;
    presets.remove(index);
    Ok(())
}

pub fn find<'a>(presets: &'a [Preset], id: &str) -> Result<&'a Preset, AppError> {
    presets.iter().find(|p| p.id == id).ok_or_else(not_found)
}

fn not_found() -> AppError {
    AppError::new(ErrorCode::PresetNotFound, messages::NOT_FOUND)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(interval: f64) -> ActionConfig {
        ActionConfig {
            interval_ms: interval,
            ..ActionConfig::default()
        }
    }

    #[test]
    fn 名前は前後の空白を除いて1から40文字() {
        assert_eq!(normalize_name("  左クリック  ").unwrap(), "左クリック");
        assert_eq!(
            normalize_name("   ").unwrap_err().message,
            messages::NAME_EMPTY
        );
        assert!(normalize_name(&"あ".repeat(40)).is_ok());
        assert_eq!(
            normalize_name(&"あ".repeat(41)).unwrap_err().message,
            messages::NAME_TOO_LONG
        );
    }

    #[test]
    fn 同名は内容だけ置き換え順序とidを保つ() {
        let mut ps = vec![];
        save(&mut ps, "A", &cfg(100.0)).unwrap();
        save(&mut ps, "B", &cfg(200.0)).unwrap();
        let id = ps[0].id.clone();
        save(&mut ps, " A ", &cfg(300.0)).unwrap();
        assert_eq!(ps.len(), 2);
        assert_eq!(
            (ps[0].id.as_str(), ps[0].config.interval_ms),
            (id.as_str(), 300.0)
        );
        assert_ne!(ps[0].id, ps[1].id);
    }

    #[test]
    fn 大文字と小文字は別の名前() {
        let mut ps = vec![];
        save(&mut ps, "a", &cfg(100.0)).unwrap();
        save(&mut ps, "A", &cfg(100.0)).unwrap();
        assert_eq!(ps.len(), 2);
    }

    #[test]
    fn 上限は100件で同名の上書きはできる() {
        let mut ps = vec![];
        for i in 0..100 {
            save(&mut ps, &format!("p{i}"), &cfg(100.0)).unwrap();
        }
        assert_eq!(
            save(&mut ps, "new", &cfg(100.0)).unwrap_err().message,
            messages::TOO_MANY
        );
        assert!(save(&mut ps, "p5", &cfg(200.0)).is_ok());
    }

    #[test]
    fn 名前変更と削除() {
        let mut ps = vec![];
        save(&mut ps, "A", &cfg(100.0)).unwrap();
        save(&mut ps, "B", &cfg(100.0)).unwrap();
        let (a, b) = (ps[0].id.clone(), ps[1].id.clone());
        assert_eq!(
            rename(&mut ps, &a, "B").unwrap_err().message,
            messages::NAME_DUPLICATE
        );
        rename(&mut ps, &a, "A2").unwrap();
        rename(&mut ps, &b, "B").unwrap();
        assert_eq!(
            ps.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            vec!["A2", "B"]
        );
        delete(&mut ps, &a).unwrap();
        assert_eq!(
            delete(&mut ps, &a).unwrap_err().code,
            ErrorCode::PresetNotFound
        );
        assert_eq!(find(&ps, &b).unwrap().name, "B");
    }
}
