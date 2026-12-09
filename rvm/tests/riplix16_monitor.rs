// Exercise both guest consoles through the same keyboard MMIO.
use ripple_asm::{AssemblerOptions, Linker, RippleAssembler};
use rvm::{constants::TEXT40_BASE_WORD, vm::VMState, VM};

fn boot(console: &str) -> (VM, u32) {
    let asm = RippleAssembler::new(AssemblerOptions {
        bank_size: 4096,
        memory_offset: 1032,
        ..Default::default()
    });
    let object = asm
        .assemble(&format!(
            "{}\n{console}",
            include_str!("../examples/riplix16/monitor.asm")
        ))
        .unwrap();
    let image = Linker::new(4096).link(vec![object]).unwrap();
    let waiting = image.labels["read_key"].absolute_address / 4;
    let mut vm = VM::with_options(4096, 16384, None);
    vm.host_input_enabled = false;
    vm.set_code_memory_limit(8192).unwrap();
    vm.load_binary(&image.to_binary()).unwrap();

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
    assert!(first.contains("LI T0 0015"));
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
    assert!(type_line("i ffff:0\r").contains("Offset 0000-0FFF."));
    assert!(type_line("i\r").contains("LI T0 0021"));
    assert!(type_line("\r").contains("ADD T1 T0 T0"));
    assert!(type_line("i 1:ffx\x08f\r").contains("I 1:0FFF"));
    assert!(type_line("n\r").contains("Offset 0000-0FFF."));
    assert_eq!(prompt(&type_line("w 42\r")), "[I 1:0FFF]");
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
    assert!(help.contains("RIPLIX16  /  RESIDENT MONITOR"));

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
        "g 1:0\rd 2:0\ri 1:4\ri 1:0\rw e f 21\rg 1:0\rd 2:9\x080\r",
        "i 1:10\rw 000e 000f 0015 0000\rw 1 10 f f\rw 42\rw 0\r",
        "i 1:10\r\r\r\r",
        "d 1:fff\rw 2a\rd\rd 0:1\rw 0\rd 2:0\r?\rq\r"
    ));
    assert!(console.starts_with("RIPLIX16  /  RESIDENT MONITOR\n"));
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
    assert!(console.contains("Written. Last cell in this bank.\n[D 1:0FFF] D\nD 1:0FFF  002A *"));
    assert!(console.contains("[D 0:0001] W 0\n[D 0:0002] D 2:0\nD 2:0000  0042 B"));
    assert!(console.contains("Call code (RET returns)"));
    assert!(vm.memory[TEXT40_BASE_WORD..TEXT40_BASE_WORD + 1000]
        .iter()
        .all(|&cell| cell == 0));
}

#[test]
fn addresses_follow_the_prompt_across_memory_spaces() {
    let (_, console) = run_serial(concat!(
        // Install a routine that prints K so the GO target is observable.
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
            "[D 3:0002] {command}\nI banks 0-1, D 0-3. Offset 0000-0FFF.\n[D 3:0002]"
        )));
    }
    for command in ["B 1:0", "B"] {
        assert!(console.contains(&format!(
            "[D 3:0002] {command}\nSyntax? Type ? for commands.\n[D 3:0002]"
        )));
    }
    assert!(console.contains("[D 3:0002] G 1:0200\nK\nReturned to monitor.\n[I 1:0200] B 2"));
    assert!(console.ends_with("Offset 0000-0FFF.\n[I 1:0200] Q\n"));
}
