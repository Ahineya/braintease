//! Runs the book's programs one instruction at a time on RVM and records every
//! step. prepare.ts turns the result into the tables printed in the book.
//!
//! Usage: book-runner JOBS.json OUTPUT.json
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
        "halted": matches!(vm.state, VMState::Halted),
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

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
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
