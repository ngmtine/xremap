use crate::platform::OutputSink;
use crate::platform::windows::key_mapping;
use std::io;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    KEYEVENTF_SCANCODE, VIRTUAL_KEY,
};

pub struct SendInputSink;

impl SendInputSink {
    pub fn new() -> Self {
        Self
    }
}

impl OutputSink for SendInputSink {
    fn emit_key(&mut self, code: u16, value: i32) -> io::Result<()> {
        let scan = key_mapping::evdev_to_scan(code);
        let mut flags = KEYEVENTF_SCANCODE;
        if key_mapping::is_extended_key(code) {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if value == 0 {
            flags |= KEYEVENTF_KEYUP;
        }

        // Use scan code mode (wVk = 0) for layout-independent key emission.
        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: VIRTUAL_KEY(0),
                    wScan: scan,
                    dwFlags: flags,
                    time: 0,
                    dwExtraInfo: super::event_loop::XREMAP_INJECTED,
                },
            },
        };

        let sent = unsafe { SendInput(&[input], std::mem::size_of::<INPUT>() as i32) };
        if sent == 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }

    fn emit_relative(&mut self, _code: u16, _value: i32) -> io::Result<()> {
        // Mouse relative events - TODO: implement with SendInput + MOUSEINPUT
        Ok(())
    }

    fn emit_relative_batch(&mut self, _events: &[(u16, i32)]) -> io::Result<()> {
        // Mouse movement batch - TODO: implement
        Ok(())
    }

    fn emit_raw(&mut self, r#type: u16, code: u16, value: i32) -> io::Result<()> {
        // On Windows, only key events (type == 1 == EV_KEY) are supported.
        // Other event types (EV_SYN, EV_REL, etc.) are Linux-specific and ignored.
        if r#type == 1 {
            self.emit_key(code, value)
        } else {
            Ok(())
        }
    }
}
