use crate::key::Key;
use crate::platform::{OutputSink, ProcessSpawner};
use crate::throttle_emit::ThrottleEmit;
use log::debug;
use std::thread;

use crate::event::RelativeEvent;
use crate::{action::Action, event::KeyEvent};

pub struct ActionDispatcher {
    output: Box<dyn OutputSink>,
    process_spawner: Box<dyn ProcessSpawner>,
    throttle_emit: Option<ThrottleEmit>,
}

impl ActionDispatcher {
    pub fn new(
        output: Box<dyn OutputSink>,
        process_spawner: Box<dyn ProcessSpawner>,
        throttle_emit: Option<ThrottleEmit>,
    ) -> ActionDispatcher {
        ActionDispatcher {
            output,
            process_spawner,
            throttle_emit,
        }
    }

    // Execute Actions created by EventHandler. This should be the only public method of ActionDispatcher.
    pub fn on_action<F>(&mut self, action: Action, mut run: F) -> anyhow::Result<()>
    where
        F: FnMut(&Vec<String>) -> anyhow::Result<bool>,
    {
        match action {
            Action::KeyEvent(key_event) => self.on_key_event(key_event)?,
            Action::RelativeEvent(relative_event) => self.on_relative_event(relative_event)?,
            Action::MouseMovementEventCollection(mouse_movement_events) => {
                // Sending all mouse movement events at once, unseparated by synchronization events.
                self.send_mousemovement_event_batch(mouse_movement_events)?;

                // Mouse movement events need to be sent all at once because they would otherwise be separated by a synchronization event¹,
                // which the OS handles differently from two unseparated mouse movement events.
                // For example,
                // a REL_X event², followed by a SYNCHRONIZATION event, followed by a REL_Y event³, followed by a SYNCHRONIZATION event,
                // will move the mouse cursor by a different amount than
                // a REL_X event followed by a REL_Y event followed by a SYNCHRONIZATION event.

                // ¹Because Xremap usually sends events one by one through evdev's "emit" function, which adds a synchronization event during each call.
                // ²Mouse movement along the X (horizontal) axis.
                // ³Mouse movement along the Y (vertical) axis.
            }

            Action::RawEvent { r#type, code, value } => self.send_raw_event(r#type, code, value)?,
            Action::Command(command) => match run(&command) {
                Ok(false) => {
                    // could not run command, proceed to spawn
                    self.process_spawner.spawn_detached(&command);
                }
                Ok(true) => {}
                Err(e) => {
                    debug!("{command:?} failed: {e:?}");
                }
            },
            Action::Delay(duration) => thread::sleep(duration),
        }
        Ok(())
    }

    fn on_key_event(&mut self, event: KeyEvent) -> std::io::Result<()> {
        // Throttle
        if let Some(throttle_emit) = &mut self.throttle_emit {
            throttle_emit.sleep_if_needed(Key(event.code()), event.value());
        }

        debug!("{}: {:?}", event.value(), Key::new(event.code()));
        self.output.emit_key(event.code(), event.value())
    }

    fn on_relative_event(&mut self, event: RelativeEvent) -> std::io::Result<()> {
        self.output.emit_relative(event.code, event.value)
    }

    fn send_mousemovement_event_batch(&mut self, eventbatch: Vec<RelativeEvent>) -> std::io::Result<()> {
        let events: Vec<(u16, i32)> = eventbatch.iter().map(|e| (e.code, e.value)).collect();
        self.output.emit_relative_batch(&events)
    }

    fn send_raw_event(&mut self, r#type: u16, code: u16, value: i32) -> std::io::Result<()> {
        // Throttle for key events
        if r#type == 1 {
            // EV_KEY = 1
            if let Some(throttle_emit) = &mut self.throttle_emit {
                throttle_emit.sleep_if_needed(Key(code), value);
            }
            debug!("{}: {:?}", value, Key::new(code));
        }
        self.output.emit_raw(r#type, code, value)
    }
}
