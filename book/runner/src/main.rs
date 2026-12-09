//! Runs the book's programs one instruction at a time on RVM and records every
//! step. prepare.ts turns the result into the tables printed in the book.
//!
//! Usage: book-runner JOBS.json OUTPUT.json
//!        book-runner --sessions SESSIONS.json OUTPUT.json
//!
//! The second form sits at the resident monitor and types what a reader would type.
//!
//! Guest terminal output also reaches our stdout, so results go to a file.

use rvm::devices::InputScript;
use rvm::vm::VMState;
use rvm::{Instr, VM};
use serde_json::{json, Value};
use std::error::Error;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const NOP: u8 = 0x42;

fn cells(i: &Instr) -> [u16; 4] {
    [u16::from(i.opcode), i.word1, i.word2, i.word3]
}

/// Each range is [bank, offset, count]; the result has one list per range.
fn ranges(job: &Value, key: &str) -> Result<Vec<[usize; 3]>> {
    Ok(serde_json::from_value(job[key].clone())?)
}

/// What the display showed when the program last asked for it to be updated.
fn picture(vm: &VM) -> Option<Value> {
    let display = vm.rgb565_display.as_ref()?.get_state();
    let state = display.lock().ok()?;
    Some(json!({ "width": state.width, "height": state.height, "pixels": *state.front_buffer }))
}

fn run(job: &Value, junk: bool, disk: &str, bank_size: usize, memory: usize, limit: usize) -> Result<Value> {
    let mut vm = VM::with_options(u16::try_from(bank_size)?, memory, Some(disk.into()));
    vm.host_input_enabled = false;
    vm.push_input_string(job["input"].as_str().unwrap_or(""));
    if let Some(keys) = job["keys"].as_str() {
        vm.devices.set_script(InputScript::from_json(keys)?)?;
    }
    // A cassette in the recorder, rewound, with Play pressed. Its clock runs at one sample an instruction.
    let deck = job["tape"].as_str().map(|path| -> Result<_> {
        let mut deck = rvm::cassette::Recorder::default();
        deck.control(serde_json::from_value(json!({ "op": "mount", "path": path, "read_only": true }))?)?;
        deck.control(serde_json::from_value(json!({ "op": "play" }))?)?;
        Ok(std::sync::Arc::new(std::sync::Mutex::new(deck)))
    }).transpose()?;
    vm.devices.cassette = deck.clone();
    for data in serde_json::from_value::<Vec<(usize, usize, Vec<u16>)>>(job["data"].clone())? {
        let start = data.0 * bank_size + data.1;
        vm.memory[start..start + data.2.len()].copy_from_slice(&data.2);
    }
    // Each entry is [bank, offset, opcode, operand, operand, operand]. Gaps hold NOPs.
    let code: Vec<[u16; 6]> = serde_json::from_value(job["code"].clone())?;
    let index = |bank: u16, offset: u16| usize::from(bank) * bank_size + usize::from(offset);
    let size = code.iter().map(|c| index(c[0], c[1]) + 1).max().ok_or("empty program")?;
    vm.instructions = vec![Instr::new(NOP, NOP, 0, 0, 0); size];
    for &[bank, offset, opcode, a, b, c] in &code {
        let opcode = u8::try_from(opcode)?;
        vm.instructions[index(bank, offset)] = Instr::new(opcode, opcode, a, b, c);
    }
    if junk {
        for (n, register) in vm.registers.iter_mut().enumerate().skip(3) {
            *register = 0x5A00 + n as u16;
        }
    }
    // A program that ends in RET goes back to its caller, which here is an address no program has.
    let returns = job["returns"].as_bool().unwrap_or(false);
    if returns {
        (vm.registers[3], vm.registers[4]) = (0xFFFF, 0xFFFF);
    }
    let mut returned = false;
    vm.registers[1] = code[0][1];
    vm.registers[2] = code[0][0];
    vm.state = VMState::Running;

    // Only the steps a listing shows are kept; drawing a picture takes a great many.
    let keep = job["keep"].as_u64().unwrap_or(0);
    let (mut count, mut frames, mut screen) = (0u64, 0, None);
    let mut steps = Vec::new();
    let mut output = Vec::new();
    let mut error = None;
    while matches!(vm.state, VMState::Running) && count < limit as u64 {
        // In user mode these are virtual addresses, and the instruction is found through the map.
        let (mut at, mut bank) = (vm.registers[1], vm.registers[2]);
        let mut fetched = vm.get_current_instruction().as_ref().map(cells);
        let (mut user, busy) = (vm.mmu.user, vm.memory[23]);
        if let Some(deck) = &deck {
            deck.lock().map_err(|_| "the recorder is jammed")?.tick(1);
        }
        if let Err(message) = vm.step() {
            error = Some(message);
            break;
        }
        if let Some(message) = vm.device_error.take() {
            error = Some(message);
            break;
        }
        output.extend(vm.get_output());
        count += 1;
        if returns && vm.registers[1] == 0xFFFF && vm.registers[2] == 0xFFFF {
            returned = true;
            break;
        }
        // An interrupt is taken before the instruction, so this step belonged to the handler.
        // Cell 26 stays zero for SYSCALL and faults, which happen during the instruction.
        if busy == 0 && vm.memory[23] != 0 && vm.memory[26] != 0 {
            (bank, at, user) = (vm.memory[24], vm.memory[25], false);
            fetched = vm.instructions.get(index(bank, at)).map(cells);
        }
        if count <= keep {
            steps.push(json!({ "bank": bank, "at": at, "cells": fetched, "user": user, "registers": vm.registers.to_vec() }));
        }
        if vm.presented_frames != frames {
            frames = vm.presented_frames;
            screen = picture(&vm);
        }
        // A STORE to 0:0009 in mode 2, with the display on, shows the text screen.
        if let Some([0x12, value, b, a]) = fetched {
            let target = (vm.registers[usize::from(b)], vm.registers[usize::from(a)]);
            if target == (0, 9) && vm.registers[usize::from(value)] != 0 && vm.read_cell(0, 6)? == 2 && vm.read_cell(0, 8)? & 1 == 1 {
                screen = Some(json!({ "cells": vm.memory[32..1032] }));
            }
        }
    }
    let memory = ranges(job, "memory")?
        .iter()
        .map(|[bank, offset, count]| {
            let start = bank * bank_size + offset;
            vm.memory.get(start..start + count).map(<[u16]>::to_vec).ok_or("memory range outside RAM")
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let after = ranges(job, "show")?
        .iter()
        .map(|[bank, offset, count]| {
            let start = bank * bank_size + offset;
            vm.instructions.get(start..start + count).map(|s| s.iter().map(cells).collect::<Vec<_>>()).ok_or("code range outside the program")
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(json!({
        "halted": returned || matches!(vm.state, VMState::Halted),
        "error": error,
        "output": String::from_utf8_lossy(&output),
        "steps": steps,
        "count": count,
        "frames": frames,
        "last": vm.registers.to_vec(),
        "screen": screen,
        "memory": memory,
        "code": after,
    }))
}

/// Run until the monitor waits for a key at its prompt.
fn until_prompt(vm: &mut VM, read_key: u16) -> Result<()> {
    for _ in 0..5_000_000 {
        vm.step()?;
        if vm.registers[2] == 0 && vm.registers[1] == read_key && vm.input_buffer.is_empty() {
            return Ok(());
        }
    }
    Err(format!("no prompt; at {:X}:{:04X}", vm.registers[2], vm.registers[1]).into())
}

/// One conversation with a freshly started monitor. Each entry is [line, button]; the button,
/// STOP, RESET or POWER, is pressed a moment after the line has been typed.
fn converse(lines: &[(String, String)], image: &[u8], read_key: u16, disk: &str) -> Result<Vec<String>> {
    let switch_on = || -> Result<VM> {
        let mut vm = VM::with_options(64_000, 256_000, Some(disk.into()));
        vm.host_input_enabled = false;
        vm.set_code_memory_limit(128_000)?;
        vm.load_panel_image(image)?;
        until_prompt(&mut vm, read_key)?;
        Ok(vm)
    };
    let mut vm = switch_on()?;
    let text = |bytes: Vec<u8>| String::from_utf8_lossy(&bytes).into_owned();
    let mut pieces = vec![text(vm.get_output())];
    for (line, button) in lines {
        let mut transcript = Vec::new();
        if button == "POWER" {
            // Memory is gone; the disk is written back when the old machine is dropped.
            drop(vm);
            vm = switch_on()?;
            transcript.extend("\u{1}OFF, AND ON AGAIN\n".bytes());
            transcript.extend(vm.get_output());
            pieces.push(text(transcript));
            continue;
        }
        if !line.is_empty() || button.is_empty() {
            vm.push_input_string(&format!("{line}\r"));
        }
        if button.is_empty() {
            until_prompt(&mut vm, read_key)?;
        } else {
            for _ in 0..20_000 {
                vm.step()?;
            }
            transcript.extend(vm.get_output());
            // The page shows a button where this mark is.
            transcript.extend(format!("\u{1}{button}\n").bytes());
            if button == "STOP" { vm.request_panel_stop() } else { vm.request_panel_reset() }
            until_prompt(&mut vm, read_key)?;
        }
        transcript.extend(vm.get_output());
        pieces.push(text(transcript));
    }
    Ok(pieces)
}

fn sessions(input: &str, out: &str) -> Result<()> {
    let job: Value = serde_json::from_slice(&std::fs::read(input)?)?;
    let image = std::fs::read(job["image"].as_str().ok_or("missing image")?)?;
    let read_key = u16::try_from(job["readKey"].as_u64().ok_or("missing readKey")?)?;
    let disk = job["disk"].as_str().ok_or("missing disk")?;
    let all: Vec<Vec<(String, String)>> = serde_json::from_value(job["sessions"].clone())?;
    let mut results = Vec::new();
    for (n, lines) in all.iter().enumerate() {
        results.push(converse(lines, &image, read_key, &format!("{disk}.s{n}")).map_err(|e| format!("session {n}, {lines:?}: {e}"))?);
    }
    Ok(std::fs::write(out, serde_json::to_vec(&results)?)?)
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let [mode, input, out] = args.as_slice() {
        if mode == "--sessions" {
            return sessions(input, out);
        }
    }
    let [jobs, out] = args.as_slice() else {
        return Err("usage: book-runner JOBS.json OUTPUT.json".into());
    };
    let jobs: Value = serde_json::from_slice(&std::fs::read(jobs)?)?;
    let number = |key: &str| jobs[key].as_u64().map(|n| n as usize).ok_or(format!("missing {key}"));
    let (bank_size, memory, limit) = (number("bankSize")?, number("memory")?, number("limit")?);
    let disk = jobs["disk"].as_str().ok_or("missing disk")?;
    let mut results = Vec::new();
    for (n, job) in jobs["programs"].as_array().ok_or("missing programs")?.iter().enumerate() {
        // Every listing starts with a blank disk of its own, and runs twice: once from a machine
        // just switched on, and once with whatever an earlier program might have left in the registers.
        for junk in [false, true] {
            let result = run(job, junk, &format!("{disk}.{n}.{junk}"), bank_size, memory, limit);
            results.push(result.map_err(|e| format!("{}: {e}", job["where"]))?);
        }
    }
    std::fs::write(out, serde_json::to_vec(&results)?)?;
    Ok(())
}
