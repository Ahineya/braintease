//! Headless keyboard driver for examples/riplix16/book_monitor.py.
//! The wrapper builds the panel image and supplies a private working directory.
use rvm::devices::InputScript;
use rvm::display_rgb565::FrameSnapshot;
use rvm::vm::VMState;
use rvm::VM;
use serde::Deserialize;
use std::{fs, io, path::PathBuf};

#[derive(Deserialize)]
struct Session {
    read_key: u16,
    deposits: String,
    go: String,
    entry: [u16; 2],
    input: String,
    keys: Option<String>,
    then: Vec<String>,
    frame: Option<PathBuf>,
}

fn advance(
    vm: &mut VM,
    target: [u16; 2],
    wait_for_empty_input: bool,
    mut capture: Option<&mut Option<FrameSnapshot>>,
) -> Result<(), String> {
    for _ in 0..5_000_000 {
        let frames = vm.presented_frames;
        vm.step()?;
        if let Some(err) = vm.device_error.take() {
            return Err(err);
        }
        if vm.presented_frames != frames {
            if let Some(slot) = capture.as_deref_mut() {
                if slot.is_none() {
                    *slot = vm.rgb565_display.as_ref().and_then(|d| d.snapshot());
                }
            }
        }
        if matches!(vm.state, VMState::Halted) {
            return Err("visitor halted the machine before reaching the monitor".into());
        }
        if [vm.registers[2], vm.registers[1]] == target
            && (!wait_for_empty_input || vm.input_buffer.is_empty())
        {
            return Ok(());
        }
    }
    Err(format!(
        "did not reach {:X}:{:04X} within the instruction budget (at {:X}:{:04X})",
        target[0], target[1], vm.registers[2], vm.registers[1]
    ))
}

fn check_monitor_commands(vm: &mut VM) -> Result<(), String> {
    let text = String::from_utf8_lossy(&vm.get_output()).into_owned();
    for error in ["\nSyntax?", "\nNo stopped program.", "\nI banks 0-1"] {
        if text.contains(error) {
            return Err(format!("monitor refused a command: {error}"));
        }
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let s: Session = serde_json::from_reader(io::stdin().lock())?;
    let mut vm = VM::with_options(64_000, 256_000, Some("check.disk".into()));
    vm.host_input_enabled = false;
    vm.set_code_memory_limit(128_000)?;
    vm.load_panel_image(&fs::read("monitor.bin")?)?;
    let prompt = [0, s.read_key];
    advance(&mut vm, prompt, true, None)?;
    vm.push_input_string(&s.deposits);
    advance(&mut vm, prompt, true, None)?;
    check_monitor_commands(&mut vm)?;

    vm.push_input_string(&format!("{}\r", s.go));
    advance(&mut vm, s.entry, true, None)?;
    if let Some(keys) = s.keys {
        let script = InputScript::from_json(&keys)?.relative_to(vm.devices.tick())?;
        vm.devices.set_script(script)?;
    }
    vm.push_input_string(&s.input);
    let mut frame = None;
    advance(&mut vm, prompt, false, s.frame.as_ref().map(|_| &mut frame))?;
    if !vm.input_buffer.is_empty() {
        return Err("visitor returned with unread guest input".into());
    }
    let visitor = String::from_utf8_lossy(&vm.get_output()).into_owned();
    if !visitor.contains("\nBRK.") && !visitor.contains("\nReturned to monitor.") {
        return Err("visitor reached the command loop without BRK or RET".into());
    }
    // Materializing the next command only at a prompt keeps a guest from
    // accidentally reading the R of REGS or the Q of Quit as its own input.
    for command in s.then {
        vm.push_input_string(&format!("{command}\r"));
        advance(&mut vm, prompt, true, None)?;
        check_monitor_commands(&mut vm)?;
    }
    if let Some(path) = s.frame {
        let f = frame.ok_or("visitor did not present an RGB frame")?;
        if path.extension().is_some_and(|ext| ext == "png") {
            rvm::capture::write_png(&f, &path)?;
        } else {
            rvm::capture::write_raw(&f, &path)?;
        }
    }
    vm.push_input_string("Q\r");
    for _ in 0..100_000 {
        vm.step()?;
        if matches!(vm.state, VMState::Halted) {
            return Ok(());
        }
    }
    Err("monitor did not quit".into())
}
