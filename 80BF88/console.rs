use super::*;
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers},
    execute, queue,
    style::Print,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{IsTerminal, Write};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use std::time::{Duration, Instant};

// US 83-key keyboard, XT set 1. Each terminal press gets a complete make/break chord.
fn scan_key(key: KeyEvent) -> Option<(u8, bool)> {
    use KeyCode::*;
    let scan = match key.code {
        Char(c) => {
            for (first, plain, shifted) in [
                (0x02, "1234567890-=", "!@#$%^&*()_+"),
                (0x10, "qwertyuiop[]", "QWERTYUIOP{}"),
                (0x1e, "asdfghjkl;'", "ASDFGHJKL:\""),
                (0x29, "`", "~"),
                (0x2b, "\\", "|"),
                (0x2c, "zxcvbnm,./", "ZXCVBNM<>?"),
                (0x39, " ", " "),
            ] {
                if let Some(index) = plain.find(c) {
                    return Some((first + index as u8, false));
                }
                if let Some(index) = shifted.find(c) {
                    return Some((first + index as u8, true));
                }
            }
            return None;
        }
        Esc => 0x01,
        Backspace => 0x0e,
        Tab => 0x0f,
        BackTab => return Some((0x0f, true)),
        Enter => 0x1c,
        F(n @ 1..=10) => 0x3a + n,
        Home => 0x47,
        Up => 0x48,
        PageUp => 0x49,
        Left => 0x4b,
        Right => 0x4d,
        End => 0x4f,
        Down => 0x50,
        PageDown => 0x51,
        Insert => 0x52,
        Delete => 0x53,
        _ => return None,
    };
    Some((scan, false))
}

fn keyboard(ppi: &mut ppi::SystemPorts) -> io::Result<bool> {
    while event::poll(Duration::ZERO)? {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        // Traditional terminals send 0x1d for Ctrl+]. Crossterm decodes it as Ctrl+5.
        if ctrl && matches!(key.code, KeyCode::Char(']' | '5')) {
            return Ok(false);
        }
        if let Some((code, shifted)) = scan_key(key) {
            let mut modifiers = Vec::with_capacity(3);
            if ctrl {
                modifiers.push(0x1d);
            }
            if key.modifiers.contains(KeyModifiers::ALT) {
                modifiers.push(0x38);
            }
            if shifted || key.modifiers.contains(KeyModifiers::SHIFT) {
                modifiers.push(0x2a);
            }
            ppi.queue_chord(code, &modifiers);
        }
    }
    Ok(true)
}

#[derive(Default)]
struct Screen {
    lines: Vec<String>,
    cursor: Option<(u16, u16)>,
    size: (u16, u16),
}

impl Screen {
    fn open() -> io::Result<Self> {
        if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
            return Err(io::Error::other("interactive mode requires a terminal"));
        }
        terminal::enable_raw_mode()?;
        let screen = Self::default();
        execute!(
            io::stdout(),
            EnterAlternateScreen,
            Hide,
            Clear(ClearType::All)
        )?;
        Ok(screen)
    }

    fn draw(&mut self, status: &str, board: &Board) -> io::Result<()> {
        let (width, height) = terminal::size()?;
        let rows = height.saturating_sub(1).min(25);
        let display = &board.display;
        let cursor = display.cursor();
        // On short terminals, keep the hardware cursor in view as DOS scrolls.
        let top = cursor.map_or(0, |(_, row)| (row + 1).saturating_sub(rows));
        let mut lines = vec![status.to_owned()];
        if display.mode() & 8 != 0 {
            lines.extend(
                display
                    .text(|addr| board.memory.read(addr))
                    .into_iter()
                    .skip(top as usize)
                    .take(rows as usize),
            );
        }
        lines.resize(rows as usize + 1, String::new());
        for line in &mut lines {
            line.truncate(width as usize);
        } // MDA text and status are ASCII.
        let cursor = cursor
            .filter(|&(col, row)| col < width && row >= top && rows > 0)
            .map(|(col, row)| (col, row - top + 1));
        let mut out = io::stdout().lock();
        if self.size != (width, height) {
            queue!(out, Clear(ClearType::All))?;
            self.lines.clear();
            self.size = (width, height);
        }
        let mut moved = false;
        for (row, line) in lines.iter().enumerate() {
            if Some(line) != self.lines.get(row) {
                queue!(
                    out,
                    MoveTo(0, row as u16),
                    Clear(ClearType::CurrentLine),
                    Print(line)
                )?;
                moved = true;
            }
        }
        if moved || cursor != self.cursor {
            match cursor {
                Some((x, y)) => queue!(out, MoveTo(x, y), Show)?,
                None => queue!(out, Hide)?,
            }
            out.flush()?;
        }
        self.lines = lines;
        self.cursor = cursor;
        Ok(())
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

pub(super) fn run(
    runner: &mut Runner,
    machine: &mut Machine,
    board: &mut Board,
    resumed: bool,
) -> Result<()> {
    let quit = Arc::new(AtomicBool::new(false));
    #[cfg(unix)]
    for signal in [
        signal_hook::consts::SIGINT,
        signal_hook::consts::SIGHUP,
        signal_hook::consts::SIGTERM,
    ] {
        signal_hook::flag::register(signal, Arc::clone(&quit))?;
    }
    let mut screen = Screen::open()?;
    let start = Instant::now();
    let mut refresh = start;
    let mut sample = start;
    let mut dispatches = 0;
    let mut guest_steps = 0_u64;
    let start_state = if resumed {
        "BIOS bootstrap"
    } else {
        "Cold reset"
    };
    let mut status = format!("80BF88  {start_state}  |  Ctrl+] quit");
    loop {
        let now = Instant::now();
        if now >= refresh {
            if quit.load(Ordering::Relaxed) || !keyboard(&mut board.ppi)? {
                return Ok(());
            }
            if now.duration_since(sample) >= Duration::from_secs(1) {
                let elapsed = now.duration_since(start).as_secs();
                let seconds = now.duration_since(sample).as_secs_f64();
                let rate = dispatches as f64 / seconds / 1e6;
                status = format!(
                    "80BF88  {}:{:02}  {:04X}:{:04X}  {:.0} steps/s  {:.1}M BF dispatch/s  |  Ctrl+] quit",
                    elapsed / 60,
                    elapsed % 60,
                    register(machine, CS),
                    register(machine, IP),
                    guest_steps as f64 / seconds,
                    rate
                );
                sample = now;
                dispatches = 0;
                guest_steps = 0;
            }
            screen.draw(&status, board)?;
            // The regression inspects these histories. Bound them in an open-ended session.
            board.keyboard_reads.clear();
            board.irq_vectors.clear();
            board.speaker_data.clear();
            board.cassette_reads.clear();
            board.disk.commands.clear();
            refresh = now + Duration::from_millis(50);
        }
        // Yield to the terminal even while POST is running with interrupts masked.
        let before = machine.dispatches();
        let steps_before = machine.read_cell(STEP_COUNT);
        let stop = board
            .memory
            .run(machine, 200_000, |m, b| runner.run(m, b))?;
        let steps_after = machine.read_cell(STEP_COUNT);
        let retired = if steps_after > steps_before {
            // The free-running BF loop starts another 65535-instruction batch.
            steps_before + (u16::MAX - steps_after)
        } else {
            steps_before - steps_after
        };
        guest_steps += u64::from(retired);
        dispatches += machine.dispatches() - before;
        if stop != BusStop::Budget {
            if let Some((access, clock)) = stop.device()? {
                board.answer(access, clock)?;
            } else {
                restart_batch(machine)?;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dos_command_keys_map_to_xt_scans() {
        for (ch, scan, shifted) in [
            ('d', 0x20, false),
            ('D', 0x20, true),
            (':', 0x27, true),
            ('?', 0x35, true),
            ('\\', 0x2b, false),
            ('~', 0x29, true),
        ] {
            assert_eq!(
                scan_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)),
                Some((scan, shifted))
            );
        }
    }
}
