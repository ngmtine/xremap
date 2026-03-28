use std::time::Duration;

use crate::event::{KeyEvent, RelativeEvent};

// Input to ActionDispatcher. This should only contain things that are easily testable.
#[derive(Debug)]
pub enum Action {
    // InputEvent (EventType::KEY) sent to output device
    KeyEvent(KeyEvent),
    // InputEvent (EventType::RELATIVE, NOT mouse movement events) sent to output device
    RelativeEvent(RelativeEvent),
    // InputEvent (EventType::RELATIVE, ONLY mouse movement events) a collection of mouse movement sent to output device
    MouseMovementEventCollection(Vec<RelativeEvent>),
    // Raw event of any event types, represented as (type, code, value).
    // It's discouraged to use this for testing because it's not pattern-matching friendly.
    RawEvent { r#type: u16, code: u16, value: i32 },
    // Run a command
    Command(Vec<String>),
    // keypress_delay_ms
    Delay(Duration),
}
