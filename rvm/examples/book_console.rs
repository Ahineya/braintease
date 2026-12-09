//! Headless keyboard driver for examples/riplix16/book_monitor.py.
//! The wrapper builds the panel image and supplies a private working directory.
use rvm::devices::InputScript;
use rvm::display_rgb565::FrameSnapshot;
use rvm::display_text40::Text40Snapshot;
use rvm::vm::VMState;
use rvm::VM;
use serde::Deserialize;
use std::{
    fs, io,
    path::{Path, PathBuf},
};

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
    last_frame: Option<PathBuf>,
    text40: Option<PathBuf>,
    stop_after: Option<u64>,
}

const BUDGET: u64 = 5_000_000;

fn step(vm: &mut VM) -> Result<(), String> {
    vm.step()?;
    if let Some(err) = vm.device_error.take() {
        return Err(err);
    }
    if matches!(vm.state, VMState::Halted) {
        return Err("visitor halted the machine before reaching the monitor".into());
    }
    Ok(())
}

// The monitor consumes all queued keystrokes before the next phase starts.
fn advance(vm: &mut VM, target: [u16; 2]) -> Result<(), String> {
    for _ in 0..BUDGET {
        step(vm)?;
        if [vm.registers[2], vm.registers[1]] == target && vm.input_buffer.is_empty() {
            return Ok(());
        }
    }
    Err(format!(
        "did not reach {:X}:{:04X} within the instruction budget (at {:X}:{:04X})",
        target[0], target[1], vm.registers[2], vm.registers[1]
    ))
}

#[derive(Default)]
struct Captures {
    first: Option<FrameSnapshot>,
    last: Option<FrameSnapshot>,
    text: Option<Text40Snapshot>,
}

fn run_guest(vm: &mut VM, s: &Session) -> Result<Captures, String> {
    // G has just set RAB:RA. Stop observing at its return address or at
    // panel suspension, before the monitor can paint over the guest.
    let return_to = [vm.registers[4], vm.registers[3]];
    let start = vm.executed_instructions;
    let mut capture = Captures::default();
    loop {
        let count = vm.executed_instructions - start;
        let pc = [vm.registers[2], vm.registers[1]];
        if vm.panel_status() != 0 || (!vm.mmu.user && pc == return_to) {
            break;
        }
        if s.stop_after == Some(count) {
            vm.request_panel_stop();
        } else if count >= s.stop_after.unwrap_or(BUDGET) {
            return Err(
                "visitor exceeded the instruction budget before returning to the monitor".into(),
            );
        }

        let rgb = vm.presented_frames;
        let text = vm.presented_text_pages;
        step(vm)?;
        if vm.presented_frames != rgb {
            if let Some(display) = &vm.rgb565_display {
                if s.frame.is_some() && capture.first.is_none() {
                    capture.first = display.snapshot();
                }
                if s.last_frame.is_some() {
                    capture.last = display.snapshot();
                }
            }
        }
        if s.text40.is_some() && vm.presented_text_pages != text {
            capture.text = Some(Text40Snapshot::from_memory(
                &vm.memory,
                vm.presented_text_pages,
            ));
        }
    }
    // STOP can lose a race with BRK on the Nth instruction. Only report
    // a successful counted run when the hardware actually accepted STOP.
    if let Some(n) = s.stop_after {
        if vm.panel_status() != 1 {
            return Err(format!(
                "visitor finished before the requested panel STOP after {n} instructions"
            ));
        }
    }
    Ok(capture)
}

fn save_rgb(path: &Path, frame: Option<&FrameSnapshot>) -> Result<(), String> {
    let frame = frame.ok_or("visitor did not present an RGB frame")?;
    if path.extension().is_some_and(|ext| ext == "png") {
        rvm::capture::write_png(frame, path)
    } else {
        rvm::capture::write_raw(frame, path)
    }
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
    advance(&mut vm, prompt)?;
    vm.push_input_string(&s.deposits);
    advance(&mut vm, prompt)?;
    check_monitor_commands(&mut vm)?;

    vm.push_input_string(&format!("{}\r", s.go));
    advance(&mut vm, s.entry)?;
    if let Some(keys) = &s.keys {
        let script = InputScript::from_json(keys)?.relative_to(vm.devices.tick())?;
        vm.devices.set_script(script)?;
    }
    vm.push_input_string(&s.input);
    let capture = run_guest(&mut vm, &s)?;
    if s.stop_after.is_some() {
        // The suspended visitor may not have read all of its scripted keys.
        // Do not type those remaining bytes at the monitor prompt.
        vm.input_buffer.clear();
    } else if !vm.input_buffer.is_empty() {
        return Err("visitor returned with unread guest input".into());
    }
    advance(&mut vm, prompt)?;
    let visitor = String::from_utf8_lossy(&vm.get_output()).into_owned();
    if s.stop_after.is_none()
        && !visitor.contains("\nBRK.")
        && !visitor.contains("\nReturned to monitor.")
    {
        return Err("visitor reached the command loop without BRK or RET".into());
    }
    // Materializing the next command only at a prompt keeps a guest from
    // accidentally reading the R of REGS or the Q of Quit as its own input.
    for command in s.then {
        vm.push_input_string(&format!("{command}\r"));
        advance(&mut vm, prompt)?;
        check_monitor_commands(&mut vm)?;
    }
    if let Some(path) = s.frame {
        save_rgb(&path, capture.first.as_ref())?;
    }
    if let Some(path) = s.last_frame {
        save_rgb(&path, capture.last.as_ref())?;
    }
    if let Some(path) = s.text40 {
        let page = capture
            .text
            .ok_or("visitor did not flush an enabled TEXT40 page")?;
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            fs::create_dir_all(parent)?;
        }
        if path.extension().is_some_and(|ext| ext == "json") {
            let data = serde_json::json!({"cells": &page.cells[..]});
            fs::write(path, serde_json::to_vec(&data)?)?;
        } else {
            fs::write(path, page.text())?;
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
