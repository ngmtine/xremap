use crate::timer::PlatformTimer;
use std::cell::RefCell;
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use std::os::unix::io::RawFd;

static RESOLUTION: Duration = Duration::from_millis(1);

#[derive(Debug)]
struct State {
    delays: Vec<Instant>,
}

pub struct TimeoutManager {
    timer: Box<dyn PlatformTimer>,
    #[cfg(target_os = "linux")]
    timer_fd: RawFd,
    state: RefCell<State>,
}

// Manual Debug impl since Box<dyn PlatformTimer> doesn't implement Debug
impl std::fmt::Debug for TimeoutManager {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TimeoutManager")
            .field("state", &self.state)
            .finish()
    }
}

impl TimeoutManager {
    #[cfg(target_os = "linux")]
    pub fn new() -> Self {
        let linux_timer = crate::timer::LinuxTimer::new().unwrap();
        let timer_fd = linux_timer.as_raw_fd();
        Self {
            timer: Box::new(linux_timer),
            timer_fd,
            state: RefCell::new(State { delays: vec![] }),
        }
    }

    #[cfg(target_os = "linux")]
    pub fn get_timer_fd(&self) -> RawFd {
        self.timer_fd
    }

    pub fn set_timeout(&self, delay: Duration) -> anyhow::Result<()> {
        self.timer.set_oneshot(RESOLUTION)?;
        self.state.borrow_mut().delays.push(Instant::now() + delay);
        Ok(())
    }

    pub fn need_timeout(&self) -> anyhow::Result<bool> {
        let mut state = self.state.borrow_mut();
        let now = Instant::now();

        let need_timeout = state.delays.iter().any(|timeout_inst| timeout_inst <= &now);
        state.delays.retain(|&timeout_inst| timeout_inst > now);

        if state.delays.is_empty() {
            self.timer.unset()?;
        } else {
            self.timer.set_oneshot(RESOLUTION)?;
        }

        Ok(need_timeout)
    }
}
