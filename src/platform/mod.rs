use std::io;

/// Platform-abstracted output device for emitting synthetic input events.
pub trait OutputSink {
    /// Emit a single key event (type=EV_KEY equivalent).
    fn emit_key(&mut self, code: u16, value: i32) -> io::Result<()>;
    /// Emit a single relative event (type=EV_RELATIVE equivalent).
    fn emit_relative(&mut self, code: u16, value: i32) -> io::Result<()>;
    /// Emit a batch of relative events atomically (without sync events between them).
    fn emit_relative_batch(&mut self, events: &[(u16, i32)]) -> io::Result<()>;
    /// Emit a raw event (platform-specific passthrough).
    fn emit_raw(&mut self, r#type: u16, code: u16, value: i32) -> io::Result<()>;
}

/// Platform-abstracted process spawner for running external commands.
pub trait ProcessSpawner {
    fn spawn_detached(&mut self, command: &[String]);
}

#[cfg(target_os = "linux")]
pub mod linux;

#[cfg(target_os = "windows")]
pub mod windows;
