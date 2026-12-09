//! `KeyboardEvent.code` から各OSの物理キーへの対応表。
//! macOSは仮想キーコード（kVK_*）、Windowsはスキャンコード（拡張キーは仮想キーコード）。

/// Windowsで送るキー。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WinKey {
    /// 拡張キーでないキーのスキャンコード（セット1）。
    Scan(u16),
    /// 拡張キー（矢印・Home など）の仮想キーコード。配列に依存しない。
    Vk(u16),
    /// 仮想キーコードでは区別できない拡張キー（テンキーのEnter）のスキャンコード。
    ExtendedScan(u16),
}

const LETTERS_MAC: [u16; 26] = [
    0x00, 0x0B, 0x08, 0x02, 0x0E, 0x03, 0x05, 0x04, 0x22, 0x26, 0x28, 0x25, 0x2E, 0x2D, 0x1F, 0x23,
    0x0C, 0x0F, 0x01, 0x11, 0x20, 0x09, 0x0D, 0x07, 0x10, 0x06,
];
const LETTERS_WIN: [u16; 26] = [
    0x1E, 0x30, 0x2E, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19,
    0x10, 0x13, 0x1F, 0x14, 0x16, 0x2F, 0x11, 0x2D, 0x15, 0x2C,
];
const DIGITS_MAC: [u16; 10] = [0x1D, 0x12, 0x13, 0x14, 0x15, 0x17, 0x16, 0x1A, 0x1C, 0x19];
const DIGITS_WIN: [u16; 10] = [0x0B, 0x02, 0x03, 0x04, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A];
const NUMPAD_MAC: [u16; 10] = [0x52, 0x53, 0x54, 0x55, 0x56, 0x57, 0x58, 0x59, 0x5B, 0x5C];
const NUMPAD_WIN: [u16; 10] = [0x52, 0x4F, 0x50, 0x51, 0x4B, 0x4C, 0x4D, 0x47, 0x48, 0x49];
const FKEYS_MAC: [u16; 20] = [
    0x7A, 0x78, 0x63, 0x76, 0x60, 0x61, 0x62, 0x64, 0x65, 0x6D, 0x67, 0x6F, 0x69, 0x6B, 0x71, 0x6A,
    0x40, 0x4F, 0x50, 0x5A,
];
const FKEYS_WIN: [u16; 20] = [
    0x3B, 0x3C, 0x3D, 0x3E, 0x3F, 0x40, 0x41, 0x42, 0x43, 0x44, 0x57, 0x58, 0x64, 0x65, 0x66, 0x67,
    0x68, 0x69, 0x6A, 0x6B,
];

/// (code, macOS, Windows)
const NAMED: &[(&str, u16, WinKey)] = &[
    ("Enter", 0x24, WinKey::Scan(0x1C)),
    ("Tab", 0x30, WinKey::Scan(0x0F)),
    ("Space", 0x31, WinKey::Scan(0x39)),
    ("Backspace", 0x33, WinKey::Scan(0x0E)),
    ("Escape", 0x35, WinKey::Scan(0x01)),
    ("Delete", 0x75, WinKey::Vk(0x2E)),
    ("Insert", 0x72, WinKey::Vk(0x2D)),
    ("Home", 0x73, WinKey::Vk(0x24)),
    ("End", 0x77, WinKey::Vk(0x23)),
    ("PageUp", 0x74, WinKey::Vk(0x21)),
    ("PageDown", 0x79, WinKey::Vk(0x22)),
    ("ArrowUp", 0x7E, WinKey::Vk(0x26)),
    ("ArrowDown", 0x7D, WinKey::Vk(0x28)),
    ("ArrowLeft", 0x7B, WinKey::Vk(0x25)),
    ("ArrowRight", 0x7C, WinKey::Vk(0x27)),
    ("Minus", 0x1B, WinKey::Scan(0x0C)),
    ("Equal", 0x18, WinKey::Scan(0x0D)),
    ("BracketLeft", 0x21, WinKey::Scan(0x1A)),
    ("BracketRight", 0x1E, WinKey::Scan(0x1B)),
    ("Backslash", 0x2A, WinKey::Scan(0x2B)),
    ("Semicolon", 0x29, WinKey::Scan(0x27)),
    ("Quote", 0x27, WinKey::Scan(0x28)),
    ("Backquote", 0x32, WinKey::Scan(0x29)),
    ("Comma", 0x2B, WinKey::Scan(0x33)),
    ("Period", 0x2F, WinKey::Scan(0x34)),
    ("Slash", 0x2C, WinKey::Scan(0x35)),
    ("NumpadAdd", 0x45, WinKey::Scan(0x4E)),
    ("NumpadSubtract", 0x4E, WinKey::Scan(0x4A)),
    ("NumpadMultiply", 0x43, WinKey::Scan(0x37)),
    ("NumpadDivide", 0x4B, WinKey::Vk(0x6F)),
    ("NumpadDecimal", 0x41, WinKey::Scan(0x53)),
    // 拡張キーのテンキーEnterはVK_RETURNになり、本体のEnterと区別されない。
    ("NumpadEnter", 0x4C, WinKey::ExtendedScan(0x1C)),
];

fn indexed(code: &str, prefix: &str, len: usize) -> Option<usize> {
    let rest = code.strip_prefix(prefix)?;
    if prefix == "Key" {
        let c = rest.chars().next()?;
        return (rest.len() == 1 && c.is_ascii_uppercase()).then(|| (c as u8 - b'A') as usize);
    }
    let n: usize = rest.parse().ok()?;
    if prefix == "F" {
        return (1..=len).contains(&n).then(|| n - 1);
    }
    (rest.len() == 1 && n < len).then_some(n)
}

pub fn mac_keycode(code: &str) -> Option<u16> {
    if let Some(&(_, m, _)) = NAMED.iter().find(|(c, _, _)| *c == code) {
        return Some(m);
    }
    indexed(code, "Key", 26)
        .map(|i| LETTERS_MAC[i])
        .or_else(|| indexed(code, "Digit", 10).map(|i| DIGITS_MAC[i]))
        .or_else(|| indexed(code, "Numpad", 10).map(|i| NUMPAD_MAC[i]))
        .or_else(|| indexed(code, "F", 20).map(|i| FKEYS_MAC[i]))
}

pub fn win_key(code: &str) -> Option<WinKey> {
    if let Some(&(_, _, w)) = NAMED.iter().find(|(c, _, _)| *c == code) {
        return Some(w);
    }
    indexed(code, "Key", 26)
        .map(|i| WinKey::Scan(LETTERS_WIN[i]))
        .or_else(|| indexed(code, "Digit", 10).map(|i| WinKey::Scan(DIGITS_WIN[i])))
        .or_else(|| indexed(code, "Numpad", 10).map(|i| WinKey::Scan(NUMPAD_WIN[i])))
        .or_else(|| indexed(code, "F", 20).map(|i| WinKey::Scan(FKEYS_WIN[i])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automation::keys::is_supported;
    use std::collections::HashSet;

    fn all_supported() -> Vec<String> {
        let mut v: Vec<String> = NAMED.iter().map(|(c, _, _)| c.to_string()).collect();
        v.extend((b'A'..=b'Z').map(|c| format!("Key{}", c as char)));
        v.extend((0..10).map(|n| format!("Digit{n}")));
        v.extend((0..10).map(|n| format!("Numpad{n}")));
        v.extend((1..=20).map(|n| format!("F{n}")));
        v
    }

    #[test]
    fn 対応表のキーはどちらのosにも対応がある() {
        for code in all_supported() {
            assert!(is_supported(&code), "{code}");
            assert!(mac_keycode(&code).is_some(), "mac {code}");
            assert!(win_key(&code).is_some(), "win {code}");
        }
    }

    #[test]
    fn 物理キーは重複しない() {
        let codes = all_supported();
        let mac: HashSet<u16> = codes.iter().map(|c| mac_keycode(c).unwrap()).collect();
        assert_eq!(mac.len(), codes.len());
        let win: HashSet<WinKey> = codes.iter().map(|c| win_key(c).unwrap()).collect();
        assert_eq!(win.len(), codes.len());
    }

    #[test]
    fn 代表的なキーの値() {
        assert_eq!(mac_keycode("KeyA"), Some(0x00));
        assert_eq!(mac_keycode("KeyZ"), Some(0x06));
        assert_eq!(mac_keycode("F6"), Some(0x61));
        assert_eq!(win_key("KeyA"), Some(WinKey::Scan(0x1E)));
        assert_eq!(win_key("F6"), Some(WinKey::Scan(0x40)));
        assert_eq!(win_key("ArrowUp"), Some(WinKey::Vk(0x26)));
        assert_eq!(mac_keycode("ShiftLeft"), None);
        assert_eq!(win_key("F21"), None);
    }

    #[test]
    fn テンキーのenterは本体のenterと区別して送る() {
        assert_eq!(win_key("Enter"), Some(WinKey::Scan(0x1C)));
        assert_eq!(win_key("NumpadEnter"), Some(WinKey::ExtendedScan(0x1C)));
        assert_eq!(mac_keycode("Enter"), Some(0x24));
        assert_eq!(mac_keycode("NumpadEnter"), Some(0x4C));
    }
}
