use crate::timer::PlatformTimer;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// Windows timer implementation using a simple flag-based approach.
/// The event loop checks the flag periodically via WM_TIMER.
pub struct WindowsTimer {
    armed: Arc<AtomicBool>,
}

impl WindowsTimer {
    pub fn new() -> anyhow::Result<Self> {
        Ok(Self {
            armed: Arc::new(AtomicBool::new(false)),
        })
    }

    pub fn is_armed(&self) -> bool {
        self.armed.load(Ordering::Relaxed)
    }
}

impl PlatformTimer for WindowsTimer {
    fn set_oneshot(&self, _duration: Duration) -> anyhow::Result<()> {
        self.armed.store(true, Ordering::Relaxed);
        Ok(())
    }

    fn unset(&self) -> anyhow::Result<()> {
        self.armed.store(false, Ordering::Relaxed);
        Ok(())
    }
}
