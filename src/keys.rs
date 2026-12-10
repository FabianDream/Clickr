use std::borrow::Cow;

// Canonical virtual key constants matching Win32 VK_* values so settings.ini
// and key representations are portable across Windows and macOS.
pub const VK_BACK: u16 = 0x08;
pub const VK_TAB: u16 = 0x09;
pub const VK_RETURN: u16 = 0x0D;
pub const VK_SHIFT: u16 = 0x10;
pub const VK_CONTROL: u16 = 0x11;
pub const VK_MENU: u16 = 0x12;
pub const VK_CAPITAL: u16 = 0x14;
pub const VK_ESCAPE: u16 = 0x1B;
pub const VK_SPACE: u16 = 0x20;
pub const VK_PRIOR: u16 = 0x21;
pub const VK_NEXT: u16 = 0x22;
pub const VK_END: u16 = 0x23;
pub const VK_HOME: u16 = 0x24;
pub const VK_LEFT: u16 = 0x25;
pub const VK_UP: u16 = 0x26;
pub const VK_RIGHT: u16 = 0x27;
pub const VK_DOWN: u16 = 0x28;
pub const VK_INSERT: u16 = 0x2D;
pub const VK_DELETE: u16 = 0x2E;

pub const VK_LWIN: u16 = 0x5B;
pub const VK_RWIN: u16 = 0x5C;

pub const VK_NUMPAD0: u16 = 0x60;
pub const VK_NUMPAD1: u16 = 0x61;
pub const VK_NUMPAD2: u16 = 0x62;
pub const VK_NUMPAD3: u16 = 0x63;
pub const VK_NUMPAD4: u16 = 0x64;
pub const VK_NUMPAD5: u16 = 0x65;
pub const VK_NUMPAD6: u16 = 0x66;
pub const VK_NUMPAD7: u16 = 0x67;
pub const VK_NUMPAD8: u16 = 0x68;
pub const VK_NUMPAD9: u16 = 0x69;
pub const VK_MULTIPLY: u16 = 0x6A;
pub const VK_ADD: u16 = 0x6B;
pub const VK_SUBTRACT: u16 = 0x6D;
pub const VK_DECIMAL: u16 = 0x6E;
pub const VK_DIVIDE: u16 = 0x6F;

pub const VK_F1: u16 = 0x70;
pub const VK_F2: u16 = 0x71;
pub const VK_F3: u16 = 0x72;
pub const VK_F4: u16 = 0x73;
pub const VK_F5: u16 = 0x74;
pub const VK_F6: u16 = 0x75;
pub const VK_F7: u16 = 0x76;
pub const VK_F8: u16 = 0x77;
pub const VK_F9: u16 = 0x78;
pub const VK_F10: u16 = 0x79;
pub const VK_F11: u16 = 0x7A;
pub const VK_F12: u16 = 0x7B;
pub const VK_F13: u16 = 0x7C;
pub const VK_F14: u16 = 0x7D;
pub const VK_F15: u16 = 0x7E;
pub const VK_F16: u16 = 0x7F;
pub const VK_F17: u16 = 0x80;
pub const VK_F18: u16 = 0x81;
pub const VK_F19: u16 = 0x82;
pub const VK_F20: u16 = 0x83;
pub const VK_F21: u16 = 0x84;
pub const VK_F22: u16 = 0x85;
pub const VK_F23: u16 = 0x86;
pub const VK_F24: u16 = 0x87;

pub const VK_NUMLOCK: u16 = 0x90;

pub const VK_LSHIFT: u16 = 0xA0;
pub const VK_RSHIFT: u16 = 0xA1;
pub const VK_LCONTROL: u16 = 0xA2;
pub const VK_RCONTROL: u16 = 0xA3;
pub const VK_LMENU: u16 = 0xA4;
pub const VK_RMENU: u16 = 0xA5;

pub const VK_OEM_1: u16 = 0xBA;
pub const VK_OEM_PLUS: u16 = 0xBB;
pub const VK_OEM_COMMA: u16 = 0xBC;
pub const VK_OEM_MINUS: u16 = 0xBD;
pub const VK_OEM_PERIOD: u16 = 0xBE;
pub const VK_OEM_2: u16 = 0xBF;
pub const VK_OEM_3: u16 = 0xC0;
pub const VK_OEM_4: u16 = 0xDB;
pub const VK_OEM_5: u16 = 0xDC;
pub const VK_OEM_6: u16 = 0xDD;
pub const VK_OEM_7: u16 = 0xDE;

const F_KEYS: [&str; 24] = [
    "F1", "F2", "F3", "F4", "F5", "F6", "F7", "F8", "F9", "F10", "F11", "F12",
    "F13", "F14", "F15", "F16", "F17", "F18", "F19", "F20", "F21", "F22", "F23", "F24",
];
const DIGITS: [&str; 10] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
const LETTERS: [&str; 26] = [
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M",
    "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
];
const NUMPAD_DIGITS: [&str; 10] = [
    "Num 0", "Num 1", "Num 2", "Num 3", "Num 4",
    "Num 5", "Num 6", "Num 7", "Num 8", "Num 9",
];

/// Check if a virtual key code is a modifier key pressed by itself.
pub fn is_lone_modifier(vk: u32) -> bool {
    matches!(
        vk as u16,
        VK_SHIFT
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_CONTROL
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_MENU
            | VK_LMENU
            | VK_RMENU
            | VK_LWIN
            | VK_RWIN
    )
}

/// Convert common virtual key codes into a human-readable display string without heap allocation.
pub fn vk_to_string_common(vk: u32) -> Option<Cow<'static, str>> {
    let vk16 = vk as u16;
    match vk16 {
        VK_F1..=VK_F24 => Some(Cow::Borrowed(F_KEYS[(vk16 - VK_F1) as usize])),
        0x30..=0x39 => Some(Cow::Borrowed(DIGITS[(vk16 - 0x30) as usize])),
        0x41..=0x5A => Some(Cow::Borrowed(LETTERS[(vk16 - 0x41) as usize])),
        VK_SPACE => Some(Cow::Borrowed("Space")),
        VK_RETURN => Some(Cow::Borrowed("Enter")),
        VK_TAB => Some(Cow::Borrowed("Tab")),
        VK_ESCAPE => Some(Cow::Borrowed("Esc")),
        VK_BACK => Some(Cow::Borrowed("Backspace")),
        VK_DELETE => Some(Cow::Borrowed("Delete")),
        VK_INSERT => Some(Cow::Borrowed("Insert")),
        VK_HOME => Some(Cow::Borrowed("Home")),
        VK_END => Some(Cow::Borrowed("End")),
        VK_PRIOR => Some(Cow::Borrowed("PageUp")),
        VK_NEXT => Some(Cow::Borrowed("PageDown")),
        VK_UP => Some(Cow::Borrowed("Up")),
        VK_DOWN => Some(Cow::Borrowed("Down")),
        VK_LEFT => Some(Cow::Borrowed("Left")),
        VK_RIGHT => Some(Cow::Borrowed("Right")),
        VK_CAPITAL => Some(Cow::Borrowed("CapsLock")),
        VK_NUMPAD0..=VK_NUMPAD9 => Some(Cow::Borrowed(NUMPAD_DIGITS[(vk16 - VK_NUMPAD0) as usize])),
        VK_MULTIPLY => Some(Cow::Borrowed("Num *")),
        VK_ADD => Some(Cow::Borrowed("Num +")),
        VK_SUBTRACT => Some(Cow::Borrowed("Num -")),
        VK_DECIMAL => Some(Cow::Borrowed("Num .")),
        VK_DIVIDE => Some(Cow::Borrowed("Num /")),
        VK_OEM_1 => Some(Cow::Borrowed(";")),
        VK_OEM_PLUS => Some(Cow::Borrowed("+")),
        VK_OEM_COMMA => Some(Cow::Borrowed(",")),
        VK_OEM_MINUS => Some(Cow::Borrowed("-")),
        VK_OEM_PERIOD => Some(Cow::Borrowed(".")),
        VK_OEM_2 => Some(Cow::Borrowed("/")),
        VK_OEM_3 => Some(Cow::Borrowed("`")),
        VK_OEM_4 => Some(Cow::Borrowed("[")),
        VK_OEM_5 => Some(Cow::Borrowed("\\")),
        VK_OEM_6 => Some(Cow::Borrowed("]")),
        VK_OEM_7 => Some(Cow::Borrowed("'")),
        _ => None,
    }
}

/// Convert a macOS hardware keycode (`CGKeyCode` / Carbon `kVK_*`) to a canonical VK code.
/// Returns `0` for unmapped keycodes.
pub fn cg_keycode_to_vk(keycode: u16) -> u32 {
    let vk: u16 = match keycode {
        // Letters (ANSI)
        0 => b'A' as u16,
        1 => b'S' as u16,
        2 => b'D' as u16,
        3 => b'F' as u16,
        4 => b'H' as u16,
        5 => b'G' as u16,
        6 => b'Z' as u16,
        7 => b'X' as u16,
        8 => b'C' as u16,
        9 => b'V' as u16,
        11 => b'B' as u16,
        12 => b'Q' as u16,
        13 => b'W' as u16,
        14 => b'E' as u16,
        15 => b'R' as u16,
        16 => b'Y' as u16,
        17 => b'T' as u16,
        31 => b'O' as u16,
        32 => b'U' as u16,
        34 => b'I' as u16,
        35 => b'P' as u16,
        37 => b'L' as u16,
        38 => b'J' as u16,
        40 => b'K' as u16,
        45 => b'N' as u16,
        46 => b'M' as u16,

        // Digits (top row)
        18 => b'1' as u16,
        19 => b'2' as u16,
        20 => b'3' as u16,
        21 => b'4' as u16,
        22 => b'6' as u16,
        23 => b'5' as u16,
        25 => b'9' as u16,
        26 => b'7' as u16,
        28 => b'8' as u16,
        29 => b'0' as u16,

        // Punctuation
        24 => VK_OEM_PLUS,
        27 => VK_OEM_MINUS,
        30 => VK_OEM_6,
        33 => VK_OEM_4,
        39 => VK_OEM_7,
        41 => VK_OEM_1,
        42 => VK_OEM_5,
        43 => VK_OEM_COMMA,
        44 => VK_OEM_2,
        47 => VK_OEM_PERIOD,
        50 => VK_OEM_3,

        // Special keys
        36 => VK_RETURN,
        48 => VK_TAB,
        49 => VK_SPACE,
        51 => VK_BACK,
        53 => VK_ESCAPE,
        57 => VK_CAPITAL,
        114 => VK_INSERT,
        115 => VK_HOME,
        116 => VK_PRIOR,
        117 => VK_DELETE,
        119 => VK_END,
        121 => VK_NEXT,
        123 => VK_LEFT,
        124 => VK_RIGHT,
        125 => VK_DOWN,
        126 => VK_UP,

        // Modifiers
        54 => VK_RWIN,
        55 => VK_LWIN,
        56 => VK_LSHIFT,
        58 => VK_LMENU,
        59 => VK_LCONTROL,
        60 => VK_RSHIFT,
        61 => VK_RMENU,
        62 => VK_RCONTROL,

        // Function keys
        122 => VK_F1,
        120 => VK_F2,
        99 => VK_F3,
        118 => VK_F4,
        96 => VK_F5,
        97 => VK_F6,
        98 => VK_F7,
        100 => VK_F8,
        101 => VK_F9,
        109 => VK_F10,
        103 => VK_F11,
        111 => VK_F12,
        105 => VK_F13,
        107 => VK_F14,
        113 => VK_F15,
        106 => VK_F16,
        64 => VK_F17,
        79 => VK_F18,
        80 => VK_F19,
        90 => VK_F20,

        // Numpad
        65 => VK_DECIMAL,
        67 => VK_MULTIPLY,
        69 => VK_ADD,
        75 => VK_DIVIDE,
        76 => VK_RETURN,
        78 => VK_SUBTRACT,
        82 => VK_NUMPAD0,
        83 => VK_NUMPAD1,
        84 => VK_NUMPAD2,
        85 => VK_NUMPAD3,
        86 => VK_NUMPAD4,
        87 => VK_NUMPAD5,
        88 => VK_NUMPAD6,
        89 => VK_NUMPAD7,
        91 => VK_NUMPAD8,
        92 => VK_NUMPAD9,

        _ => 0,
    };
    vk as u32
}

/// Convert a canonical VK code into a macOS hardware keycode (`CGKeyCode`).
pub fn vk_to_cg_keycode(vk: u16) -> Option<u16> {
    let code = match vk {
        // Letters
        0x41 => 0,  // A
        0x53 => 1,  // S
        0x44 => 2,  // D
        0x46 => 3,  // F
        0x48 => 4,  // H
        0x47 => 5,  // G
        0x5A => 6,  // Z
        0x58 => 7,  // X
        0x43 => 8,  // C
        0x56 => 9,  // V
        0x42 => 11, // B
        0x51 => 12, // Q
        0x57 => 13, // W
        0x45 => 14, // E
        0x52 => 15, // R
        0x59 => 16, // Y
        0x54 => 17, // T
        0x4F => 31, // O
        0x55 => 32, // U
        0x49 => 34, // I
        0x50 => 35, // P
        0x4C => 37, // L
        0x4A => 38, // J
        0x4B => 40, // K
        0x4E => 45, // N
        0x4D => 46, // M

        // Digits
        0x31 => 18,
        0x32 => 19,
        0x33 => 20,
        0x34 => 21,
        0x36 => 22,
        0x35 => 23,
        0x39 => 25,
        0x37 => 26,
        0x38 => 28,
        0x30 => 29,

        // Punctuation
        VK_OEM_PLUS => 24,
        VK_OEM_MINUS => 27,
        VK_OEM_6 => 30,
        VK_OEM_4 => 33,
        VK_OEM_7 => 39,
        VK_OEM_1 => 41,
        VK_OEM_5 => 42,
        VK_OEM_COMMA => 43,
        VK_OEM_2 => 44,
        VK_OEM_PERIOD => 47,
        VK_OEM_3 => 50,

        // Special
        VK_RETURN => 36,
        VK_TAB => 48,
        VK_SPACE => 49,
        VK_BACK => 51,
        VK_ESCAPE => 53,
        VK_CAPITAL => 57,
        VK_INSERT => 114,
        VK_HOME => 115,
        VK_PRIOR => 116,
        VK_DELETE => 117,
        VK_END => 119,
        VK_NEXT => 121,
        VK_LEFT => 123,
        VK_RIGHT => 124,
        VK_DOWN => 125,
        VK_UP => 126,

        // Modifiers
        VK_RWIN => 54,
        VK_LWIN => 55,
        VK_SHIFT | VK_LSHIFT => 56,
        VK_MENU | VK_LMENU => 58,
        VK_CONTROL | VK_LCONTROL => 59,
        VK_RSHIFT => 60,
        VK_RMENU => 61,
        VK_RCONTROL => 62,

        // Function keys
        VK_F1 => 122,
        VK_F2 => 120,
        VK_F3 => 99,
        VK_F4 => 118,
        VK_F5 => 96,
        VK_F6 => 97,
        VK_F7 => 98,
        VK_F8 => 100,
        VK_F9 => 101,
        VK_F10 => 109,
        VK_F11 => 103,
        VK_F12 => 111,
        VK_F13 => 105,
        VK_F14 => 107,
        VK_F15 => 113,
        VK_F16 => 106,
        VK_F17 => 64,
        VK_F18 => 79,
        VK_F19 => 80,
        VK_F20 => 90,

        // Numpad
        VK_DECIMAL => 65,
        VK_MULTIPLY => 67,
        VK_ADD => 69,
        VK_DIVIDE => 75,
        VK_SUBTRACT => 78,
        VK_NUMPAD0 => 82,
        VK_NUMPAD1 => 83,
        VK_NUMPAD2 => 84,
        VK_NUMPAD3 => 85,
        VK_NUMPAD4 => 86,
        VK_NUMPAD5 => 87,
        VK_NUMPAD6 => 88,
        VK_NUMPAD7 => 89,
        VK_NUMPAD8 => 91,
        VK_NUMPAD9 => 92,

        _ => return None,
    };
    Some(code)
}

/// Convert an X11 KeySym (`XK_*`) into a canonical VK code.
/// Returns `0` for unmapped keysyms.
pub fn keysym_to_vk(keysym: u64) -> u32 {
    let vk: u16 = match keysym {
        // Letters (lowercase & uppercase -> canonical uppercase ASCII VK)
        0x0061..=0x007A => (keysym - 0x0061 + 0x41) as u16,
        0x0041..=0x005A => keysym as u16,

        // Digits
        0x0030..=0x0039 => keysym as u16,

        // Function keys F1..=F24
        0xFFBE..=0xFFD5 => (keysym - 0xFFBE + VK_F1 as u64) as u16,

        // Special keys
        0xFF08 => VK_BACK,
        0xFF09 => VK_TAB,
        0xFF0D => VK_RETURN,
        0xFF1B => VK_ESCAPE,
        0x0020 => VK_SPACE,
        0xFFFF => VK_DELETE,
        0xFF63 => VK_INSERT,
        0xFF50 => VK_HOME,
        0xFF51 => VK_LEFT,
        0xFF52 => VK_UP,
        0xFF53 => VK_RIGHT,
        0xFF54 => VK_DOWN,
        0xFF55 => VK_PRIOR,
        0xFF56 => VK_NEXT,
        0xFF57 => VK_END,
        0xFFE5 => VK_CAPITAL,
        0xFF7F => VK_NUMLOCK,

        // Numpad
        0xFFB0..=0xFFB9 => (keysym - 0xFFB0 + VK_NUMPAD0 as u64) as u16,
        0xFFAA => VK_MULTIPLY,
        0xFFAB => VK_ADD,
        0xFFAD => VK_SUBTRACT,
        0xFFAE => VK_DECIMAL,
        0xFFAF => VK_DIVIDE,
        0xFF8D => VK_RETURN,

        // Punctuation
        0x003B => VK_OEM_1,
        0x003D => VK_OEM_PLUS,
        0x002C => VK_OEM_COMMA,
        0x002D => VK_OEM_MINUS,
        0x002E => VK_OEM_PERIOD,
        0x002F => VK_OEM_2,
        0x0060 => VK_OEM_3,
        0x005B => VK_OEM_4,
        0x005C => VK_OEM_5,
        0x005D => VK_OEM_6,
        0x0027 => VK_OEM_7,

        // Modifiers
        0xFFE1 => VK_LSHIFT,
        0xFFE2 => VK_RSHIFT,
        0xFFE3 => VK_LCONTROL,
        0xFFE4 => VK_RCONTROL,
        0xFFE9 => VK_LMENU,
        0xFFEA => VK_RMENU,
        0xFFEB => VK_LWIN,
        0xFFEC => VK_RWIN,

        _ => 0,
    };
    vk as u32
}

/// Convert a canonical VK code into an X11 KeySym (`XK_*`).
pub fn vk_to_keysym(vk: u16) -> Option<u64> {
    let sym = match vk {
        // Letters (use lowercase XK_a..XK_z so XKeysymToKeycode maps directly without Shift)
        0x41..=0x5A => (vk - 0x41 + 0x0061) as u64,

        // Digits
        0x30..=0x39 => vk as u64,

        // Function keys F1..=F24
        VK_F1..=VK_F24 => (vk - VK_F1) as u64 + 0xFFBE,

        // Special keys
        VK_BACK => 0xFF08,
        VK_TAB => 0xFF09,
        VK_RETURN => 0xFF0D,
        VK_ESCAPE => 0xFF1B,
        VK_SPACE => 0x0020,
        VK_DELETE => 0xFFFF,
        VK_INSERT => 0xFF63,
        VK_HOME => 0xFF50,
        VK_LEFT => 0xFF51,
        VK_UP => 0xFF52,
        VK_RIGHT => 0xFF53,
        VK_DOWN => 0xFF54,
        VK_PRIOR => 0xFF55,
        VK_NEXT => 0xFF56,
        VK_END => 0xFF57,
        VK_CAPITAL => 0xFFE5,
        VK_NUMLOCK => 0xFF7F,

        // Numpad
        VK_NUMPAD0..=VK_NUMPAD9 => (vk - VK_NUMPAD0) as u64 + 0xFFB0,
        VK_MULTIPLY => 0xFFAA,
        VK_ADD => 0xFFAB,
        VK_SUBTRACT => 0xFFAD,
        VK_DECIMAL => 0xFFAE,
        VK_DIVIDE => 0xFFAF,

        // Punctuation
        VK_OEM_1 => 0x003B,
        VK_OEM_PLUS => 0x003D,
        VK_OEM_COMMA => 0x002C,
        VK_OEM_MINUS => 0x002D,
        VK_OEM_PERIOD => 0x002E,
        VK_OEM_2 => 0x002F,
        VK_OEM_3 => 0x0060,
        VK_OEM_4 => 0x005B,
        VK_OEM_5 => 0x005C,
        VK_OEM_6 => 0x005D,
        VK_OEM_7 => 0x0027,

        // Modifiers
        VK_SHIFT | VK_LSHIFT => 0xFFE1,
        VK_RSHIFT => 0xFFE2,
        VK_CONTROL | VK_LCONTROL => 0xFFE3,
        VK_RCONTROL => 0xFFE4,
        VK_MENU | VK_LMENU => 0xFFE9,
        VK_RMENU => 0xFFEA,
        VK_LWIN => 0xFFEB,
        VK_RWIN => 0xFFEC,

        _ => return None,
    };
    Some(sym)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vk_cg_roundtrip_function_keys() {
        for vk in VK_F1..=VK_F20 {
            let cg = vk_to_cg_keycode(vk).expect("Function key should map to CGKeyCode");
            assert_eq!(cg_keycode_to_vk(cg), vk as u32, "Roundtrip failed for F-key 0x{:X}", vk);
        }
    }

    #[test]
    fn test_vk_cg_roundtrip_letters_and_digits() {
        for vk in (b'A' as u16)..=(b'Z' as u16) {
            let cg = vk_to_cg_keycode(vk).expect("Letter should map to CGKeyCode");
            assert_eq!(cg_keycode_to_vk(cg), vk as u32);
        }
        for vk in (b'0' as u16)..=(b'9' as u16) {
            let cg = vk_to_cg_keycode(vk).expect("Digit should map to CGKeyCode");
            assert_eq!(cg_keycode_to_vk(cg), vk as u32);
        }
    }

    #[test]
    fn test_vk_cg_roundtrip_special_and_numpad() {
        let specials = [
            VK_SPACE, VK_RETURN, VK_TAB, VK_ESCAPE, VK_BACK, VK_DELETE, VK_INSERT,
            VK_HOME, VK_END, VK_PRIOR, VK_NEXT, VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN,
            VK_CAPITAL, VK_NUMPAD0, VK_NUMPAD1, VK_NUMPAD2, VK_NUMPAD3, VK_NUMPAD4,
            VK_NUMPAD5, VK_NUMPAD6, VK_NUMPAD7, VK_NUMPAD8, VK_NUMPAD9,
            VK_DECIMAL, VK_MULTIPLY, VK_ADD, VK_SUBTRACT, VK_DIVIDE,
            VK_OEM_1, VK_OEM_PLUS, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PERIOD,
            VK_OEM_2, VK_OEM_3, VK_OEM_4, VK_OEM_5, VK_OEM_6, VK_OEM_7,
        ];
        for vk in specials {
            let cg = vk_to_cg_keycode(vk).expect("Special key should map to CGKeyCode");
            assert_eq!(cg_keycode_to_vk(cg), vk as u32, "Roundtrip failed for 0x{:X}", vk);
        }
        assert_eq!(cg_keycode_to_vk(76), VK_RETURN as u32); // Numpad Enter
    }

    #[test]
    fn test_vk_cg_modifiers_and_lone_check() {
        let mods = [
            VK_LSHIFT, VK_RSHIFT, VK_LCONTROL, VK_RCONTROL,
            VK_LMENU, VK_RMENU, VK_LWIN, VK_RWIN,
        ];
        for vk in mods {
            assert!(is_lone_modifier(vk as u32));
            let cg = vk_to_cg_keycode(vk).expect("Modifier should map to CGKeyCode");
            assert_eq!(cg_keycode_to_vk(cg), vk as u32);
        }
        assert!(is_lone_modifier(VK_SHIFT as u32));
        assert!(is_lone_modifier(VK_CONTROL as u32));
        assert!(is_lone_modifier(VK_MENU as u32));
        assert!(!is_lone_modifier(VK_SPACE as u32));
        assert!(!is_lone_modifier(VK_F6 as u32));
    }

    #[test]
    fn test_vk_keysym_roundtrip_all_categories() {
        for vk in VK_F1..=VK_F24 {
            let sym = vk_to_keysym(vk).expect("F-key should map to X11 keysym");
            assert_eq!(keysym_to_vk(sym), vk as u32);
        }
        for vk in (b'A' as u16)..=(b'Z' as u16) {
            let sym = vk_to_keysym(vk).expect("Letter should map to X11 keysym");
            assert_eq!(keysym_to_vk(sym), vk as u32);
            // Uppercase keysym should also map to canonical VK
            assert_eq!(keysym_to_vk(vk as u64), vk as u32);
        }
        for vk in (b'0' as u16)..=(b'9' as u16) {
            let sym = vk_to_keysym(vk).expect("Digit should map to X11 keysym");
            assert_eq!(keysym_to_vk(sym), vk as u32);
        }
        let others = [
            VK_BACK, VK_TAB, VK_RETURN, VK_ESCAPE, VK_SPACE, VK_DELETE, VK_INSERT,
            VK_HOME, VK_LEFT, VK_UP, VK_RIGHT, VK_DOWN, VK_PRIOR, VK_NEXT, VK_END,
            VK_CAPITAL, VK_NUMLOCK,
            VK_NUMPAD0, VK_NUMPAD5, VK_NUMPAD9, VK_MULTIPLY, VK_ADD, VK_SUBTRACT,
            VK_DECIMAL, VK_DIVIDE,
            VK_OEM_1, VK_OEM_PLUS, VK_OEM_COMMA, VK_OEM_MINUS, VK_OEM_PERIOD,
            VK_OEM_2, VK_OEM_3, VK_OEM_4, VK_OEM_5, VK_OEM_6, VK_OEM_7,
            VK_LSHIFT, VK_RSHIFT, VK_LCONTROL, VK_RCONTROL, VK_LMENU, VK_RMENU,
            VK_LWIN, VK_RWIN,
        ];
        for vk in others {
            let sym = vk_to_keysym(vk).expect("Key should map to X11 keysym");
            assert_eq!(keysym_to_vk(sym), vk as u32, "Roundtrip failed for 0x{:X}", vk);
        }
        assert_eq!(keysym_to_vk(0xFF8D), VK_RETURN as u32); // XK_KP_Enter
    }
}
