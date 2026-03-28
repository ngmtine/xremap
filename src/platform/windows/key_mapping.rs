/// Bidirectional mapping between Windows Virtual Key codes and evdev scan codes.
/// The evdev values are used as the internal representation on all platforms.

use windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY;

// VK code constants (subset used in the mapping table)
const VK_ESCAPE: u16 = 0x1B;
const VK_1: u16 = 0x31;
const VK_2: u16 = 0x32;
const VK_3: u16 = 0x33;
const VK_4: u16 = 0x34;
const VK_5: u16 = 0x35;
const VK_6: u16 = 0x36;
const VK_7: u16 = 0x37;
const VK_8: u16 = 0x38;
const VK_9: u16 = 0x39;
const VK_0: u16 = 0x30;
const VK_OEM_MINUS: u16 = 0xBD;
const VK_OEM_PLUS: u16 = 0xBB;
const VK_BACK: u16 = 0x08;
const VK_TAB: u16 = 0x09;
const VK_Q: u16 = 0x51;
const VK_W: u16 = 0x57;
const VK_E: u16 = 0x45;
const VK_R: u16 = 0x52;
const VK_T: u16 = 0x54;
const VK_Y: u16 = 0x59;
const VK_U: u16 = 0x55;
const VK_I: u16 = 0x49;
const VK_O: u16 = 0x4F;
const VK_P: u16 = 0x50;
const VK_OEM_4: u16 = 0xDB; // [
const VK_OEM_6: u16 = 0xDD; // ]
const VK_RETURN: u16 = 0x0D;
const VK_LCONTROL: u16 = 0xA2;
const VK_A: u16 = 0x41;
const VK_S: u16 = 0x53;
const VK_D: u16 = 0x44;
const VK_F: u16 = 0x46;
const VK_G: u16 = 0x47;
const VK_H: u16 = 0x48;
const VK_J: u16 = 0x4A;
const VK_K: u16 = 0x4B;
const VK_L: u16 = 0x4C;
const VK_OEM_1: u16 = 0xBA; // ;
const VK_OEM_7: u16 = 0xDE; // '
const VK_OEM_3: u16 = 0xC0; // `
const VK_LSHIFT: u16 = 0xA0;
const VK_OEM_5: u16 = 0xDC; // backslash
const VK_Z: u16 = 0x5A;
const VK_X: u16 = 0x58;
const VK_C: u16 = 0x43;
const VK_V: u16 = 0x56;
const VK_B: u16 = 0x42;
const VK_N: u16 = 0x4E;
const VK_M: u16 = 0x4D;
const VK_OEM_COMMA: u16 = 0xBC;
const VK_OEM_PERIOD: u16 = 0xBE;
const VK_OEM_2: u16 = 0xBF; // /
const VK_RSHIFT: u16 = 0xA1;
const VK_MULTIPLY: u16 = 0x6A;
const VK_LMENU: u16 = 0xA4;
const VK_SPACE: u16 = 0x20;
const VK_CAPITAL: u16 = 0x14;
const VK_F1: u16 = 0x70;
const VK_F2: u16 = 0x71;
const VK_F3: u16 = 0x72;
const VK_F4: u16 = 0x73;
const VK_F5: u16 = 0x74;
const VK_F6: u16 = 0x75;
const VK_F7: u16 = 0x76;
const VK_F8: u16 = 0x77;
const VK_F9: u16 = 0x78;
const VK_F10: u16 = 0x79;
const VK_NUMLOCK: u16 = 0x90;
const VK_SCROLL: u16 = 0x91;
const VK_NUMPAD7: u16 = 0x67;
const VK_NUMPAD8: u16 = 0x68;
const VK_NUMPAD9: u16 = 0x69;
const VK_SUBTRACT: u16 = 0x6D;
const VK_NUMPAD4: u16 = 0x64;
const VK_NUMPAD5: u16 = 0x65;
const VK_NUMPAD6: u16 = 0x66;
const VK_ADD: u16 = 0x6B;
const VK_NUMPAD1: u16 = 0x61;
const VK_NUMPAD2: u16 = 0x62;
const VK_NUMPAD3: u16 = 0x63;
const VK_NUMPAD0: u16 = 0x60;
const VK_DECIMAL: u16 = 0x6E;
const VK_OEM_102: u16 = 0xE2;
const VK_F11: u16 = 0x7A;
const VK_F12: u16 = 0x7B;
const VK_RCONTROL: u16 = 0xA3;
const VK_DIVIDE: u16 = 0x6F;
const VK_SNAPSHOT: u16 = 0x2C;
const VK_RMENU: u16 = 0xA5;
const VK_HOME: u16 = 0x24;
const VK_UP: u16 = 0x26;
const VK_PRIOR: u16 = 0x21; // Page Up
const VK_LEFT: u16 = 0x25;
const VK_RIGHT: u16 = 0x27;
const VK_END: u16 = 0x23;
const VK_DOWN: u16 = 0x28;
const VK_NEXT: u16 = 0x22; // Page Down
const VK_INSERT: u16 = 0x2D;
const VK_DELETE: u16 = 0x2E;
const VK_VOLUME_MUTE: u16 = 0xAD;
const VK_VOLUME_DOWN: u16 = 0xAE;
const VK_VOLUME_UP: u16 = 0xAF;
const VK_PAUSE: u16 = 0x13;
const VK_LWIN: u16 = 0x5B;
const VK_RWIN: u16 = 0x5C;
const VK_APPS: u16 = 0x5D;
const VK_F13: u16 = 0x7C;
const VK_F14: u16 = 0x7D;
const VK_F15: u16 = 0x7E;
const VK_F16: u16 = 0x7F;
const VK_F17: u16 = 0x80;
const VK_F18: u16 = 0x81;
const VK_F19: u16 = 0x82;
const VK_F20: u16 = 0x83;
const VK_F21: u16 = 0x84;
const VK_F22: u16 = 0x85;
const VK_F23: u16 = 0x86;
const VK_F24: u16 = 0x87;

/// (Windows VK code, evdev scan code) pairs.
/// Ordering does not matter — O(1) lookup tables are built at init.
static VK_TO_EVDEV_TABLE: &[(u16, u16)] = &[
    (VK_ESCAPE, 1),       // KEY_ESC
    (VK_1, 2),            // KEY_1
    (VK_2, 3),            // KEY_2
    (VK_3, 4),            // KEY_3
    (VK_4, 5),            // KEY_4
    (VK_5, 6),            // KEY_5
    (VK_6, 7),            // KEY_6
    (VK_7, 8),            // KEY_7
    (VK_8, 9),            // KEY_8
    (VK_9, 10),           // KEY_9
    (VK_0, 11),           // KEY_0
    (VK_OEM_MINUS, 12),   // KEY_MINUS
    (VK_OEM_PLUS, 13),    // KEY_EQUAL
    (VK_BACK, 14),        // KEY_BACKSPACE
    (VK_TAB, 15),         // KEY_TAB
    (VK_Q, 16),           // KEY_Q
    (VK_W, 17),           // KEY_W
    (VK_E, 18),           // KEY_E
    (VK_R, 19),           // KEY_R
    (VK_T, 20),           // KEY_T
    (VK_Y, 21),           // KEY_Y
    (VK_U, 22),           // KEY_U
    (VK_I, 23),           // KEY_I
    (VK_O, 24),           // KEY_O
    (VK_P, 25),           // KEY_P
    (VK_OEM_4, 26),       // KEY_LEFTBRACE [
    (VK_OEM_6, 27),       // KEY_RIGHTBRACE ]
    (VK_RETURN, 28),      // KEY_ENTER
    (VK_LCONTROL, 29),    // KEY_LEFTCTRL
    (VK_A, 30),           // KEY_A
    (VK_S, 31),           // KEY_S
    (VK_D, 32),           // KEY_D
    (VK_F, 33),           // KEY_F
    (VK_G, 34),           // KEY_G
    (VK_H, 35),           // KEY_H
    (VK_J, 36),           // KEY_J
    (VK_K, 37),           // KEY_K
    (VK_L, 38),           // KEY_L
    (VK_OEM_1, 39),       // KEY_SEMICOLON
    (VK_OEM_7, 40),       // KEY_APOSTROPHE
    (VK_OEM_3, 41),       // KEY_GRAVE
    (VK_LSHIFT, 42),      // KEY_LEFTSHIFT
    (VK_OEM_5, 43),       // KEY_BACKSLASH
    (VK_Z, 44),           // KEY_Z
    (VK_X, 45),           // KEY_X
    (VK_C, 46),           // KEY_C
    (VK_V, 47),           // KEY_V
    (VK_B, 48),           // KEY_B
    (VK_N, 49),           // KEY_N
    (VK_M, 50),           // KEY_M
    (VK_OEM_COMMA, 51),   // KEY_COMMA
    (VK_OEM_PERIOD, 52),  // KEY_DOT
    (VK_OEM_2, 53),       // KEY_SLASH
    (VK_RSHIFT, 54),      // KEY_RIGHTSHIFT
    (VK_MULTIPLY, 55),    // KEY_KPASTERISK
    (VK_LMENU, 56),       // KEY_LEFTALT
    (VK_SPACE, 57),       // KEY_SPACE
    (VK_CAPITAL, 58),     // KEY_CAPSLOCK
    (VK_F1, 59),          // KEY_F1
    (VK_F2, 60),          // KEY_F2
    (VK_F3, 61),          // KEY_F3
    (VK_F4, 62),          // KEY_F4
    (VK_F5, 63),          // KEY_F5
    (VK_F6, 64),          // KEY_F6
    (VK_F7, 65),          // KEY_F7
    (VK_F8, 66),          // KEY_F8
    (VK_F9, 67),          // KEY_F9
    (VK_F10, 68),         // KEY_F10
    (VK_NUMLOCK, 69),     // KEY_NUMLOCK
    (VK_SCROLL, 70),      // KEY_SCROLLLOCK
    (VK_NUMPAD7, 71),     // KEY_KP7
    (VK_NUMPAD8, 72),     // KEY_KP8
    (VK_NUMPAD9, 73),     // KEY_KP9
    (VK_SUBTRACT, 74),    // KEY_KPMINUS
    (VK_NUMPAD4, 75),     // KEY_KP4
    (VK_NUMPAD5, 76),     // KEY_KP5
    (VK_NUMPAD6, 77),     // KEY_KP6
    (VK_ADD, 78),         // KEY_KPPLUS
    (VK_NUMPAD1, 79),     // KEY_KP1
    (VK_NUMPAD2, 80),     // KEY_KP2
    (VK_NUMPAD3, 81),     // KEY_KP3
    (VK_NUMPAD0, 82),     // KEY_KP0
    (VK_DECIMAL, 83),     // KEY_KPDOT
    (VK_OEM_102, 86),     // KEY_102ND
    (VK_F11, 87),         // KEY_F11
    (VK_F12, 88),         // KEY_F12
    (VK_RCONTROL, 97),    // KEY_RIGHTCTRL
    (VK_DIVIDE, 98),      // KEY_KPSLASH
    (VK_SNAPSHOT, 99),    // KEY_SYSRQ
    (VK_RMENU, 100),      // KEY_RIGHTALT
    (VK_HOME, 102),       // KEY_HOME
    (VK_UP, 103),         // KEY_UP
    (VK_PRIOR, 104),      // KEY_PAGEUP
    (VK_LEFT, 105),       // KEY_LEFT
    (VK_RIGHT, 106),      // KEY_RIGHT
    (VK_END, 107),        // KEY_END
    (VK_DOWN, 108),       // KEY_DOWN
    (VK_NEXT, 109),       // KEY_PAGEDOWN
    (VK_INSERT, 110),     // KEY_INSERT
    (VK_DELETE, 111),     // KEY_DELETE
    (VK_VOLUME_MUTE, 113), // KEY_MUTE
    (VK_VOLUME_DOWN, 114), // KEY_VOLUMEDOWN
    (VK_VOLUME_UP, 115),  // KEY_VOLUMEUP
    (VK_PAUSE, 119),      // KEY_PAUSE
    (VK_LWIN, 125),       // KEY_LEFTMETA
    (VK_RWIN, 126),       // KEY_RIGHTMETA
    (VK_APPS, 127),       // KEY_COMPOSE
    (VK_F13, 183),        // KEY_F13
    (VK_F14, 184),        // KEY_F14
    (VK_F15, 185),        // KEY_F15
    (VK_F16, 186),        // KEY_F16
    (VK_F17, 187),        // KEY_F17
    (VK_F18, 188),        // KEY_F18
    (VK_F19, 189),        // KEY_F19
    (VK_F20, 190),        // KEY_F20
    (VK_F21, 191),        // KEY_F21
    (VK_F22, 192),        // KEY_F22
    (VK_F23, 193),        // KEY_F23
    (VK_F24, 194),        // KEY_F24
];

use std::sync::OnceLock;

/// O(1) lookup arrays, lazily initialized from VK_TO_EVDEV_TABLE.
struct LookupTables {
    /// VK code (index) -> evdev code. Size 256, 0 = unmapped.
    vk_to_evdev: [u16; 256],
    /// evdev code (index) -> VK code. Size 256, 0 = unmapped.
    evdev_to_vk: [u16; 256],
}

static LOOKUP: OnceLock<LookupTables> = OnceLock::new();

fn get_lookup() -> &'static LookupTables {
    LOOKUP.get_or_init(|| {
        let mut vk_to_evdev = [0u16; 256];
        let mut evdev_to_vk = [0u16; 256];
        for &(vk, evdev) in VK_TO_EVDEV_TABLE {
            if (vk as usize) < 256 {
                vk_to_evdev[vk as usize] = evdev;
            }
            if (evdev as usize) < 256 {
                evdev_to_vk[evdev as usize] = vk;
            }
        }
        LookupTables { vk_to_evdev, evdev_to_vk }
    })
}

/// Convert a Windows VK code to an evdev scan code. O(1).
pub fn vk_to_evdev(vk_code: u16, _scan_code: u16) -> u16 {
    let tables = get_lookup();
    if (vk_code as usize) < 256 {
        tables.vk_to_evdev[vk_code as usize]
    } else {
        0
    }
}

/// Convert an evdev scan code to a Windows VK code. O(1).
pub fn evdev_to_vk(evdev_code: u16) -> VIRTUAL_KEY {
    let tables = get_lookup();
    if (evdev_code as usize) < 256 {
        VIRTUAL_KEY(tables.evdev_to_vk[evdev_code as usize])
    } else {
        VIRTUAL_KEY(0)
    }
}

/// Extended keys that require KEYEVENTF_EXTENDEDKEY flag.
/// These are evdev codes for keys that have 0xE0 prefix scan codes on Windows.
static EXTENDED_EVDEV_CODES: &[u16] = &[
    96,  // KEY_KPENTER
    97,  // KEY_RIGHTCTRL
    98,  // KEY_KPSLASH
    99,  // KEY_SYSRQ (PrintScreen)
    100, // KEY_RIGHTALT
    102, // KEY_HOME
    103, // KEY_UP
    104, // KEY_PAGEUP
    105, // KEY_LEFT
    106, // KEY_RIGHT
    107, // KEY_END
    108, // KEY_DOWN
    109, // KEY_PAGEDOWN
    110, // KEY_INSERT
    111, // KEY_DELETE
    113, // KEY_MUTE
    114, // KEY_VOLUMEDOWN
    115, // KEY_VOLUMEUP
    119, // KEY_PAUSE
    125, // KEY_LEFTMETA
    126, // KEY_RIGHTMETA
    127, // KEY_COMPOSE (Apps)
];

/// Returns true if the evdev code corresponds to a Windows extended key.
pub fn is_extended_key(evdev_code: u16) -> bool {
    EXTENDED_EVDEV_CODES.contains(&evdev_code)
}

/// Convert an evdev scan code to a Windows hardware scan code.
/// Extended keys return their base scan code (without 0xE0 prefix);
/// the caller must set KEYEVENTF_EXTENDEDKEY separately.
pub fn evdev_to_scan(evdev_code: u16) -> u16 {
    // Evdev codes 1-88 map directly to AT scan code set 1.
    // Extended keys need specific mappings.
    match evdev_code {
        96 => 0x1C,  // KEY_KPENTER
        97 => 0x1D,  // KEY_RIGHTCTRL
        98 => 0x35,  // KEY_KPSLASH
        99 => 0x37,  // KEY_SYSRQ (PrintScreen)
        100 => 0x38, // KEY_RIGHTALT
        102 => 0x47, // KEY_HOME
        103 => 0x48, // KEY_UP
        104 => 0x49, // KEY_PAGEUP
        105 => 0x4B, // KEY_LEFT
        106 => 0x4D, // KEY_RIGHT
        107 => 0x4F, // KEY_END
        108 => 0x50, // KEY_DOWN
        109 => 0x51, // KEY_PAGEDOWN
        110 => 0x52, // KEY_INSERT
        111 => 0x53, // KEY_DELETE
        113 => 0x20, // KEY_MUTE
        114 => 0x2E, // KEY_VOLUMEDOWN
        115 => 0x30, // KEY_VOLUMEUP
        119 => 0x45, // KEY_PAUSE (special case, but mark as extended)
        125 => 0x5B, // KEY_LEFTMETA
        126 => 0x5C, // KEY_RIGHTMETA
        127 => 0x5D, // KEY_COMPOSE (Apps)
        // Standard keys: evdev code matches AT scan code set 1
        code => code,
    }
}
