use std::io::{self, Write};
use std::panic;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use crossterm::cursor::Show;
use crossterm::event::{
    DisableBracketedPaste, DisableMouseCapture, EnableBracketedPaste, EnableMouseCapture,
    KeyCode as CrosstermKeyCode, KeyEvent, KeyModifiers as CrosstermKeyModifiers,
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::Terminal;
use scriptui_core::{KeyChord, KeyCode, KeyModifiers};

pub type CrosstermTerminal = Terminal<CrosstermBackend<io::Stdout>>;

#[derive(Debug, Default, Clone)]
struct SignalFlags {
    terminate: Arc<AtomicBool>,
    suspend: Arc<AtomicBool>,
}

impl SignalFlags {
    fn new() -> Self {
        Self::default()
    }

    fn should_terminate(&self) -> bool {
        self.terminate.load(Ordering::SeqCst)
    }

    fn take_suspend(&self) -> bool {
        self.suspend.swap(false, Ordering::SeqCst)
    }
}

#[cfg(unix)]
fn register_unix_signals(flags: &SignalFlags) -> io::Result<Vec<signal_hook::SigId>> {
    use signal_hook::consts::signal::{SIGHUP, SIGTERM, SIGTSTP};
    use signal_hook::flag;

    let mut ids = Vec::with_capacity(3);
    let registrations = [
        (SIGTERM, Arc::clone(&flags.terminate)),
        (SIGHUP, Arc::clone(&flags.terminate)),
        (SIGTSTP, Arc::clone(&flags.suspend)),
    ];

    for (sig, flag_arc) in registrations {
        match flag::register(sig, flag_arc) {
            Ok(id) => ids.push(id),
            Err(err) => {
                for registered in ids {
                    signal_hook::low_level::unregister(registered);
                }
                return Err(err);
            }
        }
    }

    Ok(ids)
}

#[cfg(unix)]
type RealSignalId = signal_hook::SigId;
#[cfg(not(unix))]
type RealSignalId = ();

trait TerminalLifecycleOps {
    type Terminal;
    type SignalId;

    fn install_panic_hook(&mut self);
    fn enable_raw_mode(&mut self) -> io::Result<()>;
    fn enter_screen_and_create_terminal(&mut self) -> io::Result<Self::Terminal>;
    fn register_signals(&mut self, flags: &SignalFlags) -> io::Result<Vec<Self::SignalId>>;
    fn unregister_signal(&mut self, id: Self::SignalId);
    fn restore_best_effort(&mut self);
    fn raise_suspend(&mut self) -> io::Result<()>;
    fn reenter_raw_and_screen(&mut self) -> io::Result<()>;
    fn clear_terminal(&mut self, terminal: &mut Self::Terminal) -> io::Result<()>;
}

struct RealTerminalOps;

impl TerminalLifecycleOps for RealTerminalOps {
    type Terminal = CrosstermTerminal;
    type SignalId = RealSignalId;

    fn install_panic_hook(&mut self) {
        let previous_hook = panic::take_hook();
        panic::set_hook(Box::new(move |panic_info| {
            restore_terminal_best_effort();
            previous_hook(panic_info);
        }));
    }

    fn enable_raw_mode(&mut self) -> io::Result<()> {
        enable_raw_mode()
    }

    fn enter_screen_and_create_terminal(&mut self) -> io::Result<Self::Terminal> {
        let mut stdout = io::stdout();
        execute!(
            stdout,
            EnterAlternateScreen,
            EnableMouseCapture,
            EnableBracketedPaste
        )?;
        let backend = CrosstermBackend::new(stdout);
        Terminal::new(backend)
    }

    fn register_signals(&mut self, flags: &SignalFlags) -> io::Result<Vec<Self::SignalId>> {
        #[cfg(unix)]
        {
            register_unix_signals(flags)
        }
        #[cfg(not(unix))]
        {
            let _ = flags;
            Ok(Vec::new())
        }
    }

    fn unregister_signal(&mut self, id: Self::SignalId) {
        #[cfg(unix)]
        signal_hook::low_level::unregister(id);
        #[cfg(not(unix))]
        let _ = id;
    }

    fn restore_best_effort(&mut self) {
        restore_terminal_best_effort();
    }

    fn raise_suspend(&mut self) -> io::Result<()> {
        #[cfg(unix)]
        {
            signal_hook::low_level::raise(signal_hook::consts::SIGSTOP)
        }
        #[cfg(not(unix))]
        {
            Ok(())
        }
    }

    fn reenter_raw_and_screen(&mut self) -> io::Result<()> {
        enable_raw_mode()?;
        execute!(
            io::stdout(),
            EnterAlternateScreen,
            EnableMouseCapture,
            EnableBracketedPaste
        )
    }

    fn clear_terminal(&mut self, terminal: &mut Self::Terminal) -> io::Result<()> {
        terminal.clear()
    }
}

fn handle_suspend_with_ops<O: TerminalLifecycleOps>(
    signals: &SignalFlags,
    ops: &mut O,
    terminal: &mut O::Terminal,
) -> io::Result<bool> {
    if !signals.take_suspend() {
        return Ok(false);
    }

    ops.restore_best_effort();
    ops.raise_suspend()?;
    if let Err(err) = ops.reenter_raw_and_screen() {
        ops.restore_best_effort();
        return Err(err);
    }
    ops.clear_terminal(terminal)?;
    Ok(true)
}

struct TerminalGuardInner<O: TerminalLifecycleOps> {
    terminal: O::Terminal,
    signals: SignalFlags,
    signal_ids: Vec<O::SignalId>,
    ops: O,
}

impl<O: TerminalLifecycleOps> TerminalGuardInner<O> {
    fn enter_with(mut ops: O) -> io::Result<Self> {
        ops.install_panic_hook();
        ops.enable_raw_mode()?;

        let terminal = match ops.enter_screen_and_create_terminal() {
            Ok(terminal) => terminal,
            Err(err) => {
                ops.restore_best_effort();
                return Err(err);
            }
        };

        let signals = SignalFlags::new();
        let signal_ids = match ops.register_signals(&signals) {
            Ok(ids) => ids,
            Err(err) => {
                ops.restore_best_effort();
                return Err(err);
            }
        };

        Ok(Self {
            terminal,
            signals,
            signal_ids,
            ops,
        })
    }

    fn terminal_mut(&mut self) -> &mut O::Terminal {
        &mut self.terminal
    }

    fn should_terminate(&self) -> bool {
        self.signals.should_terminate()
    }

    fn handle_suspend_if_requested(&mut self) -> io::Result<bool> {
        handle_suspend_with_ops(&self.signals, &mut self.ops, &mut self.terminal)
    }
}

impl<O: TerminalLifecycleOps> Drop for TerminalGuardInner<O> {
    fn drop(&mut self) {
        for id in self.signal_ids.drain(..) {
            self.ops.unregister_signal(id);
        }
        self.ops.restore_best_effort();
    }
}

pub struct TerminalGuard {
    inner: TerminalGuardInner<RealTerminalOps>,
}

impl TerminalGuard {
    pub fn enter() -> io::Result<Self> {
        Ok(Self {
            inner: TerminalGuardInner::enter_with(RealTerminalOps)?,
        })
    }

    pub fn terminal_mut(&mut self) -> &mut CrosstermTerminal {
        self.inner.terminal_mut()
    }

    pub fn should_terminate(&self) -> bool {
        self.inner.should_terminate()
    }

    pub fn handle_suspend_if_requested(&mut self) -> io::Result<bool> {
        self.inner.handle_suspend_if_requested()
    }

    pub(crate) fn split_for_event_loop(
        &mut self,
    ) -> (
        &mut CrosstermTerminal,
        impl Fn() -> bool,
        impl FnMut(&mut CrosstermTerminal) -> io::Result<bool> + '_,
    ) {
        let signals = self.inner.signals.clone();
        let terminate_signals = signals.clone();
        let ops = &mut self.inner.ops;
        let terminal = &mut self.inner.terminal;
        let should_terminate = move || terminate_signals.should_terminate();
        let handle_suspend =
            move |term: &mut CrosstermTerminal| handle_suspend_with_ops(&signals, ops, term);
        (terminal, should_terminate, handle_suspend)
    }
}

fn restore_terminal_best_effort() {
    let _ = disable_raw_mode();
    let _ = execute!(
        io::stdout(),
        LeaveAlternateScreen,
        DisableMouseCapture,
        DisableBracketedPaste,
        Show
    );
}

pub fn crossterm_key_to_chord(event: KeyEvent) -> Option<KeyChord> {
    if event.modifiers.intersects(
        CrosstermKeyModifiers::SUPER | CrosstermKeyModifiers::HYPER | CrosstermKeyModifiers::META,
    ) {
        return None;
    }

    let code = match event.code {
        CrosstermKeyCode::Char(c) => KeyCode::Char(c),
        CrosstermKeyCode::Enter => KeyCode::Enter,
        CrosstermKeyCode::Tab => KeyCode::Tab,
        CrosstermKeyCode::BackTab => KeyCode::BackTab,
        CrosstermKeyCode::Backspace => KeyCode::Backspace,
        CrosstermKeyCode::Delete => KeyCode::Delete,
        CrosstermKeyCode::Esc => KeyCode::Escape,
        CrosstermKeyCode::Left => KeyCode::Left,
        CrosstermKeyCode::Right => KeyCode::Right,
        CrosstermKeyCode::Up => KeyCode::Up,
        CrosstermKeyCode::Down => KeyCode::Down,
        CrosstermKeyCode::Home => KeyCode::Home,
        CrosstermKeyCode::End => KeyCode::End,
        CrosstermKeyCode::PageUp => KeyCode::PageUp,
        CrosstermKeyCode::PageDown => KeyCode::PageDown,
        CrosstermKeyCode::F(n) => KeyCode::F(n),
        _ => return None,
    };

    let modifiers = KeyModifiers {
        ctrl: event.modifiers.contains(CrosstermKeyModifiers::CONTROL),
        alt: event.modifiers.contains(CrosstermKeyModifiers::ALT),
        shift: event.modifiers.contains(CrosstermKeyModifiers::SHIFT),
    };

    Some(KeyChord::new(code, modifiers).normalized())
}

const BASE64_TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

fn encode_base64(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        match *chunk {
            [b0, b1, b2] => {
                out.push(BASE64_TABLE[(b0 >> 2) as usize] as char);
                out.push(BASE64_TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
                out.push(BASE64_TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
                out.push(BASE64_TABLE[(b2 & 0x3f) as usize] as char);
            }
            [b0, b1] => {
                out.push(BASE64_TABLE[(b0 >> 2) as usize] as char);
                out.push(BASE64_TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
                out.push(BASE64_TABLE[((b1 & 0x0f) << 2) as usize] as char);
                out.push('=');
            }
            [b0] => {
                out.push(BASE64_TABLE[(b0 >> 2) as usize] as char);
                out.push(BASE64_TABLE[((b0 & 0x03) << 4) as usize] as char);
                out.push('=');
                out.push('=');
            }
            _ => {}
        }
    }
    out
}

pub fn encode_osc52_clipboard(text: &str) -> String {
    let encoded = encode_base64(text.as_bytes());
    format!("\x1b]52;c;{encoded}\x07")
}

pub const MAX_OSC52_BYTES: usize = 74_994;

pub fn write_osc52_clipboard<W: Write>(writer: &mut W, text: &str) -> io::Result<()> {
    if text.len() > MAX_OSC52_BYTES {
        return Ok(());
    }
    let sequence = encode_osc52_clipboard(text);
    writer.write_all(sequence.as_bytes())?;
    writer.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crossterm_key_event_maps_to_normalized_key_chord() {
        let ctrl_s = KeyEvent::new(CrosstermKeyCode::Char('S'), CrosstermKeyModifiers::CONTROL);
        assert_eq!(
            crossterm_key_to_chord(ctrl_s),
            Some(KeyChord::new(KeyCode::Char('s'), KeyModifiers::CTRL))
        );

        let shift_f3 = KeyEvent::new(CrosstermKeyCode::F(3), CrosstermKeyModifiers::SHIFT);
        assert_eq!(
            crossterm_key_to_chord(shift_f3),
            Some(KeyChord::new(KeyCode::F(3), KeyModifiers::SHIFT))
        );

        let back_tab = KeyEvent::new(CrosstermKeyCode::BackTab, CrosstermKeyModifiers::NONE);
        assert_eq!(
            crossterm_key_to_chord(back_tab),
            Some(KeyChord::new(KeyCode::BackTab, KeyModifiers::NONE))
        );
    }

    #[test]
    fn osc52_clipboard_encodes_rfc4648_base64_sequence() {
        assert_eq!(encode_osc52_clipboard("hello"), "\x1b]52;c;aGVsbG8=\x07");
        assert_eq!(encode_osc52_clipboard("a"), "\x1b]52;c;YQ==\x07");

        let mut buffer = Vec::new();
        write_osc52_clipboard(&mut buffer, "hello").expect("write to Vec<u8> should succeed");
        assert_eq!(buffer, b"\x1b]52;c;aGVsbG8=\x07");
    }

    #[test]
    fn signal_flags_report_terminate_and_consume_suspend_once() {
        let flags = SignalFlags::new();
        assert!(!flags.should_terminate());
        assert!(!flags.take_suspend());

        flags.terminate.store(true, Ordering::SeqCst);
        assert!(flags.should_terminate());

        flags.suspend.store(true, Ordering::SeqCst);
        assert!(flags.take_suspend());
        assert!(!flags.take_suspend());
    }

    #[test]
    fn crossterm_key_to_chord_ignores_super_hyper_meta() {
        for modifier in [
            CrosstermKeyModifiers::SUPER,
            CrosstermKeyModifiers::HYPER,
            CrosstermKeyModifiers::META,
        ] {
            let char_ev = KeyEvent::new(CrosstermKeyCode::Char('s'), modifier);
            assert_eq!(crossterm_key_to_chord(char_ev), None);

            let left_ev = KeyEvent::new(CrosstermKeyCode::Left, modifier);
            assert_eq!(crossterm_key_to_chord(left_ev), None);
        }
    }

    #[test]
    fn write_osc52_clipboard_skips_oversized_payload() {
        let oversized = "a".repeat(MAX_OSC52_BYTES + 1);
        let mut buffer = Vec::new();
        write_osc52_clipboard(&mut buffer, &oversized)
            .expect("oversized OSC 52 write should return Ok(())");
        assert!(buffer.is_empty());

        write_osc52_clipboard(&mut buffer, "hello").expect("normal OSC 52 write should succeed");
        assert_eq!(buffer, b"\x1b]52;c;aGVsbG8=\x07");
    }

    #[derive(Default)]
    struct MockOpsState {
        events: Vec<String>,
        fail_screen_setup: bool,
        fail_register_signals: bool,
        fail_reenter: bool,
    }

    struct MockTerminalOps {
        state: std::rc::Rc<std::cell::RefCell<MockOpsState>>,
    }

    impl TerminalLifecycleOps for MockTerminalOps {
        type Terminal = ();
        type SignalId = u32;

        fn install_panic_hook(&mut self) {
            self.state
                .borrow_mut()
                .events
                .push("install_panic_hook".to_string());
        }

        fn enable_raw_mode(&mut self) -> io::Result<()> {
            self.state
                .borrow_mut()
                .events
                .push("enable_raw_mode".to_string());
            Ok(())
        }

        fn enter_screen_and_create_terminal(&mut self) -> io::Result<Self::Terminal> {
            let mut state = self.state.borrow_mut();
            state.events.push("enter_screen".to_string());
            if state.fail_screen_setup {
                return Err(io::Error::other("screen setup failed"));
            }
            Ok(())
        }

        fn register_signals(&mut self, _flags: &SignalFlags) -> io::Result<Vec<Self::SignalId>> {
            let mut state = self.state.borrow_mut();
            state.events.push("register_signals".to_string());
            if state.fail_register_signals {
                return Err(io::Error::other("signal registration failed"));
            }
            Ok(vec![1, 2, 3])
        }

        fn unregister_signal(&mut self, id: Self::SignalId) {
            self.state
                .borrow_mut()
                .events
                .push(format!("unregister_signal:{id}"));
        }

        fn restore_best_effort(&mut self) {
            self.state.borrow_mut().events.push("restore".to_string());
        }

        fn raise_suspend(&mut self) -> io::Result<()> {
            self.state
                .borrow_mut()
                .events
                .push("raise_suspend".to_string());
            Ok(())
        }

        fn reenter_raw_and_screen(&mut self) -> io::Result<()> {
            let mut state = self.state.borrow_mut();
            state.events.push("reenter".to_string());
            if state.fail_reenter {
                return Err(io::Error::other("reenter failed"));
            }
            Ok(())
        }

        fn clear_terminal(&mut self, _terminal: &mut Self::Terminal) -> io::Result<()> {
            self.state.borrow_mut().events.push("clear".to_string());
            Ok(())
        }
    }

    #[test]
    fn terminal_guard_lifecycle_handles_enter_rollback_suspend_and_drop() {
        use std::cell::RefCell;
        use std::rc::Rc;

        // (a1) Enter failure during screen setup invokes restore and returns Err without registering signals.
        let screen_fail_state = Rc::new(RefCell::new(MockOpsState {
            fail_screen_setup: true,
            ..Default::default()
        }));
        let screen_err = TerminalGuardInner::enter_with(MockTerminalOps {
            state: Rc::clone(&screen_fail_state),
        })
        .err()
        .expect("screen setup failure should return Err");
        assert_eq!(screen_err.to_string(), "screen setup failed");
        assert_eq!(
            screen_fail_state.borrow().events,
            vec![
                "install_panic_hook",
                "enable_raw_mode",
                "enter_screen",
                "restore"
            ]
        );

        // (a2) Enter failure during signal registration invokes restore and returns Err without leaking signals.
        let sig_fail_state = Rc::new(RefCell::new(MockOpsState {
            fail_register_signals: true,
            ..Default::default()
        }));
        let sig_err = TerminalGuardInner::enter_with(MockTerminalOps {
            state: Rc::clone(&sig_fail_state),
        })
        .err()
        .expect("signal registration failure should return Err");
        assert_eq!(sig_err.to_string(), "signal registration failed");
        assert_eq!(
            sig_fail_state.borrow().events,
            vec![
                "install_panic_hook",
                "enable_raw_mode",
                "enter_screen",
                "register_signals",
                "restore",
            ]
        );

        // (b) Successful enter, suspend/resume, re-enter rollback, and (c) drop cleanup.
        let state = Rc::new(RefCell::new(MockOpsState::default()));
        let mut guard = TerminalGuardInner::enter_with(MockTerminalOps {
            state: Rc::clone(&state),
        })
        .expect("enter_with should succeed");
        assert_eq!(
            state.borrow().events,
            vec![
                "install_panic_hook",
                "enable_raw_mode",
                "enter_screen",
                "register_signals",
            ]
        );
        state.borrow_mut().events.clear();

        // Suspend flag unset -> Ok(false) with no lifecycle ops invoked.
        assert!(!guard
            .handle_suspend_if_requested()
            .expect("unset suspend should return Ok(false)"));
        assert!(state.borrow().events.is_empty());

        // Suspend flag set -> restore, raise_suspend, reenter, clear -> Ok(true), flag cleared.
        guard.signals.suspend.store(true, Ordering::SeqCst);
        assert!(guard
            .handle_suspend_if_requested()
            .expect("set suspend should return Ok(true)"));
        assert_eq!(
            state.borrow().events,
            vec!["restore", "raise_suspend", "reenter", "clear"]
        );
        state.borrow_mut().events.clear();
        assert!(!guard
            .handle_suspend_if_requested()
            .expect("cleared suspend should return Ok(false)"));
        assert!(state.borrow().events.is_empty());

        // Re-enter failure during suspend -> rollback restore and Err.
        state.borrow_mut().fail_reenter = true;
        guard.signals.suspend.store(true, Ordering::SeqCst);
        let reenter_err = guard
            .handle_suspend_if_requested()
            .expect_err("reenter failure should return Err");
        assert_eq!(reenter_err.to_string(), "reenter failed");
        assert_eq!(
            state.borrow().events,
            vec!["restore", "raise_suspend", "reenter", "restore"]
        );
        state.borrow_mut().events.clear();

        // Terminate flag check.
        assert!(!guard.should_terminate());
        guard.signals.terminate.store(true, Ordering::SeqCst);
        assert!(guard.should_terminate());

        // (c) Dropping guard unregisters all registered signal IDs and restores terminal.
        drop(guard);
        assert_eq!(
            state.borrow().events,
            vec![
                "unregister_signal:1",
                "unregister_signal:2",
                "unregister_signal:3",
                "restore",
            ]
        );
    }
}
