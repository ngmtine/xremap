use crate::platform::windows::key_mapping;
use log::debug;

/// Represents the state from a low-level keyboard hook callback.
pub struct KeyboardHookEvent {
    /// evdev-compatible key code (converted from Windows VK code)
    pub code: u16,
    /// 1 = press, 0 = release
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
    /// Returns None if the key should not be processed (e.g., injected by us).
    pub fn translate_hook_event(&mut self, vk_code: u16, scan_code: u16, flags: u32) -> Option<KeyboardHookEvent> {
        let evdev_code = key_mapping::vk_to_evdev(vk_code, scan_code);
        if evdev_code == 0 {
            debug!("Unmapped VK code: 0x{:04X}, scan: 0x{:04X}", vk_code, scan_code);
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
