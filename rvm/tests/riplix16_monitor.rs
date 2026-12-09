// Exercise the resident monitor through its keyboard and TEXT40 VRAM.
use ripple_asm::{AssemblerOptions, Linker, RippleAssembler};
use rvm::{constants::TEXT40_BASE_WORD, vm::VMState, VM};

#[test]
fn inspect_patch_and_run_the_workbench() {
    let asm = RippleAssembler::new(AssemblerOptions {
        bank_size: 4096,
        memory_offset: 1032,
        ..Default::default()
    });
    let object = asm
        .assemble(include_str!("../examples/riplix16/monitor.asm"))
        .unwrap();
    let image = Linker::new(4096).link(vec![object]).unwrap();
    let waiting = image.labels["read_key"].absolute_address / 4;
    let mut vm = VM::with_options(4096, 16384, None);
    vm.host_input_enabled = false;
    vm.set_code_memory_limit(8192).unwrap();
    vm.load_binary(&image.to_binary()).unwrap();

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

    assert!(type_line("").contains("LI T0 0015"));
    assert!(type_line("g 1:0\r").contains("Program output: *"));
    assert!(type_line("d 2:0\r").contains("D 2:0000  002A *"));
    type_line("i 1:0\r");
    assert!(type_line("w 0e 0f 21 0\r").contains("LI T0 0021"));
    assert!(type_line("g\r").contains("Program output: B"));
    assert!(type_line("d 2:0\r").contains("D 2:0000  0042 B"));
    assert!(type_line("w abcd\r").contains("D 2:0000  ABCD"));
    assert!(type_line("w 10000\r").contains("Syntax?"));
    type_line("i 1:0\r");
    assert!(type_line("w 0e ff\r").contains("Syntax?"));
    assert!(type_line("i ffff:0\r").contains("Offset 0000-0FFF."));
    assert!(type_line("i\r").contains("LI T0 0021"));
    assert!(type_line("\r").contains("ADD T1 T0 T0"));
    assert!(type_line("i 1:ffx\x08f\r").contains("I 1:0FFF"));
    assert!(type_line("n\r").contains("Offset 0000-0FFF."));
    let help = type_line("?\r");
    assert!(help.contains("Call code (RET returns)"));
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
