/// Bidirectional mapping between Windows scan codes and evdev key codes.
///
/// Design: Use hardware scan codes (from KBDLLHOOKSTRUCT.scanCode) as the
/// primary input for vk_to_evdev, because scan codes represent physical key
/// positions and are keyboard-layout independent. This correctly handles
/// Japanese, German, French, and other non-US layouts.
///
/// AT scan code set 1 values 1-88 map 1:1 to evdev codes.
/// Extended keys (0xE0 prefix) and special keys need explicit mapping.

use windows::Win32::UI::Input::KeyboardAndMouse::VIRTUAL_KEY;

/// LLKHF_EXTENDED = 0x01 (from KBDLLHOOKSTRUCT.flags)
pub const LLKHF_EXTENDED: u32 = 0x01;

/// Convert a Windows keyboard hook event to an evdev scan code.
///
/// Uses the hardware scan code as primary source, with VK code as fallback
/// for keys that share scan codes (e.g., Pause, NumLock).
///
/// `scan_code`: KBDLLHOOKSTRUCT.scanCode (hardware scan code, without 0xE0 prefix)
/// `vk_code`: KBDLLHOOKSTRUCT.vkCode
/// `flags`: KBDLLHOOKSTRUCT.flags (bit 0 = extended key flag)
pub fn scan_to_evdev(scan_code: u16, vk_code: u16, flags: u32) -> u16 {
    let is_extended = (flags & LLKHF_EXTENDED) != 0;

    if is_extended {
        // Extended keys (0xE0 prefix in raw scan code)
        return match scan_code {
            0x1C => 96,  // KEY_KPENTER
            0x1D => 97,  // KEY_RIGHTCTRL
            0x35 => 98,  // KEY_KPSLASH
            0x37 => 99,  // KEY_SYSRQ (PrintScreen)
            0x38 => 100, // KEY_RIGHTALT
            0x47 => 102, // KEY_HOME
            0x48 => 103, // KEY_UP
            0x49 => 104, // KEY_PAGEUP
            0x4B => 105, // KEY_LEFT
            0x4D => 106, // KEY_RIGHT
            0x4F => 107, // KEY_END
            0x50 => 108, // KEY_DOWN
            0x51 => 109, // KEY_PAGEDOWN
            0x52 => 110, // KEY_INSERT
            0x53 => 111, // KEY_DELETE
            0x5B => 125, // KEY_LEFTMETA (Win)
            0x5C => 126, // KEY_RIGHTMETA (Win)
            0x5D => 127, // KEY_COMPOSE (Apps/Menu)
            0x20 => 113, // KEY_MUTE
            0x2E => 114, // KEY_VOLUMEDOWN
            0x30 => 115, // KEY_VOLUMEUP
            0x19 => 163, // KEY_NEXTSONG
            0x10 => 165, // KEY_PREVIOUSSONG
            0x22 => 164, // KEY_PLAYPAUSE
            0x24 => 166, // KEY_STOPCD
            0x6A => 210, // KEY_PRINT
            _ => 0,
        };
    }

    // Non-extended keys: AT scan code set 1 maps 1:1 to evdev for codes 1-88
    if scan_code >= 1 && scan_code <= 88 {
        return scan_code;
    }

    // Japanese keyboard specific keys and other special keys
    match scan_code {
        0x5C => 89,  // KEY_RO (JP ろ / backslash)
        0x70 => 90,  // KEY_KATAKANA
        0x73 => 89,  // KEY_RO (alternative scan code)
        0x79 => 92,  // KEY_HENKAN (変換)
        0x7B => 94,  // KEY_MUHENKAN (無変換)
        0x7D => 124, // KEY_YEN (JP ¥)
        _ => {
            // Fallback: use VK code for keys we can't identify by scan code
            vk_fallback(vk_code)
        }
    }
}

/// Fallback VK-code-based mapping for keys not identifiable by scan code.
fn vk_fallback(vk_code: u16) -> u16 {
    match vk_code {
        0x13 => 119, // VK_PAUSE -> KEY_PAUSE
        0x90 => 69,  // VK_NUMLOCK -> KEY_NUMLOCK
        0x91 => 70,  // VK_SCROLL -> KEY_SCROLLLOCK
        0xAD => 113, // VK_VOLUME_MUTE -> KEY_MUTE
        0xAE => 114, // VK_VOLUME_DOWN -> KEY_VOLUMEDOWN
        0xAF => 115, // VK_VOLUME_UP -> KEY_VOLUMEUP
        _ => 0,      // KEY_RESERVED = unmapped
    }
}

/// Extended keys that require KEYEVENTF_EXTENDEDKEY flag when sending via SendInput.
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
    125, // KEY_LEFTMETA
    126, // KEY_RIGHTMETA
    127, // KEY_COMPOSE (Apps)
];

/// Returns true if the evdev code corresponds to a Windows extended key.
pub fn is_extended_key(evdev_code: u16) -> bool {
    EXTENDED_EVDEV_CODES.contains(&evdev_code)
}

/// Convert an evdev scan code to a Windows hardware scan code for SendInput.
/// Extended keys return their base scan code (without 0xE0 prefix);
/// the caller must set KEYEVENTF_EXTENDEDKEY separately.
pub fn evdev_to_scan(evdev_code: u16) -> u16 {
    match evdev_code {
        // Extended keys: evdev -> base scan code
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
        125 => 0x5B, // KEY_LEFTMETA
        126 => 0x5C, // KEY_RIGHTMETA
        127 => 0x5D, // KEY_COMPOSE (Apps)
        // Japanese keys
        89 => 0x73,  // KEY_RO
        92 => 0x79,  // KEY_HENKAN
        94 => 0x7B,  // KEY_MUHENKAN
        124 => 0x7D, // KEY_YEN
        // Standard keys 1-88: evdev code = AT scan code set 1
        code => code,
    }
}

/// Convert an evdev scan code to a Windows VK code for SendInput.
/// Used alongside evdev_to_scan. Returns VK 0 if no mapping exists.
#[allow(dead_code)]
pub fn evdev_to_vk(evdev_code: u16) -> VIRTUAL_KEY {
    let vk = match evdev_code {
        1 => 0x1B,   // KEY_ESC -> VK_ESCAPE
        2 => 0x31,   // KEY_1
        3 => 0x32,   // KEY_2
        4 => 0x33,   // KEY_3
        5 => 0x34,   // KEY_4
        6 => 0x35,   // KEY_5
        7 => 0x36,   // KEY_6
        8 => 0x37,   // KEY_7
        9 => 0x38,   // KEY_8
        10 => 0x39,  // KEY_9
        11 => 0x30,  // KEY_0
        14 => 0x08,  // KEY_BACKSPACE -> VK_BACK
        15 => 0x09,  // KEY_TAB
        16 => 0x51,  // KEY_Q
        17 => 0x57,  // KEY_W
        18 => 0x45,  // KEY_E
        19 => 0x52,  // KEY_R
        20 => 0x54,  // KEY_T
        21 => 0x59,  // KEY_Y
        22 => 0x55,  // KEY_U
        23 => 0x49,  // KEY_I
        24 => 0x4F,  // KEY_O
        25 => 0x50,  // KEY_P
        28 => 0x0D,  // KEY_ENTER -> VK_RETURN
        29 => 0xA2,  // KEY_LEFTCTRL -> VK_LCONTROL
        30 => 0x41,  // KEY_A
        31 => 0x53,  // KEY_S
        32 => 0x44,  // KEY_D
        33 => 0x46,  // KEY_F
        34 => 0x47,  // KEY_G
        35 => 0x48,  // KEY_H
        36 => 0x4A,  // KEY_J
        37 => 0x4B,  // KEY_K
        38 => 0x4C,  // KEY_L
        42 => 0xA0,  // KEY_LEFTSHIFT -> VK_LSHIFT
        44 => 0x5A,  // KEY_Z
        45 => 0x58,  // KEY_X
        46 => 0x43,  // KEY_C
        47 => 0x56,  // KEY_V
        48 => 0x42,  // KEY_B
        49 => 0x4E,  // KEY_N
        50 => 0x4D,  // KEY_M
        54 => 0xA1,  // KEY_RIGHTSHIFT -> VK_RSHIFT
        55 => 0x6A,  // KEY_KPASTERISK -> VK_MULTIPLY
        56 => 0xA4,  // KEY_LEFTALT -> VK_LMENU
        57 => 0x20,  // KEY_SPACE
        58 => 0x14,  // KEY_CAPSLOCK -> VK_CAPITAL
        59..=68 => 0x70 + (evdev_code - 59) as u16, // KEY_F1-F10
        69 => 0x90,  // KEY_NUMLOCK
        70 => 0x91,  // KEY_SCROLLLOCK
        71..=73 => 0x67 + (evdev_code - 71) as u16, // KP7-KP9
        74 => 0x6D,  // KEY_KPMINUS -> VK_SUBTRACT
        75..=77 => 0x64 + (evdev_code - 75) as u16, // KP4-KP6
        78 => 0x6B,  // KEY_KPPLUS -> VK_ADD
        79..=81 => 0x61 + (evdev_code - 79) as u16, // KP1-KP3
        82 => 0x60,  // KEY_KP0
        83 => 0x6E,  // KEY_KPDOT -> VK_DECIMAL
        87 => 0x7A,  // KEY_F11
        88 => 0x7B,  // KEY_F12
        // Extended keys
        96 => 0x0D,  // KEY_KPENTER -> VK_RETURN
        97 => 0xA3,  // KEY_RIGHTCTRL -> VK_RCONTROL
        98 => 0x6F,  // KEY_KPSLASH -> VK_DIVIDE
        99 => 0x2C,  // KEY_SYSRQ -> VK_SNAPSHOT
        100 => 0xA5, // KEY_RIGHTALT -> VK_RMENU
        102 => 0x24, // KEY_HOME
        103 => 0x26, // KEY_UP
        104 => 0x21, // KEY_PAGEUP -> VK_PRIOR
        105 => 0x25, // KEY_LEFT
        106 => 0x27, // KEY_RIGHT
        107 => 0x23, // KEY_END
        108 => 0x28, // KEY_DOWN
        109 => 0x22, // KEY_PAGEDOWN -> VK_NEXT
        110 => 0x2D, // KEY_INSERT
        111 => 0x2E, // KEY_DELETE
        119 => 0x13, // KEY_PAUSE
        125 => 0x5B, // KEY_LEFTMETA -> VK_LWIN
        126 => 0x5C, // KEY_RIGHTMETA -> VK_RWIN
        127 => 0x5D, // KEY_COMPOSE -> VK_APPS
        // Japanese keys
        92 => 0x1C,  // KEY_HENKAN (use IME convert VK)
        94 => 0x1D,  // KEY_MUHENKAN (use IME non-convert VK)
        _ => 0,
    };
    VIRTUAL_KEY(vk)
}
