//! 送信・ホットキーに使える `KeyboardEvent.code` の値（`docs/03_spec/platform.md#キーコード`）。

const NAMED: &[&str] = &[
    "Enter",
    "Tab",
    "Space",
    "Backspace",
    "Escape",
    "Delete",
    "Insert",
    "Home",
    "End",
    "PageUp",
    "PageDown",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Minus",
    "Equal",
    "BracketLeft",
    "BracketRight",
    "Backslash",
    "Semicolon",
    "Quote",
    "Backquote",
    "Comma",
    "Period",
    "Slash",
    "NumpadAdd",
    "NumpadSubtract",
    "NumpadMultiply",
    "NumpadDivide",
    "NumpadDecimal",
    "NumpadEnter",
];

/// 対応表にあるキーか。
pub fn is_supported(code: &str) -> bool {
    if NAMED.contains(&code) {
        return true;
    }
    if let Some(c) = code.strip_prefix("Key") {
        return c.len() == 1 && c.chars().all(|ch| ch.is_ascii_uppercase());
    }
    if let Some(d) = code
        .strip_prefix("Digit")
        .or_else(|| code.strip_prefix("Numpad"))
    {
        return d.len() == 1 && d.chars().all(|ch| ch.is_ascii_digit());
    }
    function_key_number(code).is_some()
}

/// `F1`〜`F20` なら番号を返す。
pub fn function_key_number(code: &str) -> Option<u8> {
    let n: u8 = code.strip_prefix('F')?.parse().ok()?;
    (1..=20).contains(&n).then_some(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 対応表のキーを受け付ける() {
        for code in [
            "KeyA",
            "KeyZ",
            "Digit0",
            "Digit9",
            "F1",
            "F20",
            "Enter",
            "ArrowUp",
            "Numpad5",
            "NumpadEnter",
            "Slash",
        ] {
            assert!(is_supported(code), "{code}");
        }
    }

    #[test]
    fn 対応表にないキーと修飾キー単体を拒否する() {
        for code in [
            "",
            "Keya",
            "KeyAB",
            "Digit10",
            "F0",
            "F21",
            "ShiftLeft",
            "MetaLeft",
            "Lang1",
            "IntlYen",
            "Numpad10",
        ] {
            assert!(!is_supported(code), "{code}");
        }
    }
}
