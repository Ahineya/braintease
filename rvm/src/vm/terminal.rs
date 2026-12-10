use super::state::KeyboardState;
use super::VM;
use crate::constants::*;
use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers, MouseButton, MouseEventKind},
    style::ResetColor,
    terminal::{self, ClearType},
    ExecutableCommand,
};
use std::io::{self, IsTerminal, Write};
use std::time::Duration;

impl VM {
    /// Clear keyboard state flags
    pub(super) fn clear_keyboard_state(&mut self) {
        self.keyboard_state = KeyboardState::default();
    }

    /// Poll independently of guest MMIO reads, so a busy or broken guest cannot
    /// swallow the host stop key while raw mode disables host signals.
    pub fn poll_host_terminal(&mut self) -> bool {
        if self.host_input_enabled && !self.debug_mode && !self.verbose {
            // A guest may switch off its display before entering a loop. Keep
            // the physical panel keys available in the launching terminal.
            if self.panel.is_some() && !self.terminal_raw_mode && !self.tty_input_enabled {
                self.enable_tty_input();
            }
            if self.tty_input_enabled || self.terminal_raw_mode {
                self.poll_terminal_event();
            }
        }
        self.terminal_quit_requested
    }

    fn poll_terminal_event(&mut self) {
        if event::poll(Duration::ZERO).unwrap_or(false) {
            if let Ok(event) = event::read() {
                self.accept_terminal_event(event);
            }
        }
    }

    fn accept_terminal_event(&mut self, event: Event) {
        match event {
            Event::Key(key) => self.accept_terminal_key(key),
            // The host event reader consumes mouse escape packets, just as it
            // consumes arrow keys. Re-encode them for guest curses/mux input.
            Event::Mouse(mouse) if self.display_mode != DISP_TEXT40 => {
                let button = |b| match b { MouseButton::Left => 0, MouseButton::Middle => 1, MouseButton::Right => 2 };
                let (mut code, released) = match mouse.kind {
                    MouseEventKind::Down(b) => (button(b), false),
                    MouseEventKind::Up(b) => (button(b), true),
                    MouseEventKind::Drag(b) => (32 | button(b), false),
                    MouseEventKind::Moved => (35, false),
                    MouseEventKind::ScrollUp => (64, false),
                    MouseEventKind::ScrollDown => (65, false),
                    MouseEventKind::ScrollLeft => (66, false),
                    MouseEventKind::ScrollRight => (67, false),
                };
                if code & 32 != 0 && self.input_buffer.len() > 65536 - 128 { return; }
                if mouse.modifiers.contains(KeyModifiers::SHIFT) { code |= 4; }
                if mouse.modifiers.contains(KeyModifiers::ALT) { code |= 8; }
                if mouse.modifiers.contains(KeyModifiers::CONTROL) { code |= 16; }
                self.input_buffer.extend(format!("\x1b[<{code};{};{}{}", u32::from(mouse.column)+1,
                    u32::from(mouse.row)+1, if released { 'm' } else { 'M' }).bytes());
            }
            // Crossterm consumes the host's paste delimiters. Restore them for
            // the guest terminal application, retaining text and controls as
            // a single ordered backlog rather than synthesizing key events.
            Event::Paste(text) if self.display_mode != DISP_TEXT40 => {
                self.input_buffer.extend(b"\x1b[200~");
                self.input_buffer.extend(text.as_bytes());
                self.input_buffer.extend(b"\x1b[201~");
            }
            Event::Paste(text) if self.tty_input_enabled => {
                self.input_buffer.extend(text.as_bytes());
            }
            _ => {}
        }
    }

    fn accept_terminal_key(&mut self, key: KeyEvent) {
        if key.kind == KeyEventKind::Release {
            return;
        }
        if self.panel.is_some() {
            // Traditional terminals encode Ctrl+] as 0x1d. Crossterm 0.27
            // reports that as Ctrl+5; enhanced key events retain the bracket.
            if key.code == KeyCode::F(5) || (key.modifiers.contains(KeyModifiers::CONTROL)
                && matches!(key.code, KeyCode::Char(']' | '5'))) {
                self.request_panel_stop();
                return;
            }
            if key.code == KeyCode::F(6) {
                self.request_panel_reset();
                return;
            }
            if let (KeyCode::F(number @ 8..=11), Some(deck)) = (key.code, &self.devices.cassette) {
                if key.kind == KeyEventKind::Press {
                    let action = ["rewind", "play", "stop", "record"][usize::from(number - 8)];
                    let control = crate::cassette::Control { op: action.into(), path: None, read_only: false };
                    if let Err(error) = deck.lock().unwrap().control(control) {
                        eprint!("\r\nCassette: {error}\r\n");
                    }
                }
                return;
            }
        }
        if key.modifiers.contains(KeyModifiers::CONTROL)
            && ((matches!(key.code, KeyCode::Char('c' | 'C'))
                && (!self.guest_ctrl_c || self.display_mode == DISP_TEXT40))
                || (self.guest_ctrl_c && key.code == KeyCode::Char(']')))
        {
            self.terminal_quit_requested = true;
            return;
        }
        if self.display_mode == DISP_TEXT40 {
            self.keyboard_state = KeyboardState::default();
            match key.code {
                KeyCode::Up => self.keyboard_state.up = true,
                KeyCode::Down => self.keyboard_state.down = true,
                KeyCode::Left => self.keyboard_state.left = true,
                KeyCode::Right => self.keyboard_state.right = true,
                KeyCode::Char('z' | 'Z') => self.keyboard_state.z = true,
                KeyCode::Char('x' | 'X') => self.keyboard_state.x = true,
                _ => {}
            }
            // Games poll the legacy key flags. A text application opts into
            // character input by reading TTY_IN_STATUS or TTY_IN_POP.
            if !self.tty_input_enabled || !matches!(key.code, KeyCode::Char(_)
                | KeyCode::Enter | KeyCode::Backspace | KeyCode::Tab | KeyCode::Esc)
            {
                return;
            }
        }
        // Crossterm also represents a quickly typed Esc followed by a
        // character as Alt+character. Preserve that escape for terminal
        // applications which use Esc to leave an input mode.
        if key.modifiers.contains(KeyModifiers::ALT)
            && matches!(key.code, KeyCode::Char(_) | KeyCode::Enter
                | KeyCode::Backspace | KeyCode::Tab | KeyCode::Esc)
        {
            self.input_buffer.push_back(27);
        }
        match key.code {
            KeyCode::Char(c) if key.modifiers.contains(KeyModifiers::CONTROL) && c.is_ascii() => {
                // Crossterm reports e.g. LF as Ctrl-J and EOF as Ctrl-D.
                // Preserve their control codes for guest terminal drivers.
                let byte = if c == '?' { 127 } else { c.to_ascii_uppercase() as u8 & 31 };
                self.input_buffer.push_back(byte);
            }
            KeyCode::Char(c) => {
                let mut octets = [0u8; 4];
                self.input_buffer.extend(c.encode_utf8(&mut octets).as_bytes());
            }
            KeyCode::Enter => self.input_buffer.push_back(b'\n'),
            KeyCode::Backspace => self.input_buffer.push_back(8),
            KeyCode::Tab => self.input_buffer.push_back(b'\t'),
            KeyCode::Up => self.input_buffer.extend(b"\x1b[A"),
            KeyCode::Down => self.input_buffer.extend(b"\x1b[B"),
            KeyCode::Right => self.input_buffer.extend(b"\x1b[C"),
            KeyCode::Left => self.input_buffer.extend(b"\x1b[D"),
            KeyCode::Home => self.input_buffer.extend(b"\x1b[H"),
            KeyCode::End => self.input_buffer.extend(b"\x1b[F"),
            KeyCode::Delete => self.input_buffer.extend(b"\x1b[3~"),
            KeyCode::Insert => self.input_buffer.extend(b"\x1b[2~"),
            KeyCode::PageUp => self.input_buffer.extend(b"\x1b[5~"),
            KeyCode::PageDown => self.input_buffer.extend(b"\x1b[6~"),
            KeyCode::BackTab => self.input_buffer.extend(b"\x1b[Z"),
            KeyCode::F(number @ 1..=12) => {
                let sequences: [&[u8]; 12] = [
                    b"\x1bOP", b"\x1bOQ", b"\x1bOR", b"\x1bOS",
                    b"\x1b[15~", b"\x1b[17~", b"\x1b[18~", b"\x1b[19~",
                    b"\x1b[20~", b"\x1b[21~", b"\x1b[23~", b"\x1b[24~",
                ];
                self.input_buffer.extend(sequences[usize::from(number - 1)]);
            }
            KeyCode::Esc => self.input_buffer.push_back(27),
            _ => {}
        }
    }

    pub(super) fn poll_keyboard(&mut self) {
        if self.display_mode == DISP_TEXT40 && self.terminal_raw_mode {
            self.poll_terminal_event();
        }
    }

    /// Enable TTY input mode (enable raw terminal mode for input capture)
    pub(super) fn enable_tty_input(&mut self) {
        if !self.tty_input_enabled {
            // Only enable raw mode if stdin is actually a terminal (not piped)
            if io::stdin().is_terminal() {
                let _ = terminal::enable_raw_mode();
                self.tty_input_enabled = true;
            }
        }
    }

    /// Disable TTY input mode
    pub(super) fn disable_tty_input(&mut self) {
        if self.tty_input_enabled {
            let _ = io::stderr().execute(event::DisableMouseCapture);
            let _ = terminal::disable_raw_mode();
            self.tty_input_enabled = false;
        }
    }

    /// Piped input is supplied through --input; live terminal events also
    /// service Ctrl-C through the same path as the runner's host polling.
    pub(super) fn poll_stdin(&mut self) {
        if self.tty_input_enabled {
            self.poll_terminal_event();
        }
    }

    /// Enter TTY mode (for simple stdin/stdout with raw input)
    pub(super) fn enter_tty_mode(&mut self) {
        // Only enter raw mode if not in verbose/debug mode
        if self.verbose || self.debug_mode || !self.host_input_enabled {
            return; // Keep normal mode for debugging
        }

        // Enable raw mode to capture input immediately
        let _ = terminal::enable_raw_mode();
        self.terminal_raw_mode = true;
    }

    /// Exit TTY mode
    pub(super) fn exit_tty_mode(&mut self) {
        if !self.terminal_raw_mode {
            return;
        }

        // Restore terminal
        let _ = io::stderr().execute(event::DisableMouseCapture);
        let _ = terminal::disable_raw_mode();
        self.terminal_raw_mode = false;
        // A graphics guest can immediately request TTY input again. Its
        // first status read must re-enable raw mode on the host terminal.
        self.tty_input_enabled = false;
    }

    /// Enter TEXT40 terminal mode
    pub(super) fn enter_text40_mode(&mut self) {
        // Only enter raw mode if not in verbose/debug mode
        if self.verbose || self.debug_mode || !self.host_input_enabled {
            return; // Keep normal mode for debugging
        }

        // Save current screen and enter alternate screen
        let _ = io::stderr().execute(terminal::EnterAlternateScreen);
        let _ = io::stderr().execute(cursor::Hide);
        let _ = terminal::enable_raw_mode();

        self.terminal_raw_mode = true;
        self.terminal_saved_screen = true;

        // A new screen starts with game-key polling. Its first TTY input
        // register read opts into text, independently of the previous mode.
        self.tty_input_enabled = false;
        self.clear_keyboard_state();

        // Clear the screen
        let _ = io::stderr().execute(terminal::Clear(ClearType::All));
        let _ = io::stderr().execute(cursor::MoveTo(0, 0));
        let _ = io::stderr().flush();
    }

    /// Keep a halted standalone program's last text page in its live terminal.
    pub fn wait_for_text40_key(&self) -> io::Result<()> {
        use std::io::IsTerminal;
        if self.display_mode == DISP_TEXT40 && self.terminal_raw_mode && io::stdin().is_terminal() {
            loop {
                if let Event::Key(key) = event::read()? {
                    if key.kind == KeyEventKind::Press {
                        break;
                    }
                }
            }
        }
        Ok(())
    }

    /// Exit TEXT40 terminal mode
    pub(super) fn exit_text40_mode(&mut self) {
        if !self.terminal_raw_mode {
            return;
        }

        // Restore terminal
        let _ = terminal::disable_raw_mode();
        let _ = io::stderr().execute(cursor::Show);
        let _ = io::stderr().execute(terminal::LeaveAlternateScreen);
        let _ = io::stderr().flush();

        self.terminal_raw_mode = false;
        self.tty_input_enabled = false;
        self.terminal_saved_screen = false;
    }
}

/// Install a panic hook to ensure terminal cleanup
pub fn install_terminal_cleanup_hook() {
    use std::panic;

    let original_hook = panic::take_hook();
    panic::set_hook(Box::new(move |panic_info| {
        // Try to restore terminal before panicking
        let _ = io::stderr().execute(event::DisableMouseCapture);
        let _ = terminal::disable_raw_mode();
        let _ = io::stderr().execute(cursor::Show);
        let _ = io::stderr().execute(terminal::LeaveAlternateScreen);
        let _ = io::stderr().execute(ResetColor);

        // Call the original panic hook
        original_hook(panic_info);
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn switching_to_graphics_releases_the_tty_input_flag() {
        for mode in [DISP_TTY, DISP_TEXT40] {
            let mut vm = VM::with_memory_size(64, 4096);
            vm.display_mode = mode;
            vm.terminal_raw_mode = true;
            vm.tty_input_enabled = true;
            vm.input_buffer.push_back(b'q');
            vm.handle_display_mode_change(DISP_RGB565_EXT).unwrap();
            assert!(!vm.terminal_raw_mode);
            assert!(!vm.tty_input_enabled);
            assert_eq!(vm.input_buffer.pop_front(), Some(b'q'));
        }
    }

    #[test]
    fn terminal_mouse_packets_survive_host_event_decoding() {
        use crossterm::event::MouseEvent;
        let mut vm = VM::with_memory_size(64,4096);vm.display_mode=DISP_TTY;
        for kind in [MouseEventKind::Down(MouseButton::Left),MouseEventKind::Drag(MouseButton::Left),
            MouseEventKind::Up(MouseButton::Left),MouseEventKind::ScrollUp] {
            vm.accept_terminal_event(Event::Mouse(MouseEvent {kind,column:4,row:2,modifiers:KeyModifiers::CONTROL}));
        }
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(),b"\x1b[<16;5;3M\x1b[<48;5;3M\x1b[<16;5;3m\x1b[<80;5;3M");
        vm.input_buffer.clear();vm.display_mode=DISP_TEXT40;
        vm.accept_terminal_event(Event::Mouse(MouseEvent {kind:MouseEventKind::Moved,column:0,row:0,modifiers:KeyModifiers::NONE}));
        assert!(vm.input_buffer.is_empty());
    }

    #[test]
    fn clipboard_paste_preserves_boundaries_unicode_and_literal_controls() {
        let mut vm = VM::with_memory_size(64, 4096);
        vm.display_mode = DISP_TTY;
        vm.input_buffer.push_back(b'x');
        let text = "Українська e\u{301} 中 👩‍💻\r\n\x03\x1d\x1b:q!";
        vm.accept_terminal_event(Event::Paste(text.to_string()));
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(),
                   format!("x\x1b[200~{text}\x1b[201~").into_bytes());
        assert!(!vm.terminal_quit_requested);
        vm.input_buffer.clear();
        vm.display_mode = DISP_TEXT40;
        vm.accept_terminal_event(Event::Paste(text.to_string()));
        assert!(vm.input_buffer.is_empty());
    }

    #[test]
    fn control_c_stops_the_host_without_becoming_guest_input() {
        let mut vm = VM::with_memory_size(64, 4096);
        vm.host_input_enabled = false;
        for mode in [DISP_TTY, DISP_TEXT40] {
            vm.display_mode = mode;
            vm.terminal_quit_requested = false;
            vm.accept_terminal_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
            assert!(vm.poll_host_terminal());
            assert!(vm.input_buffer.is_empty());
        }
        vm.reset();
        assert!(!vm.poll_host_terminal());
    }

    #[test]
    fn ordinary_terminal_input_and_text40_keys_still_reach_the_guest() {
        let mut vm = VM::with_memory_size(64, 4096);
        vm.accept_terminal_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::NONE));
        vm.accept_terminal_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE));
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(), b"c\n");
        vm.display_mode = DISP_TEXT40;
        vm.accept_terminal_key(KeyEvent::new(KeyCode::Up, KeyModifiers::NONE));
        assert!(vm.keyboard_state.up);
        assert!(!vm.terminal_quit_requested);
    }

    #[test]
    fn text40_character_input_coexists_with_polled_game_keys() {
        let mut vm = VM::with_memory_size(64, 4096);
        vm.display_mode = DISP_TEXT40;
        let key = |code| KeyEvent::new(code, KeyModifiers::NONE);
        vm.accept_terminal_key(key(KeyCode::Char('x')));
        assert!(vm.keyboard_state.x && vm.input_buffer.is_empty());
        vm.tty_input_enabled = true;
        vm.accept_terminal_key(key(KeyCode::Up));
        assert!(vm.keyboard_state.up && vm.input_buffer.is_empty());
        vm.accept_terminal_key(key(KeyCode::Char('Z')));
        assert!(vm.keyboard_state.z);
        vm.accept_terminal_key(key(KeyCode::Backspace));
        vm.accept_terminal_event(Event::Paste("go".into()));
        vm.accept_terminal_key(key(KeyCode::Enter));
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(), b"Z\x08go\n");
    }

    #[test]
    fn tty_control_keys_keep_their_ascii_codes() {
        let mut vm = VM::with_memory_size(64, 4096);
        for c in ['j', 'd', 'u', '?'] {
            vm.accept_terminal_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL));
        }
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(), [10, 4, 21, 127]);
        assert!(!vm.terminal_quit_requested);
    }

    #[test]
    fn tty_unicode_input_preserves_utf8_password_octets() {
        let mut vm = VM::with_memory_size(64, 4096);
        for c in ['a', 'ï', '🙂'] {
            vm.accept_terminal_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::NONE));
        }
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(), "aï🙂".as_bytes());
    }

    #[test]
    fn guest_interrupt_does_not_stop_the_vm_and_has_a_separate_host_escape() {
        let mut vm = VM::with_memory_size(64, 4096);
        vm.host_input_enabled = false;
        vm.guest_ctrl_c = true;
        vm.display_mode = DISP_TTY;
        vm.accept_terminal_key(KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL));
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(), [3]);
        assert!(!vm.poll_host_terminal());
        vm.accept_terminal_key(KeyEvent::new(KeyCode::Char(']'), KeyModifiers::CONTROL));
        assert!(vm.poll_host_terminal());
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(), [3]);
    }

    #[test]
    fn tty_navigation_keys_use_ansi_sequences() {
        let mut vm = VM::with_memory_size(64, 4096);
        for key in [KeyCode::Tab, KeyCode::Up, KeyCode::Down, KeyCode::Right,
                    KeyCode::Left, KeyCode::Home, KeyCode::End, KeyCode::Delete] {
            vm.accept_terminal_key(KeyEvent::new(key, KeyModifiers::NONE));
        }
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(),
                   b"\t\x1b[A\x1b[B\x1b[C\x1b[D\x1b[H\x1b[F\x1b[3~");
    }

    #[test]
    fn tty_function_and_paging_keys_reach_guest_applications() {
        let mut vm = VM::with_memory_size(64, 4096);
        for number in 1..=12 {
            vm.accept_terminal_key(KeyEvent::new(KeyCode::F(number), KeyModifiers::NONE));
        }
        for key in [KeyCode::PageUp, KeyCode::PageDown, KeyCode::Insert, KeyCode::BackTab] {
            vm.accept_terminal_key(KeyEvent::new(key, KeyModifiers::NONE));
        }
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(),
            b"\x1bOP\x1bOQ\x1bOR\x1bOS\x1b[15~\x1b[17~\x1b[18~\x1b[19~\x1b[20~\x1b[21~\x1b[23~\x1b[24~\x1b[5~\x1b[6~\x1b[2~\x1b[Z");
        assert!(!vm.terminal_quit_requested);
    }

    #[test]
    fn tty_alt_keys_preserve_the_escape_prefix() {
        let mut vm = VM::with_memory_size(64, 4096);
        vm.accept_terminal_key(KeyEvent::new(KeyCode::Char(':'), KeyModifiers::ALT));
        vm.accept_terminal_key(KeyEvent::new(
            KeyCode::Char('f'), KeyModifiers::ALT | KeyModifiers::CONTROL));
        vm.accept_terminal_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::ALT));
        assert_eq!(vm.input_buffer.iter().copied().collect::<Vec<_>>(),
                   [27, b':', 27, 6, 27, 27]);
        assert!(!vm.terminal_quit_requested);
    }
}
