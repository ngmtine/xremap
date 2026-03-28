use crate::platform::ProcessSpawner;
use log::{debug, error};
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

/// CREATE_NEW_PROCESS_GROUP | DETACHED_PROCESS
const DETACHED_FLAGS: u32 = 0x00000008 | 0x00000200;

pub struct WindowsProcessSpawner;

impl WindowsProcessSpawner {
    pub fn new() -> Self {
        Self
    }
}

impl ProcessSpawner for WindowsProcessSpawner {
    fn spawn_detached(&mut self, command: &[String]) {
        debug!("Running command: {command:?}");
        match Command::new(&command[0])
            .args(&command[1..])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .creation_flags(DETACHED_FLAGS)
            .spawn()
        {
            Ok(child) => {
                debug!("Process started: {:?}, pid {}", command, child.id());
            }
            Err(e) => {
                error!("Error running command: {e:?}");
            }
        }
    }
}
