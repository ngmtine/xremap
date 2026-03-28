use crate::platform::OutputSink;
use crate::platform::windows::key_mapping;
use std::io;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_SCANCODE,
};

pub struct SendInputSink;

impl SendInputSink {
    pub fn new() -> Self {
        Self
    }
}

impl OutputSink for SendInputSink {
    fn emit_key(&mut self, code: u16, value: i32) -> io::Result<()> {
        let vk = key_mapping::evdev_to_vk(code);
        let scan = key_mapping::evdev_to_scan(code);
        let mut flags = KEYEVENTF_SCANCODE;
        if value == 0 {
            // Release
            flags |= KEYEVENTF_KEYUP;
        }
        // value == 2 (Repeat) is treated as another press

        let input = INPUT {
            r#type: INPUT_KEYBOARD,
            Anonymous: INPUT_0 {
                ki: KEYBDINPUT {
                    wVk: vk,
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
        // On Windows, we only handle key events (type == 1 == EV_KEY)
        if r#type == 1 {
            self.emit_key(code, value)
        } else {
            Ok(())
        }
    }
}
