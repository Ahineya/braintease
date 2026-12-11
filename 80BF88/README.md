# 80BF88

80BF88 is a research project to build an Intel 8088 in Brainfuck and use it to boot an IBM Personal Computer (model 5150). The first system target is an unmodified IBM PC DOS 1.00 diskette answering `DIR` after a cold boot through IBM’s original BIOS. The second is the IBM PC edition of CP/M-86 1.00, booted by changing the disk in the same machine. This document records the design before implementation.

The name puts BF inside 8088. Its color is `#80BF88`, RGB(128, 191, 136). Written one and two-thirds times, it is also an instruction for the machine itself:

```asm
80 BF 88 80 BF    CMP BYTE PTR [BX+8088h], 0BFh
```

The first `80` selects the byte-immediate instruction group. The first `BF` selects CMP and a BX-relative address with a 16-bit displacement. The next two bytes encode `8088h` little-endian. The final `BF` is the immediate operand. A disassembler can print the displacement as `-7F78h` because effective offsets wrap at 16 bits. The instruction reads one byte from DS, sets the arithmetic flags as for subtraction, and leaves that byte alone.

## Replay the starting point

At the baseline revision, [8088.bfm](8088.bfm) is the original Ripple CPU with FizzBuzz embedded. From the Braintease root, run:

```sh
bash 80BF88/check-baseline.sh
```

The check retrieves the ancestor from Git, compares both BFM files and their expansions, then runs both images on a 65,536-cell wrapping tape and compares their output to [the expected ten lines](fixtures/fizzbuzz.txt). It needs Git and the project’s [bfm expander](../src/bf-macro-expander) and [bf interpreter](../src/rust-bf) on PATH. Replay this check at the baseline revision after development moves on.

The two downloaded manuals are in `references/manuals/`. The hardware fixture is [SingleStepTests V2 opcode 40h](references/SingleStepTests/v2/40.json.gz), with its [upstream license](references/SingleStepTests/LICENSE). The manuals stay local to keep the Git history small. For a fresh checkout, copy the research pack’s `manuals/` directory into `references/`. To verify the manuals and fixture, run `(cd 80BF88/references && shasum -a 256 -c SHA256SUMS)` from the Braintease root.

## Who executes what

The inspectable CPU source is `8088.bfm`, written in BALLS like Ripple’s original `cpu.bfm`, with named macros, lane definitions and `// MARK:` sections. A reader should be able to follow an instruction from fetch through writeback in BFM. At build time the macro expander produces the BF image that executes previously unseen 8088 machine code. The project inherits Ripple’s wrapping 16-bit BF cells. Guest bus data is eight bits wide.

| Brainfuck CPU | Host motherboard |
| --- | --- |
| Registers and FLAGS, opcode and prefix decoding, ModR/M, effective address calculation, ALU, stack and control flow | Physical address decoding, RAM, ROM and display memory |
| The execution unit and bus interface unit, including segment-plus-offset calculation, 20-bit physical wrap, byte transfers, four-byte instruction queue, and queue flush/refill decisions | Respond to memory and I/O cycles, supply device status, wait states and interrupt inputs |
| Interrupt recognition, acknowledge cycles, vector lookup, stack pushes, handler entry and return, interruptible string operations | PIC arbitration, timer, keyboard/PPI, MDA, floppy controller and DMA |

A BIOS call executes the BIOS bytes. A `REP MOVSB` executes on the BF CPU. A floppy DMA transfer moves bytes through the host’s DMA controller. These three cases make the ownership rule easy to audit.

### How the motherboard answers the CPU

Ripple’s original `cpu.bfm` expands to zero BF input instructions. LOAD copies a cell from the RAM lane. A store to the mapped output address can execute `.`. The later RBF host makes device boundaries explicit with annotations such as `?` and `!`. Its runner rejects an executable comma. The Riplix shell reads keyboard status and consumes a queued byte when one is available. [Original CPU](../src/experiments/cpu.bfm) · [Ripple host contract](../src/ripple-asm/BF_HOST.md) · [RBF runner](../rbf/src/runner.rs) · [Shell input driver](../ports/fuzix/rbf/devices.c)

The proposed 80BF88 bus follows that device model. BF puts the bus operation, physical address and any outgoing data in designated tape cells. At a bus hook the host samples those cells and drives the reply cells with data and pin levels for that instant of guest time. For example, during a fetch at physical `FFFF0h` the motherboard supplies a ROM byte. If READY is low at the CPU’s sampling point, the BF bus interface executes the appropriate wait state and samples again. The marker, cell layout and scheduling granularity remain open.

A keystroke enters the keyboard device asynchronously. Until then the motherboard continues to supply its current state, and the CPU, timer and interrupt controller can keep running. Guest firmware may choose to wait for a key. Human input never needs to complete a host bus callback.

An earlier proposal used `.` to serialize a request and `,` to receive a byte from a scripted motherboard. The responder would supply even the first ROM byte. This is possible as a transport experiment, but the proposed CPU has no dependency on BF stream input. For parity, run the same expanded image on a literal interpreter with a bus-hook adapter and on the optimizing BF engine with the same deterministic motherboard. Compare bus events and CPU state. The JIT may optimize generic BF patterns. All x86 decoding and CPU state transitions belong to the BFM implementation.

## BALLS and the tape

Start `8088.bfm` as a byte-for-byte copy of `c2269480:src/experiments/cpu.bfm`, including its FizzBuzz program and `// MARK:` comments. Record the source revision in the copy commit. Strip down the copy in the next commit so the original listing and the first shell can each be checked out and run.

Keep the lane macros inline while building the first instructions. In `@lane(n, body)`, the wrapper removes the lane offset on exit. If the body moved two rows, the pointer exits at the base of the new row. Revisit a shared `lanes.bfm` once both CPUs show which helpers have the same pointer, value and scratch-cell contracts. If extraction proves worthwhile, give it a separate commit and verify that both expanded BF command streams are preserved.

The historical macros already passed a scratch probe at strides 4, 8 and 12. The final 8088 stride is open. Keep CPU working state local on the tape. Ripple’s fixed four-word instructions, fast-lane instruction trail and PC/PCB banks stay with Ripple. The 8088 fetches a variable-length instruction stream from shared physical memory. A write can change RAM while an older fetched byte remains in the queue. [Original CPU](../src/experiments/cpu.bfm) · [Linker CPU macros](../src/ripple-asm/src/cpu_footer.bfm) · [Brainfuck CPU history](../docs/brainfuck-cpu/history.md)

## Disk, time and speed

On Ripple II, rOS reads a buffer one byte at a time. Each byte selects a block and word address, then reads the word. A 512-byte aligned read performs 1,536 storage MMIO operations. Later Riplix submits a bulk transfer into guest memory. On the 5150, the original BIOS already programs a diskette controller and 8237 DMA channel 2. That is our bulk path. [rOS disk reader](../ripple-ii/ros/disk.c) · [Storage primitives](../runtime/mmio.c) · [Ripple bulk I/O](../docs/arch/bulk-io.md)

Give CPU fetches, CPU stores and DMA a coherent physical memory map. The host may cache or mmap the disk image and batch copying when intermediate effects are unobservable. Preserve controller command/result phases, DMA page and address/count semantics, terminal count, and IRQ6. Timing-sensitive execution must expose transfer progress and bus ownership at the point the guest could observe them. Use disposable media for write tests.

Drive the PIT, DMA and floppy from simulated time. Report guest clock cycles per wall second, retired guest instructions, BF dispatches, bus transactions and elapsed time to prompt. Compare the literal interpreter for correctness and the optimized interpreter and JIT for throughput. Historical-speed execution at about 4.77 MHz is a measurement goal. A slower machine can still execute the right bus events on the right guest clocks. [BF engine measurements](../docs/arch/bf-cpu-performance.md)

## Verification

Use the hardware-generated 8088 V2 vectors for initial and final CPU state, memory deltas, queue state and per-cycle bus observations. Follow the suite’s conventions for flags, sparse final states and trace boundaries. Add directed cases for arithmetic boundaries, self-modifying code, interrupt entry and return, DMA and wait states. The corpus assumes writable RAM throughout 1 MiB and does not exercise wait states or the interrupt and trap flags.

Use MartyPC as an independent implementation for a whole-machine comparison with the same ROM revision, RAM configuration, display, floppy image and scripted inputs. Compare checkpoints and trace the first divergence. MartyPC also participated in generating the hardware corpus. Mikuseum’s existing Bochs boot-sector harness supplies a complementary end-to-end test that prints a banner and echoes a keystroke through the BIOS. Its ISA 486 recipes are suitable for that behavioral check. Use an 8088 reference for instruction queue and bus timing.

## Milestones for discussion

Give each meaningful step a focused commit with a way to reproduce its observable result. Pavlo and the archivist agent will use that history to build the explorer later.

| Stage | What would count |
| --- | --- |
| Ripple baseline | Confirm that the copy and its ancestor expand identically and run the same FizzBuzz program. |
| Reusable shell | Run a small diagnostic through the stripped-down loop. Check the value transferred between lanes, the final pointer position and the stopped state. |
| First bus cycle | Reset the CPU and observe a fetch at physical `FFFF0h`. Change the ROM byte at that address and verify that the CPU receives the new value. |
| First silicon comparison | Fetch and execute `40h` (`INC AX`) on both BF engines. Match the hardware fixture and explicit overflow/wrap cases with carry clear and set. Report architectural parity and queue/bus parity separately. |
| The machine earns its name | Execute `80 BF 88 80 BF` from guest memory. Observe the correct operand read, flags, next IP and absence of a write. Vary BX and DS to exercise offset wrapping and physical address wrap. |
| First historical code | Run the opening of the unmodified PC DOS 1.00 boot sector from `0000:7C00`. Reach its first `INT 13h` handler with the expected vector and stack frame. This is a controlled entry point before full POST. |
| First cold sector | Start the April 24, 1981 IBM BIOS at `FFFF:0000`, pass the required POST steps, observe floppy DMA delivering sector one to physical `07C00h`, then observe the BF CPU fetch its first opcode there. |
| First usable PC | Boot PC DOS 1.00 and type `DIR`. Read back a file written to a disposable disk. Swap media, cold-boot the IBM PC edition of CP/M-86 1.00, and obtain its directory on the same CPU and board implementation. |

Instruction coverage grows throughout these stages. Keep a wider opcode/flag/queue/bus conformance report alongside the boot results. A successful DOS boot exercises only the paths DOS and its firmware take.

## Sources and fixtures

- [Intel, The 8086 Family User’s Manual, October 1979](https://bitsavers.trailing-edge.com/components/intel/8086/9800722-03_The_8086_Family_Users_Manual_Oct79.pdf) and [Intel 8088 datasheet](https://datasheets.chipdb.org/Intel/x86/808x/datashts/8088/231456-006.pdf)
- [IBM Personal Computer Technical Reference, August 1981, including the BIOS listing](https://www.minuszerodegrees.net/manuals/IBM/IBM_5150_Technical_Reference_6025005_AUG81.pdf)
- [SingleStepTests/8088 V2](https://github.com/SingleStepTests/8088) and [MartyPC](https://github.com/dbalsom/martypc)
- [PC DOS 1.00 boot-sector disassembly](https://www.pcjs.org/software/pcx86/sys/dos/ibm/1.00/debugger/) and [IBM PC CP/M-86 1.00 boot transcript](https://www.pcjs.org/software/pcx86/sys/cpm/1.00/)
- [Research pack with both primary manuals and the INC AX fixture](https://chatgpt.com/library?file_id=libfile_fde3_f-c95a373fe5e08191bbd306705121388e_090ea6eff7308191a7bb35d51b75774b&account_id=personal)
