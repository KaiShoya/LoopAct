//! 連打設定の型と検証（`docs/03_spec/automation.md`）。
use serde::{Deserialize, Serialize};

use super::keys;

pub const INTERVAL_MIN_MS: f64 = 10.0;
pub const INTERVAL_MAX_MS: f64 = 86_400_000.0;
pub const COUNT_MAX: f64 = 1_000_000.0;
pub const SECONDS_MAX: f64 = 86_400.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActionConfig {
    pub action: Action,
    /// JSONの数値をそのまま受け、整数・範囲は検証で確かめる。
    pub interval_ms: f64,
    pub stop: StopCondition,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Action {
    Click {
        button: MouseButton,
        clicks: ClickCount,
        position: Position,
    },
    Key {
        key: Option<String>,
        modifiers: Vec<Modifier>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

/// 1: シングル、2: ダブル。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "u8", into = "u8")]
pub enum ClickCount {
    Single,
    Double,
}

impl TryFrom<u8> for ClickCount {
    type Error = String;
    fn try_from(v: u8) -> Result<Self, Self::Error> {
        match v {
            1 => Ok(Self::Single),
            2 => Ok(Self::Double),
            _ => Err(format!("clicks は 1 か 2: {v}")),
        }
    }
}

impl From<ClickCount> for u8 {
    fn from(c: ClickCount) -> u8 {
        match c {
            ClickCount::Single => 1,
            ClickCount::Double => 2,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "camelCase")]
pub enum Position {
    Cursor,
    /// 未設定の座標は `None`。
    Fixed {
        x: Option<f64>,
        y: Option<f64>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Modifier {
    Ctrl,
    Shift,
    Alt,
    Meta,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum StopCondition {
    Manual,
    Count { count: f64 },
    Duration { seconds: f64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Hotkey {
    pub key: String,
    pub modifiers: Vec<Modifier>,
}

impl Hotkey {
    fn same_combination(&self, key: &str, modifiers: &[Modifier]) -> bool {
        self.key == key && sorted(&self.modifiers) == sorted(modifiers)
    }
}

impl Default for Hotkey {
    fn default() -> Self {
        Self {
            key: "F6".into(),
            modifiers: vec![],
        }
    }
}

impl Default for ActionConfig {
    fn default() -> Self {
        Self {
            action: Action::Click {
                button: MouseButton::Left,
                clicks: ClickCount::Single,
                position: Position::Cursor,
            },
            interval_ms: 100.0,
            stop: StopCondition::Manual,
        }
    }
}

/// 検証で見つかった問題。`field` は画面の項目、`message` は項目の下に出す文言。
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub field: &'static str,
    pub message: &'static str,
}

pub mod messages {
    pub const INTERVAL: &str = "間隔は10〜86,400,000ミリ秒で指定してください。";
    pub const COUNT: &str = "回数は1〜1,000,000回で指定してください。";
    pub const SECONDS: &str = "時間は1〜86,400秒で指定してください。";
    pub const POSITION_UNSET: &str = "クリック位置を指定してください。";
    pub const KEY_UNSET: &str = "送るキーを指定してください。";
    pub const KEY_UNSUPPORTED: &str = "このキーは指定できません。";
    pub const KEY_IS_HOTKEY: &str =
        "ホットキーと同じキーは送れません。別のキーを指定してください。";
    pub const HOTKEY_INVALID: &str =
        "このキーはホットキーに使えません。別のキーを指定してください。";
}

fn sorted(m: &[Modifier]) -> Vec<Modifier> {
    let mut v = m.to_vec();
    v.sort();
    v.dedup();
    v
}

fn integer_in(v: f64, min: f64, max: f64) -> bool {
    v.is_finite() && v.fract() == 0.0 && v >= min && v <= max
}

/// 設定を検証する。問題がなければ空。
pub fn validate(config: &ActionConfig, hotkey: &Hotkey) -> Vec<Issue> {
    let mut issues = Vec::new();
    match &config.action {
        Action::Click {
            position: Position::Fixed { x, y },
            ..
        } => {
            let set = matches!((x, y), (Some(x), Some(y)) if x.is_finite() && y.is_finite());
            if !set {
                issues.push(Issue {
                    field: "action.position",
                    message: messages::POSITION_UNSET,
                });
            }
        }
        Action::Click { .. } => {}
        Action::Key { key, modifiers } => match key.as_deref() {
            None | Some("") => issues.push(Issue {
                field: "action.key",
                message: messages::KEY_UNSET,
            }),
            Some(k) if !keys::is_supported(k) => issues.push(Issue {
                field: "action.key",
                message: messages::KEY_UNSUPPORTED,
            }),
            Some(k) if hotkey.same_combination(k, modifiers) => issues.push(Issue {
                field: "action.key",
                message: messages::KEY_IS_HOTKEY,
            }),
            Some(_) => {}
        },
    }
    if !integer_in(config.interval_ms, INTERVAL_MIN_MS, INTERVAL_MAX_MS) {
        issues.push(Issue {
            field: "intervalMs",
            message: messages::INTERVAL,
        });
    }
    match config.stop {
        StopCondition::Manual => {}
        StopCondition::Count { count } if !integer_in(count, 1.0, COUNT_MAX) => {
            issues.push(Issue {
                field: "stop.count",
                message: messages::COUNT,
            })
        }
        StopCondition::Duration { seconds } if !integer_in(seconds, 1.0, SECONDS_MAX) => issues
            .push(Issue {
                field: "stop.seconds",
                message: messages::SECONDS,
            }),
        _ => {}
    }
    issues
}

/// ホットキーとして使えるか。
/// F1〜F20は単独で使える。それ以外は Ctrl・Alt・Meta のどれかとの組み合わせに限る
/// （文字入力やShift付きの入力を奪わないため）。
pub fn validate_hotkey(hotkey: &Hotkey) -> Result<(), &'static str> {
    if !keys::is_supported(&hotkey.key) {
        return Err(messages::HOTKEY_INVALID);
    }
    let strong = hotkey
        .modifiers
        .iter()
        .any(|m| matches!(m, Modifier::Ctrl | Modifier::Alt | Modifier::Meta));
    if keys::function_key_number(&hotkey.key).is_some() || strong {
        Ok(())
    } else {
        Err(messages::HOTKEY_INVALID)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn click() -> ActionConfig {
        ActionConfig::default()
    }

    fn key(k: &str, m: &[Modifier]) -> ActionConfig {
        ActionConfig {
            action: Action::Key {
                key: Some(k.into()),
                modifiers: m.to_vec(),
            },
            ..click()
        }
    }

    fn fields(c: &ActionConfig) -> Vec<&'static str> {
        validate(c, &Hotkey::default())
            .into_iter()
            .map(|i| i.field)
            .collect()
    }

    #[test]
    fn 初期値は検証を通る() {
        assert!(validate(&click(), &Hotkey::default()).is_empty());
    }

    #[test]
    fn 間隔の境界() {
        for (v, ok) in [
            (9.0, false),
            (10.0, true),
            (86_400_000.0, true),
            (86_400_001.0, false),
            (10.5, false),
            (f64::NAN, false),
        ] {
            let c = ActionConfig {
                interval_ms: v,
                ..click()
            };
            assert_eq!(fields(&c).is_empty(), ok, "{v}");
        }
        let c = ActionConfig {
            interval_ms: 5.0,
            ..click()
        };
        assert_eq!(
            validate(&c, &Hotkey::default())[0].message,
            messages::INTERVAL
        );
    }

    #[test]
    fn 回数と時間の境界() {
        let count = |n| ActionConfig {
            stop: StopCondition::Count { count: n },
            ..click()
        };
        assert_eq!(fields(&count(0.0)), vec!["stop.count"]);
        assert!(fields(&count(1.0)).is_empty());
        assert!(fields(&count(1_000_000.0)).is_empty());
        assert_eq!(fields(&count(1_000_001.0)), vec!["stop.count"]);
        let secs = |n| ActionConfig {
            stop: StopCondition::Duration { seconds: n },
            ..click()
        };
        assert_eq!(fields(&secs(0.0)), vec!["stop.seconds"]);
        assert!(fields(&secs(86_400.0)).is_empty());
        assert_eq!(fields(&secs(86_401.0)), vec!["stop.seconds"]);
    }

    #[test]
    fn 座標を指定するときは座標が必要() {
        let fixed = |x, y| ActionConfig {
            action: Action::Click {
                button: MouseButton::Left,
                clicks: ClickCount::Single,
                position: Position::Fixed { x, y },
            },
            ..click()
        };
        assert_eq!(fields(&fixed(None, None)), vec!["action.position"]);
        assert_eq!(fields(&fixed(Some(1.0), None)), vec!["action.position"]);
        assert!(fields(&fixed(Some(-1200.0), Some(40.0))).is_empty());
    }

    #[test]
    fn キー入力のキー() {
        let none = ActionConfig {
            action: Action::Key {
                key: None,
                modifiers: vec![],
            },
            ..click()
        };
        assert_eq!(
            validate(&none, &Hotkey::default())[0].message,
            messages::KEY_UNSET
        );
        assert_eq!(
            validate(&key("ShiftLeft", &[]), &Hotkey::default())[0].message,
            messages::KEY_UNSUPPORTED
        );
        assert!(fields(&key("Enter", &[Modifier::Shift])).is_empty());
    }

    #[test]
    fn ホットキーと同じ組み合わせは送れない() {
        let hk = Hotkey {
            key: "KeyS".into(),
            modifiers: vec![Modifier::Meta, Modifier::Shift],
        };
        let same = key("KeyS", &[Modifier::Shift, Modifier::Meta]);
        assert_eq!(validate(&same, &hk)[0].message, messages::KEY_IS_HOTKEY);
        assert!(validate(&key("KeyS", &[Modifier::Meta]), &hk).is_empty());
        assert_eq!(
            validate(&key("F6", &[]), &Hotkey::default())[0].field,
            "action.key"
        );
    }

    #[test]
    fn ホットキーに使えるキー() {
        let hk = |k: &str, m: &[Modifier]| Hotkey {
            key: k.into(),
            modifiers: m.to_vec(),
        };
        assert!(validate_hotkey(&hk("F6", &[])).is_ok());
        assert!(validate_hotkey(&hk("KeyA", &[Modifier::Ctrl])).is_ok());
        assert!(validate_hotkey(&hk("KeyA", &[])).is_err());
        assert!(validate_hotkey(&hk("KeyA", &[Modifier::Shift])).is_err());
        assert!(validate_hotkey(&hk("Lang1", &[Modifier::Ctrl])).is_err());
    }

    #[test]
    fn 仕様の形式のjsonを読み書きできる() {
        let v = json!({
            "action": {"kind": "click", "button": "right", "clicks": 2, "position": {"mode": "fixed", "x": 1240, "y": 680}},
            "intervalMs": 100,
            "stop": {"kind": "duration", "seconds": 60}
        });
        let c: ActionConfig = serde_json::from_value(v.clone()).unwrap();
        assert_eq!(
            c.action,
            Action::Click {
                button: MouseButton::Right,
                clicks: ClickCount::Double,
                position: Position::Fixed {
                    x: Some(1240.0),
                    y: Some(680.0)
                }
            }
        );
        assert_eq!(
            serde_json::to_value(&c).unwrap(),
            json!({
                "action": {"kind": "click", "button": "right", "clicks": 2, "position": {"mode": "fixed", "x": 1240.0, "y": 680.0}},
                "intervalMs": 100.0,
                "stop": {"kind": "duration", "seconds": 60.0}
            })
        );
        let k: ActionConfig = serde_json::from_value(json!({
            "action": {"kind": "key", "key": "Enter", "modifiers": ["shift"]}, "intervalMs": 50, "stop": {"kind": "count", "count": 3}
        })).unwrap();
        assert_eq!(
            k.action,
            Action::Key {
                key: Some("Enter".into()),
                modifiers: vec![Modifier::Shift]
            }
        );
        assert!(serde_json::from_value::<ActionConfig>(json!({"action": {"kind": "click", "button": "left", "clicks": 3, "position": {"mode": "cursor"}}, "intervalMs": 1, "stop": {"kind": "manual"}})).is_err());
    }
}
