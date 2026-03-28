use std::time::Duration;

/// Platform-abstracted timer for one-shot timeout scheduling.
pub trait PlatformTimer: Send + Sync {
    fn set_oneshot(&self, duration: Duration) -> anyhow::Result<()>;
    fn unset(&self) -> anyhow::Result<()>;
}

// Allow Arc<T> to be used as Box<dyn PlatformTimer>
impl<T: PlatformTimer> PlatformTimer for std::sync::Arc<T> {
    fn set_oneshot(&self, duration: Duration) -> anyhow::Result<()> {
        (**self).set_oneshot(duration)
    }
    fn unset(&self) -> anyhow::Result<()> {
        (**self).unset()
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use super::*;
    use nix::sys::time::TimeSpec;
    use nix::sys::timerfd::{ClockId, Expiration, TimerFd, TimerFlags, TimerSetTimeFlags};
    use std::os::unix::io::{AsRawFd, RawFd};

    pub struct LinuxTimer {
        timer: TimerFd,
    }

    impl LinuxTimer {
        pub fn new() -> anyhow::Result<Self> {
            let timer = TimerFd::new(ClockId::CLOCK_MONOTONIC, TimerFlags::empty())?;
            Ok(Self { timer })
        }

        pub fn as_raw_fd(&self) -> RawFd {
            self.timer.as_raw_fd()
        }
    }

    impl PlatformTimer for LinuxTimer {
        fn set_oneshot(&self, duration: Duration) -> anyhow::Result<()> {
            let expiration = Expiration::OneShot(TimeSpec::from_duration(duration));
            self.timer.set(expiration, TimerSetTimeFlags::empty())?;
            Ok(())
        }

        fn unset(&self) -> anyhow::Result<()> {
            self.timer.unset()?;
            Ok(())
        }
    }
}

#[cfg(target_os = "linux")]
pub use linux::LinuxTimer;
