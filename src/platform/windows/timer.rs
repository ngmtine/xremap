use crate::timer::PlatformTimer;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Windows timer implementation using deadline tracking.
/// The event loop polls `check_expired()` on each WM_TIMER tick.
pub struct WindowsTimer {
    armed: AtomicBool,
    deadline: Mutex<Option<Instant>>,
}

impl WindowsTimer {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            armed: AtomicBool::new(false),
            deadline: Mutex::new(None),
        })
    }

    /// Returns true and disarms if the timer has expired.
    pub fn check_expired(&self) -> bool {
        if !self.armed.load(Ordering::Relaxed) {
            return false;
        }
        if let Ok(guard) = self.deadline.lock() {
            if let Some(deadline) = *guard {
                if Instant::now() >= deadline {
                    self.armed.store(false, Ordering::Relaxed);
                    return true;
                }
            }
        }
        false
    }
}

impl PlatformTimer for WindowsTimer {
    fn set_oneshot(&self, duration: Duration) -> anyhow::Result<()> {
        if let Ok(mut guard) = self.deadline.lock() {
            *guard = Some(Instant::now() + duration);
        }
        self.armed.store(true, Ordering::Relaxed);
        Ok(())
    }

    fn unset(&self) -> anyhow::Result<()> {
        self.armed.store(false, Ordering::Relaxed);
        if let Ok(mut guard) = self.deadline.lock() {
            *guard = None;
        }
        Ok(())
    }
}
