// Exercise both guest consoles through the same keyboard MMIO.
use ripple_asm::{AssemblerOptions, Linker, RippleAssembler};
use rvm::{constants::TEXT40_BASE_WORD, vm::VMState, VM};

const BANK_SIZE: u16 = 64_000;
const BANK: usize = BANK_SIZE as usize;

fn boot(console: &str) -> (VM, u32) {
    let asm = RippleAssembler::new(AssemblerOptions {
        bank_size: BANK_SIZE,
        memory_offset: 1032,
        ..Default::default()
    });
    let object = asm
        .assemble(&format!(
            "{}\n{console}",
            include_str!("../examples/riplix16/monitor.asm")
        ))
        .unwrap();
    let image = Linker::new(BANK_SIZE).link(vec![object]).unwrap();
    let waiting = image.labels["read_key"].absolute_address / 4;
    let mut vm = VM::with_options(BANK_SIZE, 4 * BANK, None);
    vm.host_input_enabled = false;
    vm.set_code_memory_limit(2 * BANK).unwrap();
    vm.load_panel_image(&image.to_binary()).unwrap();

    (vm, waiting)
}

#[test]
fn inspect_patch_and_run_the_workbench() {
    let (mut vm, waiting) = boot(include_str!("../examples/riplix16/text40.asm"));
    let mut type_line = |keys: &str| {
        vm.push_input_string(keys);
        for _ in 0..500_000 {
            vm.step().unwrap();
            if vm.input_buffer.is_empty()
                && vm.registers[2] == 0
                && u32::from(vm.registers[1]) == waiting
            {
                return vm.memory[TEXT40_BASE_WORD..TEXT40_BASE_WORD + 1000]
                    .chunks_exact(40)
                    .map(|row| {
                        row.iter()
                            .map(|word| match *word as u8 {
                                0 => ' ',
                                c => char::from(c),
                            })
                            .collect::<String>()
                    })
                    .collect::<Vec<_>>()
                    .join("\n");
            }
        }
        panic!("monitor failed to return to input after {keys:?}");
    };

    // Check the actual edit row independently of old addresses in history.
    let prompt = |screen: &str| screen.lines().nth(22).unwrap().trim_end().to_owned();
    let first = type_line("");
    assert!(first.contains("NOP"));
    for line in [
        "W E F 15",
        "W 1 10 F F",
        "W E 11 2",
        "W 12 10 11 0",
        "W E 11 B00",
        "W 1 10 10 11",
        "W E 11 80",
        "W 12 10 0 11",
        "W 14 0 4 3",
        "I 1:0",
    ] {
        type_line(&format!("{line}\r"));
    }
    assert_eq!(prompt(&first), "[I 1:0000]");
    assert!(type_line("g\r").contains("Program output: *"));
    assert_eq!(prompt(&type_line("d 0:0\r")), "[D 0:0000]");
    assert_eq!(prompt(&type_line("b 1\r")), "[D 1:0000]");
    assert_eq!(prompt(&type_line("i 0200\r")), "[I 1:0200]");
    assert!(type_line("d 2:0\r").contains("D 2:0000  002A *"));
    type_line("i 1:0\r");
    assert_eq!(prompt(&type_line("w e f 21")), "[I 1:0000] W E F 21");
    let next = type_line("\r");
    assert_eq!(prompt(&next), "[I 1:0001]");
    assert!(next.contains("ADD T1 T0 T0"));
    assert!(type_line("g 0\r").contains("Program output: B"));
    assert!(type_line("d 2:0\r").contains("D 2:0000  0042 B"));
    assert_eq!(prompt(&type_line("w abcd\r")), "[D 2:0001]");
    assert_eq!(prompt(&type_line("w 42\r")), "[D 2:0002]");
    let invalid = type_line("w 10000\r");
    assert!(invalid.contains("Syntax?"));
    assert_eq!(prompt(&invalid), "[D 2:0002]");
    assert!(type_line("d 2:0\r").contains("D 2:0000  ABCD"));
    assert!(type_line("\r").contains("D 2:0001  0042 B"));
    type_line("i 1:0\r");
    assert!(type_line("w 0e ff\r").contains("Syntax?"));
    assert!(type_line("i ffff:0\r").contains("Offset 0000-F9FF."));
    assert!(type_line("i\r").contains("LI T0 0021"));
    assert!(type_line("\r").contains("ADD T1 T0 T0"));
    assert!(type_line("i 1:f9fx\x08f\r").contains("I 1:F9FF"));
    assert!(type_line("n\r").contains("Offset 0000-F9FF."));
    assert_eq!(prompt(&type_line("w 42\r")), "[I 1:F9FF]");
    assert!(type_line("i\r").contains("NOP"));
    // Even a 37-character command still fits above the footer and survives editing.
    let long = format!("i{}1:0", " ".repeat(33));
    let editing = type_line(&long);
    assert!(editing.lines().nth(23).unwrap().contains("1:0"));
    assert!(editing.lines().nth(24).unwrap().contains("? Help"));
    assert_eq!(prompt(&type_line("\r")), "[I 1:0000]");
    let help = type_line("?\r");
    assert!(help.contains("Call code (RET returns)"));
    assert!(help.contains("B bank"));
    assert!(help.contains("RIPPLE I  /  RESIDENT MONITOR"));

    vm.push_input_string("q\r");
    for _ in 0..20_000 {
        vm.step().unwrap();
        if matches!(vm.state, VMState::Halted) {
            return;
        }
    }
    panic!("quit did not halt the VM");
}

fn run_serial(commands: &str) -> (VM, String) {
    let (mut vm, _) = boot(include_str!("../examples/riplix16/tty.asm"));
    vm.push_input_string(commands);
    for _ in 0..500_000 {
        vm.step().unwrap();
        if matches!(vm.state, VMState::Halted) {
            break;
        }
    }
    assert!(matches!(vm.state, VMState::Halted));
    let bytes: Vec<_> = vm.output_buffer.iter().copied().collect();
    (vm, String::from_utf8(bytes).unwrap())
}

#[test]
fn serial_monitor_uses_cell_zero_without_touching_video_ram() {
    let (vm, console) = run_serial(concat!(
        "i 1:0\rw e f 15\rw 1 10 f f\rw e 11 2\rw 12 10 11 0\rw 12 10 0 0\rw 14 0 4 3\ri 1:0\r",
        "g 1:0\rd 2:0\ri 1:4\ri 1:0\rw e f 21\rg 1:0\rd 2:9\x080\r",
        "i 1:10\rw 000e 000f 0015 0000\rw 1 10 f f\rw 42\rw 0\r",
        "i 1:10\r\r\r\r",
        "d 1:f9ff\rw 2a\rd\rd 0:1\rw 0\rd 2:0\r?\rq\r"
    ));
    assert!(console.starts_with("RIPPLE I  /  RESIDENT MONITOR\n"));
    assert!(console.contains("[I 1:0000] G 1:0\n*\nReturned to monitor."));
    assert!(console.contains("D 2:0000  002A *\n"));
    assert!(console.contains("STORE T1 R0 R0\n"));
    assert!(console.contains("[I 1:0001] G 1:0\nB\nReturned to monitor."));
    assert!(console.contains("D 2:0000  0042 B\n"));
    assert!(console.contains("[I 1:0010] W 000E 000F 0015 0000"));
    assert!(console.contains("[I 1:0011] W 1 10 F F"));
    assert!(console.contains("[I 1:0012] W 42"));
    assert!(console.contains("[I 1:0013] W 0"));
    assert!(console.contains("I 1:0010  000E 000F 0015 0000"));
    assert!(console.contains("I 1:0011  0001 0010 000F 000F"));
    assert!(console.contains("I 1:0012  0042 0000 0000 0000"));
    assert!(console.contains("I 1:0013  0000 0000 0000 0000"));
    assert!(console.contains("Written. Last cell in this bank.\n[D 1:F9FF] D\nD 1:F9FF  002A *"));
    assert!(console.contains("[D 0:0001] W 0\n[D 0:0002] D 2:0\nD 2:0000  0042 B"));
    assert!(console.contains("Call code (RET returns)"));
    assert!(vm.memory[TEXT40_BASE_WORD..TEXT40_BASE_WORD + 1000]
        .iter()
        .all(|&cell| cell == 0));
}

#[test]
fn addresses_follow_the_prompt_across_memory_spaces() {
    let (_, console) = run_serial(concat!(
        // Give the two explicit entry points distinct output.
        "i 1:0\rw e f 2a\rw 12 f 0 0\rw 14 0 4 3\r",
        "d 0:0\rb 1\ri 0200\rw e f 4b\rw 12 f 0 0\rw 14 0 4 3\r",
        "d 0200\rg\rg 0\rd 0:600\ri\rd 1:002\rb 0\rb 3\r",
        "g\ri 10\rb 4\rb 1:0\rb\rg 1:0200\rb 2\rq\r"
    ));
    assert!(console.contains("[D 0:0000] B 1\n[D 1:0000] I 0200\nI 1:0200"));
    assert!(console.contains("[D 1:0200] G\nK\nReturned to monitor.\n[I 1:0200] G 0\n*\n"));
    assert!(console.contains("[D 0:0600] I\nI 0:0600"));
    // Switching to the keyboard register leaves the queued command intact.
    assert!(console.contains("[D 1:0002] B 0\n[D 0:0002] B 3\n[D 3:0002] G"));
    for command in ["G", "I 10", "B 4"] {
        assert!(console.contains(&format!(
            "[D 3:0002] {command}\nI banks 0-1, D 0-3. Offset 0000-F9FF.\n[D 3:0002]"
        )));
    }
    for command in ["B 1:0", "B"] {
        assert!(console.contains(&format!(
            "[D 3:0002] {command}\nSyntax? Type ? for commands.\n[D 3:0002]"
        )));
    }
    assert!(console.contains("[D 3:0002] G 1:0200\nK\nReturned to monitor.\n[I 1:0200] B 2"));
    assert!(console.ends_with("Offset 0000-F9FF.\n[I 1:0200] Q\n"));
}

fn until(vm: &mut VM, bank: u16, pc: u16) {
    for _ in 0..500_000 {
        vm.step().unwrap();
        if vm.registers[2] == bank && vm.registers[1] == pc && vm.input_buffer.is_empty() {
            return;
        }
    }
    panic!(
        "did not reach {bank}:{pc:04X}, last PC {:?}",
        &vm.registers[1..3]
    );
}

fn serial_output(vm: &VM) -> String {
    String::from_utf8(vm.output_buffer.iter().copied().collect()).unwrap()
}

#[test]
fn text40_reports_the_local_recorders_result_at_the_prompt() {
    use rvm::cassette::Recorder;
    use std::{
        path::Path,
        sync::{Arc, Mutex},
    };

    let (mut vm, waiting) = boot(include_str!("../examples/riplix16/text40.asm"));
    let tape = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/riplix16/first-42.wav");
    for (medium, expected) in [
        (None, "Tape error 000B."),
        (Some(tape.as_path()), "Tape OK."),
    ] {
        vm.devices.cassette = Some(Arc::new(Mutex::new(
            Recorder::for_terminal(medium, None).unwrap(),
        )));
        vm.push_input_string("G 0:4\r");
        until(&mut vm, 0, waiting as u16);
        let screen: String = vm.memory[TEXT40_BASE_WORD..TEXT40_BASE_WORD + 1000]
            .iter()
            .map(|&cell| char::from(cell as u8))
            .collect();
        assert!(screen.contains(expected));
    }
    assert_eq!(vm.memory[3 * BANK + 0x84..3 * BANK + 0x86], [0, 3]);
    assert_eq!(vm.instructions[BANK + 0x200].opcode, 14);
}

#[test]
fn stop_patch_and_continue_inside_an_irq_handler() {
    use rvm::constants::{HDR_IRQ_BUSY, HDR_IRQ_ENABLE, HDR_IRQ_STATUS, IRQ_SW, IRQ_TIMER};
    let (mut vm, waiting) = boot(include_str!("../examples/riplix16/tty.asm"));
    until(&mut vm, 0, waiting as u16);
    assert_eq!(vm.memory[HDR_IRQ_ENABLE], IRQ_SW | IRQ_TIMER);
    vm.push_input_string(concat!(
        // Install a spinning handler followed by acknowledge and IRET.
        "I 1:0300\rW 13 0 1 0300\rW E 12 17\rW 12 12 0 12\rW 22\r",
        "D 0:18\rW 1\rW 300\r",
        // Raise the software IRQ, then print K upon returning from it.
        "I 1:0200\rW E F 15\rW E 10 1\rW 12 10 0 F\r",
        "W E 10 4B\rW 12 10 0 0\rW 14 0 4 3\rG 0200\r",
    ));
    until(&mut vm, 1, 0x300);
    assert_ne!(vm.memory[HDR_IRQ_BUSY], 0);
    let interrupted = vm.registers;
    vm.request_panel_stop();
    until(&mut vm, 0, waiting as u16);
    assert_eq!(&vm.memory[3 * BANK + 0x100..3 * BANK + 0x120], &interrupted);
    assert_eq!(vm.memory[HDR_IRQ_BUSY], 0);
    assert!(serial_output(&vm).ends_with("[I 1:0300] "));
    // Step the self-jump, then repair it. Step through NOP, LI, ACK and
    // IRET and inspect the interrupted program before it prints K.
    vm.push_input_string("S\rREGS\rD 3:010F\rPC\rW 42\rS\rS\rS\rS\rREGS\r");
    until(&mut vm, 0, waiting as u16);
    let after_iret = serial_output(&vm);
    assert!(after_iret.ends_with("[I 1:0203] "));
    assert!(after_iret.contains("PC=0203*"));
    assert!(!after_iret.contains("\nK\n"));
    vm.push_input_string("C\r");
    until(&mut vm, 0, waiting as u16);
    let out = serial_output(&vm);
    assert!(out.contains("PC=0300"));
    assert!(out.ends_with("K\nReturned to monitor.\n[I 1:0200] "));
    assert_eq!(vm.memory[HDR_IRQ_ENABLE], IRQ_SW | IRQ_TIMER);
    assert_eq!(vm.memory[HDR_IRQ_BUSY] | vm.memory[HDR_IRQ_STATUS], 0);
}

#[test]
fn break_keeps_site_and_editable_continuation_separate() {
    let (vm, console) = run_serial(concat!(
        "I 1:0200\rW 19\rW 12 F 0 0\rW 14 0 4 3\rG 0200\r",
        "REGS\rD 3:010F\rW 5A\rPC\rC\rC\rQ\r"
    ));
    assert!(console.contains("BRK."));
    assert!(console.contains("PC=0201"));
    assert!(console.contains("[I 1:0200] C\nZ\nReturned to monitor."));
    assert!(console.contains("No stopped program."));
    assert_eq!(&vm.memory[3 * BANK + 0x120..3 * BANK + 0x122], &[0x200, 1]);
}

#[test]
fn high_addresses_are_distinct_and_break_can_cross_the_bank_boundary() {
    let (vm, console) = run_serial(concat!(
        "D 0:7FFF\rW 1\rD 0:1000\rW AAAA\rD 1:0\rW BBBB\rD 3:F9FF\rW CAFE\r",
        "D FA00\rD FFFF\rD\rI 0:F9FF\rW 19\rI FA00\rG\r",
        "REGS\rPC\rS\rREGS\rC\rQ\r"
    ));
    assert!(console.contains("D 0:8000  0000"));
    assert_eq!(vm.memory[0x1000], 0xaaaa);
    assert_eq!(vm.memory[BANK], 0xbbbb);
    assert_eq!(vm.memory[4 * BANK - 1], 0xcafe);
    assert_eq!(console.matches("Offset 0000-F9FF.").count(), 3);
    assert!(console.contains("D 3:F9FF  CAFE"));
    assert!(console.contains("I 0:F9FF  0019"));
    assert!(console.contains("PCB=0001") && console.contains("PC=0000"));
    assert!(console.contains("I 1:0001  0042") && console.contains("PC=0001*"));
    assert!(console.contains("Returned to monitor."));
}

#[test]
fn both_monitors_leave_the_books_boundary_slots_and_map_page_to_the_visitor() {
    for console in [
        include_str!("../examples/riplix16/tty.asm"),
        include_str!("../examples/riplix16/text40.asm"),
    ] {
        let (mut vm, waiting) = boot(console);
        assert!(
            vm.instructions.len() <= BANK - 2,
            "monitor overlaps I0:F9FE"
        );
        let page = 3 * BANK + 0x0200..3 * BANK + 0x0400;
        let pattern: Vec<u16> = (0..512).map(|n| 0xA500 ^ n).collect();
        vm.memory[page.clone()].copy_from_slice(&pattern);
        until(&mut vm, 0, waiting as u16);

        // Cross the boundary into the work bank, then stop a visitor loop after
        // it raises the monitor's default software interrupt.
        vm.push_input_string(concat!(
            "I 0:F9FE\rW 42\rW 19\rG F9FE\rREGS\rS\rC\r",
            "I 1:0200\rW E F 15\rW E 10 1\rW 12 10 0 F\rW 13 0 1 0203\rG 0200\r",
        ));
        until(&mut vm, 1, 0x203);
        vm.step().unwrap();
        until(&mut vm, 1, 0x203);
        vm.request_panel_stop();
        until(&mut vm, 0, waiting as u16);
        vm.push_input_string("REGS\rSTEP\r");
        until(&mut vm, 0, waiting as u16);
        assert_eq!(&vm.memory[page.clone()], &pattern);
        vm.request_panel_reset();
        until(&mut vm, 0, waiting as u16);
        assert_eq!(&vm.memory[page], &pattern);
        assert_eq!(vm.instructions[BANK - 2].opcode, 0x42);
        assert_eq!(vm.instructions[BANK - 1].opcode, 0x19);
    }
}

#[test]
fn warm_reset_repairs_resident_code_and_data_and_keeps_workbench() {
    use rvm::constants::DATA_SECTION_OFFSET;
    let (mut vm, waiting) = boot(include_str!("../examples/riplix16/tty.asm"));
    vm.push_input_string(
        "W E F 42\rW 12 F 0 0\rW 14 0 4 3\rD 1:F9FF\rW CAFE\rI 1:0200\rW 13 0 1 0200\rG 0200\r",
    );
    until(&mut vm, 1, 0x200);
    vm.instructions[2] = vm.instructions[BANK + 0x200];
    vm.memory[DATA_SECTION_OFFSET] = 0xdead;
    vm.state = VMState::Halted;
    vm.request_panel_reset();
    until(&mut vm, 0, waiting as u16);
    assert_eq!(vm.memory[DATA_SECTION_OFFSET], 82);
    assert_eq!(vm.memory[2 * BANK - 1], 0xcafe);
    assert_eq!(vm.instructions[BANK + 0x200].word3, 0x200);
    vm.push_input_string("C\rG\r");
    until(&mut vm, 0, waiting as u16);
    let out = serial_output(&vm);
    assert!(out.contains("Warm RESET."));
    assert!(out.contains("No stopped program."));
    assert!(out.ends_with("B\nReturned to monitor.\n[I 1:0000] "));
}

#[test]
fn text40_stop_and_reset_work_even_with_the_guest_irq_mask_cleared() {
    let (mut vm, waiting) = boot(include_str!("../examples/riplix16/text40.asm"));
    vm.push_input_string("D 0:16\rW 0\rI 1:0200\rW 13 0 1 0200\rG 0200\r");
    until(&mut vm, 1, 0x200);
    assert_eq!(vm.memory[rvm::constants::HDR_IRQ_ENABLE], 0);
    vm.request_panel_stop();
    until(&mut vm, 0, waiting as u16);
    let row = |vm: &VM| -> String {
        vm.memory[TEXT40_BASE_WORD + 22 * 40..TEXT40_BASE_WORD + 23 * 40]
            .iter()
            .map(|&cell| char::from(cell as u8))
            .collect()
    };
    assert!(row(&vm).starts_with("[I 1:0200]"));
    vm.push_input_string("W E F 2A\rW 13 0 1 0200\rSTEP\rREGS\r");
    until(&mut vm, 0, waiting as u16);
    assert!(row(&vm).starts_with("[I 1:0201]"));
    let cells: String = vm.memory[TEXT40_BASE_WORD..TEXT40_BASE_WORD + 1000]
        .iter()
        .map(|&cell| char::from(cell as u8))
        .collect();
    assert!(cells.contains("T0=002A*"));
    vm.push_input_string("C\r");
    until(&mut vm, 1, 0x200);
    assert_eq!(vm.memory[rvm::constants::HDR_IRQ_ENABLE], 0);
    vm.request_panel_reset();
    until(&mut vm, 0, waiting as u16);
    assert!(row(&vm).starts_with("[I 1:0000]"));
    assert_eq!(vm.memory[rvm::constants::HDR_IRQ_ENABLE], 3);
}

#[test]
fn step_from_a_break_executes_one_instruction_in_each_runner() {
    let commands = concat!(
        "STEP\rSTUFF\rS 12\r", // A snapshot is required, and neither spelling takes operands.
        "I 1:200\rW 19\rW E F 15\rW 1 10 F F\rW 13 0 1 205\rW 0\rW 19\rW 14 0 4 3\r",
        "G 200\rD 2:123\rSTEP\rREGS\rS\rREGS\rS\rREGS\rS\rC\rQ\r"
    );
    for (batched, jit) in [(false, false), (true, false), (true, true)] {
        let (mut vm, _) = boot(include_str!("../examples/riplix16/tty.asm"));
        vm.jit_enabled = jit;
        vm.push_input_string(commands);
        for _ in 0..200_000 {
            if batched {
                // A zero-budget poll between batches must not consume a step.
                assert_eq!(vm.run_batch(0).unwrap(), 0);
                vm.run_batch(4096).unwrap();
            } else {
                vm.step().unwrap();
            }
            if matches!(vm.state, VMState::Halted) {
                break;
            }
        }
        assert!(matches!(vm.state, VMState::Halted));
        let out = serial_output(&vm);
        assert!(out.contains("No stopped program."));
        assert_eq!(out.matches("Syntax? Type ?").count(), 2);
        assert_eq!(out.matches("STEP. Next instruction.").count(), 4);
        let mut stops = out.split("STEP. Next instruction.").skip(1);
        let li = stops.next().unwrap();
        assert!(li.contains("I 1:0202  0001") && li.contains("ADD T1 T0 T0"));
        assert!(li.contains("T0=0015*") && li.contains("PC=0202*"));
        let add = stops.next().unwrap();
        assert!(add.contains("I 1:0203  0013") && add.contains("T1=002A*"));
        assert!(add.contains("T0=0015\n"));
        let jump = stops.next().unwrap();
        assert!(jump.contains("I 1:0205  0019") && jump.contains("PC=0205*"));
        assert!(!jump.contains("T1=002A*"));
        let brk = stops.next().unwrap();
        assert!(brk.contains("I 1:0206  0014") && brk.contains("Returned to monitor."));
    }
}
