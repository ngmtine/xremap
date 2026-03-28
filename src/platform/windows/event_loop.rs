use crate::action::Action;
use crate::action_dispatcher::ActionDispatcher;
use crate::client::build_client;
use crate::config::Config;
use crate::event::{Event, KeyEvent, KeyValue};
use crate::event_handler::EventHandler;
use crate::input_device_info::InputDeviceInfo;
use crate::platform::windows::input::{KeyboardHookEvent, KeyboardHookInput};
use crate::platform::windows::output::SendInputSink;
use crate::platform::windows::process::WindowsProcessSpawner;
use crate::platform::windows::timer::WindowsTimer;
use crate::throttle_emit::ThrottleEmit;
use log::error;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;
use windows::Win32::Foundation::{BOOL, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Console::{SetConsoleCtrlHandler, CTRL_C_EVENT, CTRL_CLOSE_EVENT};
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, KillTimer, PostQuitMessage, SetTimer,
    SetWindowsHookExW, TranslateMessage, UnhookWindowsHookEx, KBDLLHOOKSTRUCT, MSG,
    WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP, WM_SYSKEYDOWN, WM_SYSKEYUP, WM_TIMER,
};

// Thread-local state for the hook callback (Windows hooks use a global callback)
thread_local! {
    static HOOK_STATE: RefCell<Option<HookState>> = RefCell::new(None);
}

struct HookState {
    input: KeyboardHookInput,
    handler: EventHandler,
    dispatcher: ActionDispatcher,
    config: Config,
    device_info: Rc<InputDeviceInfo>,
    override_timer: Arc<WindowsTimer>,
}

/// Extra info value set by SendInput to identify our injected events.
pub(crate) const XREMAP_INJECTED: usize = 0x5852454D; // "XREM" in hex

/// WM_TIMER ID for the override timeout polling timer.
const TIMER_ID_OVERRIDE: usize = 1;
/// Polling interval in milliseconds for the override timer.
const TIMER_POLL_MS: u32 = 1;

/// Install the keyboard hook and run the message loop.
/// This function blocks until the message loop exits.
pub fn run_windows_event_loop(
    config: Config,
    no_window_logging: bool,
    keypress_delay: Duration,
    throttle_ms: u64,
) -> anyhow::Result<()> {
    let timer = Arc::new(WindowsTimer::new()?);
    let client = build_client(!no_window_logging);

    let handler = EventHandler::new(
        Box::new(timer.clone()),
        &config.default_mode,
        keypress_delay,
        client,
    );

    let throttle_emit = if throttle_ms == 0 {
        None
    } else {
        Some(ThrottleEmit::new(Duration::from_millis(throttle_ms)))
    };

    let dispatcher = ActionDispatcher::new(
        Box::new(SendInputSink::new()),
        Box::new(WindowsProcessSpawner::new()),
        throttle_emit,
    );

    let device_info = Rc::new(InputDeviceInfo {
        name: "Windows Keyboard Hook".to_string(),
        path: PathBuf::from("windows://keyboard"),
        product: 0,
        vendor: 0,
    });

    // Set up thread-local hook state
    HOOK_STATE.with(|state| {
        *state.borrow_mut() = Some(HookState {
            input: KeyboardHookInput::new(),
            handler,
            dispatcher,
            config,
            device_info,
            override_timer: timer,
        });
    });

    // Install Ctrl+C handler for graceful shutdown
    unsafe {
        let _ = SetConsoleCtrlHandler(Some(console_ctrl_handler), true);
    }

    // Install the low-level keyboard hook
    let hook = unsafe {
        SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_hook_proc), None, 0)?
    };

    // Install a WM_TIMER for polling override timeout (1ms resolution)
    unsafe {
        SetTimer(None, TIMER_ID_OVERRIDE, TIMER_POLL_MS, None);
    }

    println!("xremap: Windows keyboard hook installed. Press Ctrl+C to exit.");

    // Message loop - required for the hook to receive callbacks
    let result = run_message_loop();

    // Cleanup
    unsafe {
        KillTimer(None, TIMER_ID_OVERRIDE);
        let _ = UnhookWindowsHookEx(hook);
    }

    HOOK_STATE.with(|state| {
        *state.borrow_mut() = None;
    });

    result
}

fn run_message_loop() -> anyhow::Result<()> {
    let mut msg = MSG::default();
    loop {
        let ret = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if ret.0 == 0 || ret.0 == -1 {
            break;
        }

        // Handle timer tick for override timeout
        if msg.message == WM_TIMER && msg.wParam.0 == TIMER_ID_OVERRIDE {
            HOOK_STATE.with(|state| {
                if let Ok(mut guard) = state.try_borrow_mut() {
                    if let Some(hook_state) = guard.as_mut() {
                        if hook_state.override_timer.check_expired() {
                            process_timeout_event(hook_state);
                        }
                    }
                }
            });
            continue;
        }

        unsafe {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}

/// Process an override timeout event.
fn process_timeout_event(state: &mut HookState) {
    let events = vec![Event::OverrideTimeout];
    match state.handler.on_events(&events, &state.config) {
        Ok(actions) => {
            for action in actions {
                if let Err(e) = state.dispatcher.on_action(action, |_cmd| Ok(false)) {
                    error!("Error dispatching timeout action: {e:?}");
                }
            }
        }
        Err(e) => {
            error!("Error processing timeout: {e:?}");
        }
    }
}

/// The low-level keyboard hook callback.
unsafe extern "system" fn keyboard_hook_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let kb_struct = &*(lparam.0 as *const KBDLLHOOKSTRUCT);

    // Skip events injected by us (identified by dwExtraInfo)
    if kb_struct.dwExtraInfo == XREMAP_INJECTED {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let msg = wparam.0 as u32;
    if msg != WM_KEYDOWN && msg != WM_KEYUP && msg != WM_SYSKEYDOWN && msg != WM_SYSKEYUP {
        return CallNextHookEx(None, code, wparam, lparam);
    }

    let mut should_suppress = false;

    HOOK_STATE.with(|state| {
        if let Ok(mut guard) = state.try_borrow_mut() {
            if let Some(hook_state) = guard.as_mut() {
                if let Some(hook_event) = hook_state.input.translate_hook_event(
                    kb_struct.vkCode as u16,
                    kb_struct.scanCode as u16,
                    kb_struct.flags.0,
                ) {
                    should_suppress = process_key_event(hook_state, &hook_event);
                }
            }
        }
        // If borrow fails (re-entrant call), pass through
    });

    if should_suppress {
        LRESULT(1)
    } else {
        CallNextHookEx(None, code, wparam, lparam)
    }
}

/// Process a translated key event through EventHandler and ActionDispatcher.
/// Returns true if the original event should be suppressed.
fn process_key_event(state: &mut HookState, hook_event: &KeyboardHookEvent) -> bool {
    let key_value = match hook_event.value {
        0 => KeyValue::Release,
        1 => KeyValue::Press,
        2 => KeyValue::Repeat,
        _ => return false,
    };

    let key = crate::key::Key::new(hook_event.code);
    let event = Event::KeyEvent(state.device_info.clone(), KeyEvent::new(key, key_value));

    match state.handler.on_events(&vec![event], &state.config) {
        Ok(actions) => {
            if actions.is_empty() {
                return false;
            }

            // Check if the output is identical to the input (passthrough).
            // If so, don't suppress — let the original event through.
            let is_passthrough = actions.len() == 1
                && matches!(&actions[0], Action::KeyEvent(ke)
                    if ke.code() == hook_event.code && ke.value() == hook_event.value);

            if is_passthrough {
                return false;
            }

            // Dispatch remapped actions
            for action in actions {
                if let Err(e) = state.dispatcher.on_action(action, |_cmd| Ok(false)) {
                    error!("Error dispatching action: {e:?}");
                }
            }

            true
        }
        Err(e) => {
            error!("Error processing event: {e:?}");
            false
        }
    }
}

/// Console control handler for graceful shutdown on Ctrl+C.
unsafe extern "system" fn console_ctrl_handler(ctrl_type: u32) -> BOOL {
    if ctrl_type == CTRL_C_EVENT || ctrl_type == CTRL_CLOSE_EVENT {
        PostQuitMessage(0);
        BOOL(1) // Handled
    } else {
        BOOL(0)
    }
}
