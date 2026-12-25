//! What each macOS virtual key code is and where it sits on the keyboard.

use crate::sounds::KeyKind;

pub const FLAG_CONTROL: u64 = 0x0004_0000;
pub const FLAG_OPTION: u64 = 0x0008_0000;
pub const FLAG_COMMAND: u64 = 0x0010_0000;

#[derive(Clone, Copy, Debug)]
pub struct KeyEvent {
    pub code: u16,
    pub down: bool,
    pub repeat: bool,
    pub flags: u64,
}

impl KeyEvent {
    pub fn is_toggle_hotkey(&self) -> bool {
        const ALL: u64 = FLAG_CONTROL | FLAG_OPTION | FLAG_COMMAND;
        self.down && !self.repeat && self.code == 40 && self.flags & ALL == ALL
    }
}

pub struct KeyInfo {
    pub kind: KeyKind,
    /// 0 is the top row, 4 the bottom.
    pub row: usize,
    /// 0 is the left edge, 1 the right.
    pub x: f32,
}

const ROWS: [&[u16]; 5] = [
    // ` 1 2 3 4 5 6 7 8 9 0 - = delete
    &[50, 18, 19, 20, 21, 23, 22, 26, 28, 25, 29, 27, 24, 51],
    // tab q w e r t y u i o p [ ] backslash
    &[48, 12, 13, 14, 15, 17, 16, 32, 34, 31, 35, 33, 30, 42],
    // caps a s d f g h j k l ; ' return
    &[57, 0, 1, 2, 3, 5, 4, 38, 40, 37, 41, 39, 36],
    // shift z x c v b n m , . / shift
    &[56, 6, 7, 8, 9, 11, 45, 46, 43, 47, 44, 60],
    // fn control option command space command option left up down right
    &[63, 59, 58, 55, 49, 54, 61, 123, 126, 125, 124],
];

/// esc and F1–F12, which share the top row's sound.
const FUNCTION_ROW: &[u16] = &[53, 122, 120, 99, 118, 96, 97, 98, 100, 101, 109, 103, 111];

pub fn layout(code: u16) -> KeyInfo {
    let kind = match code {
        49 => KeyKind::Space,
        36 | 76 => KeyKind::Enter,
        51 | 117 => KeyKind::Backspace,
        _ => KeyKind::Generic,
    };
    let position = |keys: &[u16]| {
        keys.iter()
            .position(|&k| k == code)
            .map(|i| i as f32 / (keys.len() - 1) as f32)
    };
    let (row, x) = ROWS
        .iter()
        .enumerate()
        .find_map(|(row, keys)| position(keys).map(|x| (row, x)))
        .or_else(|| position(FUNCTION_ROW).map(|x| (0, x)))
        // Number pad and navigation keys live on the right.
        .unwrap_or((2, 1.0));
    // The space bar is wide and central whatever its place in the list.
    let x = if kind == KeyKind::Space { 0.5 } else { x };
    KeyInfo { kind, row, x }
}

pub fn is_modifier(code: u16) -> bool {
    matches!(code, 54..=63)
}

/// Modifier keys report a flags change rather than key down/up. This returns
/// whether the key that changed is now held, using the per-side flag bits.
pub fn modifier_is_down(code: u16, flags: u64) -> Option<bool> {
    let bit = match code {
        59 => 0x0000_0001, // left control
        56 => 0x0000_0002, // left shift
        60 => 0x0000_0004, // right shift
        55 => 0x0000_0008, // left command
        54 => 0x0000_0010, // right command
        58 => 0x0000_0020, // left option
        61 => 0x0000_0040, // right option
        62 => 0x0000_2000, // right control
        63 => 0x0080_0000, // fn
        // Caps lock only reports its light changing: once per physical press.
        57 => return Some(true),
        _ => return None,
    };
    Some(flags & bit != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layout_places_keys() {
        assert_eq!(layout(49).kind, KeyKind::Space);
        assert_eq!(layout(36).kind, KeyKind::Enter);
        assert_eq!((layout(12).row, layout(6).row), (1, 3));
        assert!(layout(0).x < layout(37).x);
    }

    #[test]
    fn modifiers_and_hotkey() {
        assert_eq!(modifier_is_down(56, 0x2), Some(true));
        assert_eq!(modifier_is_down(56, 0x4), Some(false));
        assert_eq!(modifier_is_down(0, 0x2), None);
        let mut e = KeyEvent {
            code: 40,
            down: true,
            repeat: false,
            flags: FLAG_CONTROL | FLAG_OPTION | FLAG_COMMAND,
        };
        assert!(e.is_toggle_hotkey());
        e.flags = FLAG_COMMAND;
        assert!(!e.is_toggle_hotkey());
    }
}
