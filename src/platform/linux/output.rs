use crate::platform::OutputSink;
use evdev::{uinput::VirtualDevice, EventType, InputEvent};
use std::io;

pub struct EvdevOutputSink {
    device: VirtualDevice,
}

impl EvdevOutputSink {
    pub fn new(device: VirtualDevice) -> Self {
        Self { device }
    }
}

impl OutputSink for EvdevOutputSink {
    fn emit_key(&mut self, code: u16, value: i32) -> io::Result<()> {
        let event = InputEvent::new_now(EventType::KEY.0, code, value);
        self.device.emit(&[event])
    }

    fn emit_relative(&mut self, code: u16, value: i32) -> io::Result<()> {
        let event = InputEvent::new_now(EventType::RELATIVE.0, code, value);
        self.device.emit(&[event])
    }

    fn emit_relative_batch(&mut self, events: &[(u16, i32)]) -> io::Result<()> {
        let input_events: Vec<InputEvent> = events
            .iter()
            .map(|(code, value)| InputEvent::new_now(EventType::RELATIVE.0, *code, *value))
            .collect();
        self.device.emit(&input_events)
    }

    fn emit_raw(&mut self, r#type: u16, code: u16, value: i32) -> io::Result<()> {
        let event = InputEvent::new_now(r#type, code, value);
        self.device.emit(&[event])
    }
}
