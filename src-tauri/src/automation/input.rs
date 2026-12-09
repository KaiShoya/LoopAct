//! 検証済みの設定から作る、1回分の送信内容。
use super::config::{Action, ActionConfig, ClickCount, Modifier, MouseButton, Position};

#[derive(Debug, Clone, PartialEq)]
pub enum Input {
    Click {
        button: MouseButton,
        double: bool,
        at: Option<(f64, f64)>,
    },
    Key {
        key: String,
        modifiers: Vec<Modifier>,
    },
}

impl Input {
    /// 検証済みの設定から作る。未設定の項目があれば `None`。
    pub fn from_config(config: &ActionConfig) -> Option<Self> {
        Some(match &config.action {
            Action::Click {
                button,
                clicks,
                position,
            } => Input::Click {
                button: *button,
                double: *clicks == ClickCount::Double,
                at: match position {
                    Position::Cursor => None,
                    Position::Fixed { x, y } => Some(((*x)?, (*y)?)),
                },
            },
            Action::Key { key, modifiers } => {
                let mut modifiers = modifiers.clone();
                modifiers.sort();
                modifiers.dedup();
                Input::Key {
                    key: key.clone()?,
                    modifiers,
                }
            }
        })
    }
}
