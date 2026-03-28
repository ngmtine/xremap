use crate::platform::windows::key_mapping;
use log::debug;

/// Represents the state from a low-level keyboard hook callback.
pub struct KeyboardHookEvent {
    /// evdev-compatible key code (converted from Windows scan code)
    pub code: u16,
    /// 1 = press, 0 = release, 2 = repeat
    pub value: i32,
}

/// Manages the Windows low-level keyboard hook.
pub struct KeyboardHookInput {
    /// Track pressed keys to synthesize repeat events
    pressed_keys: std::collections::HashSet<u16>,
}

impl KeyboardHookInput {
    pub fn new() -> Self {
        Self {
            pressed_keys: std::collections::HashSet::new(),
        }
    }

    /// Convert a Windows hook callback into an evdev-compatible event.
    /// Returns None if the key could not be mapped.
    ///
    /// `vk_code`: KBDLLHOOKSTRUCT.vkCode
    /// `scan_code`: KBDLLHOOKSTRUCT.scanCode
    /// `flags`: KBDLLHOOKSTRUCT.flags (bit 0 = extended, bit 7 = key up)
    pub fn translate_hook_event(&mut self, vk_code: u16, scan_code: u16, flags: u32) -> Option<KeyboardHookEvent> {
        let evdev_code = key_mapping::scan_to_evdev(scan_code, vk_code, flags);
        if evdev_code == 0 {
            debug!("Unmapped key: VK=0x{:04X} scan=0x{:04X} flags=0x{:08X}", vk_code, scan_code, flags);
            return None;
        }

        // LLKHF_UP = 0x80
        let is_release = (flags & 0x80) != 0;

        let value = if is_release {
            self.pressed_keys.remove(&evdev_code);
            0 // Release
        } else if self.pressed_keys.contains(&evdev_code) {
            2 // Repeat (key was already pressed)
        } else {
            self.pressed_keys.insert(evdev_code);
            1 // Press
        };

        Some(KeyboardHookEvent {
            code: evdev_code,
            value,
        })
    }
}
