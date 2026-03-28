#[cfg(target_os = "linux")]
pub use evdev::KeyCode as Key;

#[cfg(target_os = "windows")]
mod windows_key;
#[cfg(target_os = "windows")]
pub use windows_key::Key;
