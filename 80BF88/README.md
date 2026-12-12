# 80BF88

80BF88 is a research project to build an Intel 8088 in Brainfuck and use it to boot an IBM Personal Computer (model 5150). The first system target is an unmodified IBM PC DOS 1.00 diskette answering `DIR` after a cold boot through IBM’s original BIOS. The second is the IBM PC edition of CP/M-86 1.00, booted by changing the disk in the same machine. The current core cold-boots unmodified IBM PC DOS 1.00 to the `A>` prompt on a 32 KiB monochrome IBM 5150 configuration and runs `DIR` from keyboard input. The earlier 16 KiB POST and preloaded boot-sector replays remain available.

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

The check retrieves the ancestor from Git, compares both BFM files and their expansions, then runs both images on a 65,536-cell wrapping tape and compares their output to [the expected ten lines](fixtures/fizzbuzz.txt). It needs Git and the project’s [bfm expander](../src/bf-macro-expander) and [bf interpreter](../src/rust-bf) on PATH. Both BFM inputs come from pinned commits, so the check also works after the core changes.

The two downloaded manuals are in `references/manuals/`. The hardware fixture is [SingleStepTests V2 opcode 40h](references/SingleStepTests/v2/40.json.gz), with its [upstream license](references/SingleStepTests/LICENSE). The manuals stay local to keep the Git history small. For a fresh checkout, copy the research pack’s `manuals/` directory into `references/`. To verify the manuals and fixture, run `(cd 80BF88/references && shasum -a 256 -c SHA256SUMS)` from the Braintease root.

## Replay the first 8088 instructions

From the Braintease root, run the hardware checker with `bfm`, `gzip`, Python 3 and Cargo on PATH. The check builds the plain `bf` CLI from this checkout.

```sh
bash 80BF88/check-inc.sh
```

The hardware checker loads the captured CPU state into [step.bfm](step.bfm) and the captured bytes into motherboard memory. It compares the modeled registers and FLAGS with all 10,000
INC captures and the 151 unprefixed `80 BF` CMP captures on the optimizing
engine. The character-by-character oracle covers prefetched and low-address
INC captures, and directed CMP cases. The CMP checks cover the name bytes,
operand preservation, 16-bit effective-offset wrap, 20-bit physical wrap,
and instruction bytes crossing the IP boundary or coming from both the queue
and RAM. A directed `80 BE` case also checks BP-relative addressing through SS.

Guest RAM occupies a linear 1 MiB array on the motherboard.
The hardware register replays select `SNAPSHOT_TIMING` for nominal instruction
clocks and the supplied queue bytes. The timing replay runs the live BIU and compares its queue and bus cycles with the same silicon captures.

## 8088 instruction coverage

The CPU decodes the original 8088 integer instruction set in Brainfuck.
[operands.bfm](operands.bfm) implements the register, immediate and memory forms
of the ALU, rotates, shifts, indirect calls and jumps, and repeated string
instructions. [muldiv.bfm](muldiv.bfm) handles signed and unsigned byte and
word products, quotients and type 0 interrupts. Word I/O uses two byte
transfers. HLT waits for an enabled interrupt. The modeled PC has no 8087,
so WAIT sees TEST ready and ESC performs the CPU side of the instruction.

The quick checker replays 5,169 hardware captures in addition to the original
INC and CMP suites. It includes 16 from each of 323 opcode groups and the
radix-zero AAM case. It checks registers, defined flags, final RAM and the
addresses, data and order of memory and port transfers. The captures include prefixed
and undocumented encodings. Directed checks cover HLT wakeup, a single-step
trap during REP, POP CS, LOCK, WAIT and word I/O across port FFFFh.
The model retains status 2 for unimplemented reserved encodings, including
FE /2. The architectural checker starts from the supplied queue and checks
instruction effects. The BIU regression fixture compares the final queue and
observed bus clocks against 656 captures. It includes a full and an empty
queue from every opcode group, plus ten regressions covering address aliasing,
queue refill, REP and arithmetic branches.
Directed system tests also exercise DMA ownership and interrupt delivery. During an interrupted
repeat the original chip saves the IP of the last prefix. With multiple prefixes,
the order can therefore change what IRET resumes. [Intel 8086 Family User’s Manual, string instructions](https://bitsavers.trailing-edge.com/components/intel/8086/9800722-03_The_8086_Family_Users_Manual_Oct79.pdf#page=65)

The full replay runs all 3,007,000 captures. It verifies the compressed inputs
and flag metadata against the Git tree of the pinned upstream revision. Run it
with Python 3.9+ and Cargo. It builds the checker and the macro expander from
this checkout and reuses their release builds. The source argument
defaults to `build/80bf88/corpus/v2`. Use `--jobs N` to select the number
of opcode groups to run concurrently.

```sh
python3 80BF88/check-corpus.py /path/to/8088/v2
```

The architectural replay checks instruction effects and ordered data transfers.
It applies upstream's undefined flag masks. For a variable shift or rotate it
also checks all flags when CL is zero and omits OF when the count exceeds one.

### Compare the live BIU with the hardware captures

```sh
python3 80BF88/check-corpus.py --timing
python3 80BF88/check-corpus.py --timing --jit
python3 80BF88/check-corpus.py --timing --group 74 --group D3.6
```

With `--jit`, each group reuses a native BF executor across its independently
initialized machines. The report counts matches for the byte-for-byte final queue, elapsed clocks,
bus trace, and both queue and bus together. Each failing group prints up to two
capture indices with actual and expected results. The command exits nonzero
when a capture differs.

Clock zero is the first QS opcode indication. A capture with a prefilled queue
starts idle. In the other captures the first opcode has just left the queue
and the following code read is already at T2. The probe runs the live BF
scheduler through the dequeue of the following instruction's first byte,
then inspects the queue and compares registers at the retired IP. The test
rig supplies instruction bytes followed by NOPs to code reads, even if an
operand read at the same address returns a different byte. The live PC
continues to serve both from shared memory. [V2 capture conventions](https://github.com/SingleStepTests/8088/tree/8c57917bdb99550f4e3a1f90cef0d0f499f6aaf9#prefetched-tests)

The probe observes the clock, type and address of each BF-issued T1 and checks
the corresponding motherboard transfer at the end of T3. Transfer starts and
the final clock determine T1–T4, idle states, ALE, bus status, and the 8288
memory and I/O strobes on these no-wait-state captures. The projector checks
that representation against every captured clock. The comparison covers
addresses while ALE is asserted. Intermediate QS indications, segment status
and multiplexed pin levels outside the address window have separate semantics
and are outside this check. The Rust observer supplies external bus data and
compares results. All scheduling runs in Brainfuck.

All 3,007,000 pinned V2 captures across 323 opcode groups match the final
queue, elapsed clock count and complete checked bus trace. The architectural
replay also matches all 3,007,000 captures.

The sequence matters even when the register results already agree. On a far
CALL the BIU fetches the first target byte before writing the return IP to
the stack. REP comparisons have different exits for a changed comparison
result and an exhausted count. MUL and DIV overlap prefetch with EU work
whose duration depends on the operand bits, including paths that fault
before or after the division loop. [8088 microcode disassembly](https://www.reenigne.org/blog/8086-microcode-disassembled/)

To regenerate the compact MIT-licensed fixture from the pinned upstream checkout:

```sh
python3 80BF88/fixtures/sample-isa.py /path/to/8088/v2 \
    80BF88/references/SingleStepTests/v2/isa-sample.json.gz
python3 80BF88/fixtures/sample-isa.py --biu /path/to/8088/v2 \
    80BF88/references/SingleStepTests/v2/biu-sample.json.gz
```

The data and flag masks come from [SingleStepTests/8088 revision 8c57917](https://github.com/SingleStepTests/8088/tree/8c57917bdb99550f4e3a1f90cef0d0f499f6aaf9/v2).

## Replay the PC DOS bootstrap through INT 13h

The same check runs a small relocated bootstrap on a literal interpreter and
the optimizing engine. For the original sector, supply a PC DOS 1.00 disk
image or its first 512 bytes:

```sh
bash 80BF88/check-inc.sh /path/to/PCDOS100.img
```

The historical replay loads the first sector verbatim at `0000:7C00`.
It seeds vector `13h` with the IBM 5150 diskette entry `F000:EC59`.
[run.bfm](run.bfm) executes consecutive instructions in Brainfuck with an
instruction budget. The check observes the state just before `INT 13h`
and after fourteen instructions. At handler entry, `SS:SP` is `0000:7BFA`.
The three stack words from there are `7C4D`, `0000`, and `F296`.
The CPU obtains the handler address from the interrupt vector table and clears
IF and TF. The replay ends before the first handler instruction.

This slice implements `JMP rel8`, `CLI`, `STI`, `INT imm8`, and the
register and memory `MOV` forms used by the bootstrap. Taken control transfers
clear queued bytes. The original image is supplied at replay time.

The first sector reconstructed from the [published original hex
dump](https://www.pagetable.com/58) has SHA-256
`3f242c92617e63617c5e3fb6705b91b269dad13b6e8734c0ea4027bef2ecf09c`.
The diskette vector is documented in the
[August 1981 IBM Technical Reference](https://ozgurkazancci.com/ibm/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=170).

## Replay the April 1981 IBM 5150 CPU POST

Supply the 8 KiB U33 ROM (IBM part 5700051) to run the original power-on
CPU self-test:

```sh
bash 80BF88/check-inc.sh --bios /path/to/5700051.bin
```

The loader places the ROM bytes at physical `FE000h`. Brainfuck applies reset,
fetches the first instruction at `FFFF:0000`, and follows the far jump to
`F000:E05B`. The replay checks the end of the flags test at `F000:E08A`, the
all-ones register pattern at `F000:E0A4`, and the all-zeroes result at
`F000:E0B0` after 57 instructions. A separate pass continues into device setup.

The CPU path adds far immediate jumps, single-flag short branches,
`SAHF` and `LAHF`, register-direct word and segment moves, and the shifts
and logical instructions used by this ROM slice. Directed tests run the
far jump, both outcomes of short branches, and byte shifts on both BF engines.

The ROM used for this replay has SHA-256
`a259306c47b43e14ef6378d7bdeff67331a2519d363bc36b3f354bc91a6874c8`.
The hardware listing and the matching ROM entry are available in the
[August 1981 IBM Technical Reference](https://www.minuszerodegrees.net/manuals/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=198)
and the [MAME IBM PC machine definition](https://github.com/mamedev/mame/blob/master/src/mame/pc/ibmpc.cpp).

## Replay the first motherboard port writes

The same `--bios` check runs through instruction 75 using [run-io.bfm](run-io.bfm).
The BIOS sends these byte writes in order and then jumps to the ROM checksum
routine at `F000:E20B`. [IBM BIOS listing](https://ps2.infania.net/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=199)

| Port | Byte |
| --- | --- |
| `00A0h` | `00h` |
| `0083h` | `00h` |
| `0063h` | `99h` |
| `0061h` | `FCh` |
| `03D8h` | `00h` |
| `03B8h` | `01h` |

Brainfuck decodes `OUT imm8,AL` and `OUT DX,AL` and places the port's low byte,
its high byte, and the data byte in tape cells 18 through 20. [run.bfm](run.bfm)
stops at the pending write with status 3. The live image sends the port number
and value to the motherboard through BF output, reads the reply, and retires
the instruction.

## Replay the U33 ROM checksum

The same `--bios` check runs past the port writes and through the checksum in
the original April 1981 ROM. The BIOS scans its 8,192 bytes from `CS:E000h`
through `CS:FFFFh` and adds each byte into AL with memory reads.
The `CS:` prefix applies to the memory operand in the following instruction.
[IBM ROS checksum listing](https://bitsavers.trailing-edge.com/pdf/ibm/pc/pc/6025008_PC_Technical_Reference_Aug81.pdf#page=199)

After the sum reaches zero, the BIOS executes `RET` using the word at
`F000:E016` on its ROM-backed stack. The checksum error branch falls through.
The replay ends at `F000:E0DA` after **24,656 instructions**, with
`AL=00h`, `CX=0000h`, and `SP=E018h`. The port adapter observes the same
six writes as before. The first timer test begins after this checkpoint.

The literal interpreter and optimized engine also run a relocated
three-byte version with both zero and nonzero sums. Those checks cover
segment selection, addition flags, loop termination, and the return address
from guest memory.

## Replay the channel 1 timer test

The same `--bios` replay resumes from the verified checksum checkpoint. The
BIOS disables DMA, configures 8253 channel 1 for binary mode 2 with low-byte
access, and polls its latched count. The OR loop reaches `FFh`, the AND loop
reaches zero, and the BIOS programs the refresh count `12h`. The replay checks this state
at the pending DMA master-clear write to port `0Dh` with `CS:IP=F000:E119`,
then services the write and resumes the same machine.
[IBM POST listing](https://www.minuszerodegrees.net/manuals/IBM/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=199)

Brainfuck prepares both immediate and DX port reads. The bounded CPU runner
stops at a pending `IN` with status 4. The live image sends the port number
and consumes the returned byte with a BF input instruction before updating AL.

The [channel 1 model](pit.rs) implements the mode 2 countdown, low-byte
latching, and deferred reload. Device requests carry the CPU clock. The
32-bit clock continues through the onboard RAM clear. Four
CPU clocks make one timer tick. This replay uses the timing of the supported
timer-test instruction forms. The full-system boot also accounts for code fetch and DMA stalls.
[Intel 8253 data sheet](https://datasheet.lcsc.com/datasheet/pdf/8183a3872317c3c0684882d5099c342c.pdf#page=7)

## Replay the 8237A DMA register test

After the timer checkpoint, the same `--bios` replay resumes the Brainfuck
machine with its timer state intact. The [8237A model](dma.rs) holds each
channel's base and current address and count words. Its shared first/last
flip-flop selects the low or high byte for each register access. The model
also handles the master clear, byte-pointer clear, command, mode, and
single-channel mask writes used by the replay. [Intel 8237A data sheet](https://pdos.csail.mit.edu/6.1810/2018/readings/hardware/8237A.pdf#page=9)

The April 1981 ROM writes and reads back `FFFFh` in all eight channel
address/count registers. After the last `INC DX`, ZF is clear. `NOT AL`
preserves it, so the following `JZ` falls through after one pattern pass.
The BIOS programs channel 0 for auto-initialized refresh, unmasks it, and
reaches `F000:E158`. The check verifies the port trace and the controller's
resulting register state. DMA bus transfers and memory refresh are still open.
[IBM DMA test listing](https://www.minuszerodegrees.net/manuals/IBM/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=200) · [Intel 8086/8088 instruction reference](https://www.inf.pucrs.br/~calazans/undergrad/orgcomp_EC/mat_microproc/intel-8086_family_Users_Manual.pdf#page=53)

## Replay the onboard RAM clear

The same `--bios` replay continues from `F000:E158`. The BIOS reads both
motherboard switch banks through the [8255A switch ports](ppi.rs), using
its earlier PPI configuration writes. The check uses SW1 `31h` for a 16 KiB
system board with an MDA and one diskette drive, and an SW2 expansion-memory
nibble of zero. The BIOS calculates the onboard size, clears it with a
`STOSB`/`LOOP` loop, and skips the expansion clear to reach `F000:E199`
before initializing the 8259A. [IBM 8255A switch map](https://mail.minuszerodegrees.net/manuals/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=43) · [IBM POST listing](https://ps2.infania.net/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=200)

The check seeds every onboard RAM byte with a nonzero value. It verifies
that the BIOS reads the seeded word at `0040:0072` and that Brainfuck clears
physical addresses `00000h` through `03FFFh` while preserving a guard byte at
`04000h` and the ROM. Each `STOSB` writes to RAM through the CPU's normal
segmented store path. The PPI model currently supplies the switch inputs
used by POST.

## Replay 8259A setup and the start of keyboard reset

Continuing from `F000:E199`, the ROM sends ICW1 `13h`, ICW2 `08h` and ICW4
`09h` to the [8259A](pic.rs), selecting one edge-triggered controller with
8086 vectors `08h`–`0Fh`. It restores the BDA reset word in RAM. The seeded
word `DEADh` takes the cold-start path, where the BIOS puts `F000:E2B6` in
vector `09h` and calls its keyboard reset routine. The checker verifies
both writes and the `CALL` return address on the guest stack.
[IBM POST listing](https://bitsavers.trailing-edge.com/pdf/ibm/pc/pc/6025008_PC_Technical_Reference_Aug81.pdf#page=198)

The BIOS drives the keyboard reset lines through port `61h`, including the
`2956h`-iteration reset delay, and writes mask `FDh` to port `21h` to leave
only IRQ1 unmasked. The replay checks the port sequence, the delay in
nominal clocks and the mask register before the next instruction, `STI`
at `F000:E69D`.
[Intel 8259A initialization](https://www.bitsavers.org/components/intel/_dataBooks/1979_Intel_Peripheral_Design_Handbook.pdf#page=101)

## Replay the keyboard reset reply through IRQ1

After the BIOS releases the keyboard clock, the [PPI and keyboard model](ppi.rs)
uses a fixed self-test delay of 95,454 guest clocks. The `AAh` reply enters
the port `60h` latch and raises IRQ1. The [8259A](pic.rs) latches the edge,
applies its interrupt mask and fixed priority, and supplies vector `09h` on
the second interrupt acknowledge. The fixture models the completed keyboard
byte and its latch at the motherboard boundary.
[IBM keyboard interface](https://ps2.infania.net/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=34) · [Intel 8259A interrupt sequence](https://bitsavers.trailing-edge.com/components/intel/_dataBooks/1979_Intel_Peripheral_Design_Handbook.pdf#page=98)

The [device runner](run-io.bfm) optionally samples INTR at instruction
boundaries with request 5. Brainfuck checks IF and the one-instruction
interrupt inhibit before sampling the pin. It issues requests 6 and 7 for
the two INTA cycles, then saves FLAGS, CS and IP on
its stack and fetches the handler from the interrupt vector table.
[Intel 8086 and 8088 interrupt handling](https://bitsavers.trailing-edge.com/components/intel/8086/9800722-03_The_8086_Family_Users_Manual_Oct79.pdf#page=47)

The original POST handler masks the PIC, sends EOI and executes `IRET`. The
reset routine then reads `AAh`, clears the keyboard latch through port `61h`
and returns to `F000:E1D1` with `BL=AAh`. The checker verifies the port and
acknowledge sequence, the IRQ frame in RAM, and the restored stack.

## Replay the onboard RAM pattern test

From `F000:E1D1`, the ROM compares the keyboard reply against the
manufacturing-test code, selects the normal cold-start path, and enters its
storage test at `F000:E01A`. `REP STOSB` fills the 16 KiB bank with `FFh`.
The BIOS then alternates backward and forward passes, using `LODSB` to verify
one byte and `STOSB` to write the next pattern. In order, it verifies `FFh`,
`55h`, `AAh`, `01h`, and `00h`. [IBM storage-test listing](https://ps2.infania.net/IBM_5150_Technical_Reference_6025005_AUG81.pdf#page=197) · [Intel string instructions](https://bitsavers.trailing-edge.com/components/intel/8086/9800722-03_The_8086_Family_Users_Manual_Oct79.pdf#page=65)

The `--bios` check observes the full bank at the start of each verification
pass, counts 81,920 reads from the 8255A parity-status port, and checks the
RAM boundary byte and ROM. The PPI supplies inactive parity-error pins for
this replay. The last pass leaves the bank zeroed. The ROM returns through
its dummy stack and takes the success branch to `F000:E1F2`.

To time one pass on the release runner, run these commands from the repository root
with the April 1981 BIOS in the launcher's media directory.

```sh
scripts/run-80bf88.sh --no-jit --build-only
build/80bf88/cargo/release/bf8088-check --bench-ram-pass \
    build/80bf88/run-io.bf build/80bf88/media/5700051.bin
```

The benchmark starts at `F000:E030` with the first bank filled with `FFh`.
It times the ROM through the last `LOOP` at `F000:E045`, including all
16,384 parity-port reads. After timing it checks the exit at `F000:E047`,
the index registers, the full bank of `55h` bytes, the guard byte and the BIOS
ROM. Build time, BF parsing and tape initialization are outside the timed pass.

## Replay the PIC mask and system timer tests

From `F000:E1F2`, the BIOS installs the NMI and Print Screen vectors, writes
and reads back PIC masks `00h` and `FFh`, and sets all eight hardware IRQ
vectors to its temporary handler. It enables CPU interrupts with all PIC
inputs masked and sees no IRQ during two complete 65,536-iteration waits.
The checker verifies the vector words in RAM and observes the branch to
`F000:E285`. [IBM 8259 POST listing](https://bitsavers.trailing-edge.com/pdf/ibm/pc/pc/6025008_PC_Technical_Reference_Aug81.pdf#page=199)

The ROM then programs [PIT channel 0](pit.rs) for binary mode 0. The model
loads the count on the next PIT tick, then raises OUT at terminal count.
The short count `16h` produces IRQ0, and the 8259A returns vector `08h`.
The ROM's temporary handler masks interrupts, sends EOI, and returns.
The longer count `FFh` stays quiet throughout the second wait. The checker
verifies both cases, the interrupt frame in RAM, and the final jump to
`F000:E2EC`. [IBM 8253 POST listing](https://bitsavers.trailing-edge.com/pdf/ibm/pc/pc/6025008_PC_Technical_Reference_Aug81.pdf#page=200) · [Intel 8253 mode 0](https://bitsavers.trailing-edge.com/components/intel/_dataBooks/1979_Intel_Peripheral_Design_Handbook.pdf#page=49)

## Install BIOS vectors and start the periodic timer

From `F000:E2EC`, the ROM copies the INT `10h`–`1Fh` vector table from its
own data through `REP MOVSW`. The test observes the pending mode 0 IRQ0
interrupting the copy and verifies that `IRET` resumes it. The BIOS then
programs PIT channel 0 for mode 3 with a divisor of 65,536 and resets the
keyboard again. Its `AAh` reply through IRQ1 takes the success branch to
`F000:E33B`. The checker compares the full vector table against ROM bytes.
[IBM POST listing](https://bitsavers.trailing-edge.com/pdf/ibm/pc/pc/6025008_PC_Technical_Reference_Aug81.pdf#page=201)

## Replay the Cassette BASIC and monochrome display tests

Supply the original four 8 KiB BASIC chips as one 32 KiB image in U29–U32
order to continue beyond the keyboard reset checkpoint:

```sh
bash 80BF88/check-inc.sh --bios /path/to/5700051.bin --basic /path/to/BASIC100.rom
```

The combined C1.00 image has SHA-1 `815b13c6da5cdc215200e504b80013666cbdef16`.
The BIOS computes and verifies all four module checksums in memory. It then
initializes the 6845 in monochrome mode, verifies the 4 KiB text buffer and
checks the horizontal and video status signals. The MDA model derives the
status from the programmed timing and reverse-video spaces read from the
same memory that the CPU writes. POST then records 16 KiB of conventional RAM
and reaches `F000:E4C7`. [Cassette BASIC C1.00](https://www.pcjs.org/machines/pcx86/ibm/5150/rom/basic/) · [IBM MDA registers](https://bitsavers.trailing-edge.com/pdf/ibm/pc/pc/6025008_PC_Technical_Reference_Aug81.pdf#page=58)

## Finish POST and reach the bootstrap

The `--bios` and `--basic` replay continues with the final keyboard reset
and the cassette wrap test. The motherboard connects PIT channel 2's square
wave to the PPI cassette input with the motor off. The BIOS measures the
transitions by latching and reading PIT channel 0. It then installs the
runtime IRQ vectors and uses its normal timer and diskette handlers.
[IBM cassette interface](https://bitsavers.trailing-edge.com/pdf/ibm/pc/pc/6025008_PC_Technical_Reference_Aug81.pdf#page=35)

The diskette controller model accepts reset, Specify, Sense Interrupt,
Recalibrate, and Seek. The BIOS starts the motor, recalibrates drive zero,
seeks to cylinders 1 and 34 through IRQ6, and shuts the motor off. It finds
the MDA parallel port, enables NMI, and generates the short success beep
through PIT channel 2. The checker stops at the bootstrap entry `F000:E6F2`.
[IBM BIOS listing](https://bitsavers.trailing-edge.com/pdf/ibm/pc/pc/6025008_PC_Technical_Reference_Aug81.pdf#page=204) · [NEC µPD765 command behavior](https://www.bitsavers.org/components/nec/_dataSheets/uPD765_Data_Sheet_Dec78.pdf#page=16)

## Run PC DOS interactively

From the repository root, run the launcher in a terminal with Cargo and Python 3
installed. Supply the April 1981 BIOS, combined Cassette BASIC C1.00 ROM and
raw 160 KiB PC DOS 1.00 floppy in this order.

```sh
scripts/run-80bf88.sh /path/to/5700051.bin /path/to/BASIC100.rom /path/to/PCDOS100.img
```

With the three files in `build/80bf88/media/` under the names shown above,
boot with the project defaults from the repository root.

```sh
scripts/run-80bf88.sh
```

The live machine and the scripted boot check use host RAM and the native
Brainfuck JIT on ARM64 and x86-64. Other architectures use the optimizing
interpreter. Select `--no-jit` to run that interpreter explicitly.

### Measure cold reset and DIR

```sh
scripts/run-80bf88.sh --jit --profile-boot
```

This runs the original 32 KiB POST from reset, enters the date through the
keyboard, waits for COMMAND.COM to display `A>`, types `DIR`, and waits for
the directory listing and the next prompt. Each prompt milestone requires
the text on the emulated screen and the BIOS back at its keyboard wait
with the queued input consumed. Supply the same optional three media paths
as for interactive boot. The profile reports image loading and parsing, then
initial JIT setup. Its phase timers include hot-region compilation and device
service.
The first two phases cover early POST and the rest of POST through the BIOS
bootstrap entry. The next two cover the bootstrap through the first prompt
and the complete command.

Each phase reports guest clocks, effective guest MHz, optimized BF dispatches,
the subset executed in native code, and the number of BF output bytes. The cumulative bus digest
mixes each outgoing byte with the guest clock at its output instruction. With
the same media and input, compare the counts and digests across runs to detect
changes in the bus requests, write data or their timing.

At `791bc00f` on an ARM64 Mac, these were the elapsed seconds with the same release
runner configuration, 32 KiB and PC DOS 1.00. Ranges show two cold runs
of each endpoint. The intermediate CPU-only column is one run on the
original runner. Tool builds, macro expansion and BF parsing precede the timers.

| Interval | Before (s) | BF CPU changes only (s) | BF CPU and runner (s) | Guest clocks |
|---|---:|---:|---:|---:|
| Cold reset to BIOS bootstrap | 109.8–148.6 | 85.4 | 68.3–69.9 | 38,344,057 |
| BIOS bootstrap to first `A>` | 35.3–48.9 | 26.9 | 20.6–21.3 | 12,019,202 |
| Cold reset to first `A>` | 145.1–197.5 | 112.3 | 89.5–90.5 | 50,363,259 |
| `DIR` to next `A>` | 36.4–45.3 | 29.8 | 23.8–28.0 | 11,694,807 |

The Brainfuck CPU stops word increments and decrements when the carry or
borrow clears. It computes the 20-bit code fetch address directly in the
BIU latch at T1 and drives those bits at the original sampling edge. The
runner batches up to 64 optimized BF operations between JIT decisions.
It also writes plain tape cells directly when there are no deferred runs or
cached scan results. All runs produced the same cumulative digest at each
milestone and ended at `15d5ef0e2c958802`.

In the baseline POST and DIR stack samples, `Jit::run` and `Machine::run`
accounted for 50% and 48% of the sampled leaf frames respectively.
In the updated POST and DIR samples, `Jit::run` accounted for 4–5%.
Executing optimized BF operations and their arithmetic updates accounted for
55% in both. The JIT now fuses adjacent arithmetic and cell transfers in
its fallback batches. The CPU image uses the standard eight BF commands.

The [layout experiment report](experiments/README.md) gives full-machine
timings and literal pointer counts for the BIOS and a held-out RAM and port
workload. It includes commands to export the access graph, fit a placement
and apply it to the live CPU and hardware timing probe.

### Earlier configurations

Before the BIU gained prefetch and DMA grants, the live JIT launcher on an
arm64 Mac reached the first `A>` in 14.0 seconds from a verified POST
checkpoint and 49.5 seconds from cold reset. These are single runs with
cached builds, measured from launcher invocation with immediate date entry.

In the initial host-RAM experiment, the host formed the physical address.
In a paired release-interpreter run on an arm64 Mac, cold reset to the first
`A>` took 256.4 seconds with tape RAM and 31.0 seconds with host RAM. Typing
`DIR` and waiting for the next prompt took 132.9 and 7.1 seconds respectively.
Both runs used the live terminal, the same boot media and immediate date entry.
Timing began on the cold-reset screen, after the build and BF parsing.
The shorter boot and command times are why we chose host RAM for the live machine.
In a separate pair of host-RAM runs on the same Mac, the JIT reached the
prompt in 29.3 seconds and the interpreter in 30.7 seconds. Both took about
seven seconds to run `DIR` and return to the prompt.

### Build cache

Set `BF88_BUILD` to use a different build directory. Cargo checks both
release binaries on launch.
During expansion, the launcher shows the active macro, call count, final byte
count and elapsed time. The image has a build stamp and an expansion log
(`expand.log`) under the build directory.
Later runs reuse the expanded CPU when the BFM sources and the macro
expander match. `--build-only` warms the cache without
requiring any boot media.

The JIT and interpreter share the expanded CPU for the selected memory
backend. Cargo caches their runners separately under `cargo-jit` and
`cargo` in the build directory.

### Starting after POST

At the DOS prompt, type `BASICA`, then enter `PRINT 2+2` at its `Ok`
prompt. The launcher can run the same keyboard and display check unattended.

```sh
scripts/run-80bf88.sh --check-basica
```

The launcher and `--check` default to `--skip-post`. On the first run, the
original BIOS executes from reset through POST. At the bootstrap entry
`F000:E6F2`, the runner verifies the installed memory size, diskette equipment
bit and BASIC checksums. It saves the BF execution position and tape, guest RAM,
and motherboard state, including the interrupt controllers, timer phase, display,
keyboard and diskette controller. Each subsequent boot restores this point,
mounts the selected diskette and executes the original BIOS disk bootstrap.
DOS loads from disk and asks for the date each time.

The cache under `$BF88_BUILD/post/` is keyed by the contents of the runner,
expanded CPU, BIOS, BASIC and diskette plus the selected execution options.
CPU and device changes can affect POST. If an input changes or the saved
file fails its checksum, the launcher runs POST again. To exercise the full
reset path explicitly, use either command.

```sh
scripts/run-80bf88.sh --cold-boot
scripts/run-80bf88.sh --check --cold-boot
```

On a successful cold boot with
the April 1981 BIOS and PC DOS 1.00, the monochrome display stays blank
apart from the cursor during POST. The BIOS signals success with one short
speaker beep. The motherboard models the speaker control signals, and the
terminal runs silently. DOS asks for the date, then prints its version banner and
`A>`. [IBM Guide to Operations, “Telling DOS the Date” and “The DOS Prompt”](https://www.minuszerodegrees.net/manuals/IBM_5150_Guide_to_Operations_6025000_AUG81.pdf#page=81)

The status line shows elapsed time, sampled CS:IP, guest
steps per second and millions of optimized Brainfuck dispatches per second.
The full display fits in 80 columns by 26 rows. At the DOS date prompt enter
`8-12-81` and press Enter. At `A>` type `dir` and press Enter. Your keys go
through the XT latch and IRQ1, and DOS echoes them into video memory. Press **Ctrl+]** to leave the emulator. The floppy is read-only.

## Test the PC DOS 1.00 boot

Supply the April 24, 1981 U33 BIOS, the combined 32 KiB Cassette BASIC ROMs,
and an original raw 160 KiB PC DOS 1.00 disk image. Use `scripts/run-80bf88.sh --check`
with the default media to replay the boot, date entry and directory listing,
or pass the three paths explicitly to the original check entry point.

```sh
bash 80BF88/check-boot.sh /path/to/5700051.bin /path/to/BASIC100.rom /path/to/PCDOS100.img
```

The boot replay uses 32 KiB onboard, a monochrome adapter and one single-sided
diskette drive. Pass `--cold-boot` before the three paths to include POST on
every run. Both paths execute the original bootstrap and diskette handlers. The controller paces READ DATA from
the mounted image, and 8237A channel 2 writes the bytes to guest memory before
the completion IRQ. The checker compares all 512 bytes at `0000:7C00`,
observes the first instruction branch to `0000:7C31`, then follows the DOS
loader through the directory reads and the 20-sector load to `0060:0000`
(`IBMBIO.COM`). It checks the loaded bytes against the disk image.

`IBMBIO.COM` installs DOS's BIOS interface and starts the `IBMDOS.COM`
kernel. DOS loads `COMMAND.COM` from disk. The check reads the date prompt
from monochrome VRAM and enters August 12, 1981 through the XT keyboard
latch and IRQ1. It then types `DIR`, checks the resulting listing for known
files, and verifies the return to `A>`. At the new prompt it types a second
`DIR`, verifies the echo, then presses Enter and checks the complete listing
and prompt again. Both checks read the same MDA video memory as the live console.

The PCjs archive's disk image has SHA-256
`29a4c5eb355b2bfb1dbbece96d91eabc5c1331c6299437d00dd8d862ac126eb2`.
The disk model covers read-only, single-sided 40-cylinder, 8-sector tracks
with 512-byte sectors. Disk writes are the next milestone.
[IBM PC DOS 1.00 disk archive](https://www.pcjs.org/software/pcx86/sys/dos/ibm/1.00/) ·
[Boot loader disassembly](https://www.pcjs.org/software/pcx86/sys/dos/ibm/1.00/debugger/)

## Who executes what

The inspectable CPU source is `8088.bfm`, written in BALLS like Ripple’s original `cpu.bfm`, with named macros, lane definitions and `// MARK:` sections. A reader should be able to follow an instruction from fetch through writeback in BFM. At build time the macro expander produces the BF image that executes previously unseen 8088 machine code. The project inherits Ripple’s wrapping 16-bit BF cells. Guest bus data is eight bits wide.

The live machine stores its CPU registers, flags, address lines and scratch state in 690
BF tape cells. The host backs the 20-bit physical address space with one
1 MiB byte array. The board switches configure 32 KiB of conventional RAM.
CPU instruction fetches, data accesses, diskette DMA and MDA video all see
the same bytes.

| Brainfuck CPU | Host motherboard |
| --- | --- |
| Decode, ALU, register and flag updates, stack and control flow | Load the BIOS and BASIC ROM images and serve physical memory |
| Select the segment and calculate the effective offset. The Bus Interface Unit (BIU) forms the 20-bit physical address and issues each byte transfer. | Receive the physical address as three bytes. Supply the addressed byte on a read or store the data byte on a write. |
| Issue port I/O, recognize and acknowledge interrupts, read vectors, push frames and execute handlers | Service ports, arbitrate PIC interrupts, advance the timer and run the keyboard/PPI, MDA, floppy controller and DMA |

A BIOS call executes the BIOS bytes. A `REP MOVSB` executes on the BF CPU. A floppy DMA transfer moves bytes through the host’s DMA controller. These three cases make the ownership rule easy to audit.

### Instruction time and bus ownership

The live Brainfuck BIU has a four-byte instruction queue. It can use four
free guest clocks to fetch one byte at `CS:(IP + queue length)`, with 16-bit
offset wrap. IP advances when the execution unit consumes a byte. A demand
fetch stalls an empty queue. The BIU latches the physical address at T1,
samples the code byte at the end of T3 and enqueues it at T4. A store after
sampling leaves the queued byte intact. A taken branch finishes an issued
bus cycle before discarding the sequential queue and fetching from its
target. POST checkpoints preserve the queue, sampled byte and bus phase.
[Brainfuck prefetch](prefetch.bfm) · [Intel 8088 datasheet, p. 14](https://datasheets.chipdb.org/Intel/x86/808x/datashts/8088/231456-006.pdf#page=14)

Instruction-byte consumption, displacement calculation and operand requests
can overlap prefetch. During T2 of a code fetch, the BIU checks whether
the in-flight byte reserves the fourth queue slot. In that case it defers
setting up another fetch. An EU request arriving during the restart can take
the address bus for an operand transfer. A write releases the EU at the end
of T3 while T4 still owns the bus. The V2 captures exercise a bus with READY
asserted throughout. [8088 bus and prefetch timing](https://martypc.blogspot.com/2024/02/the-complete-bus-logic-of-intel-8088.html)

During a floppy read the board signals an active DMA channel. The BIU offers
the bus independently of IF. At each grant the controller can transfer one due
byte using its page, address and count registers. A successful transfer costs
four guest clocks. The CPU keeps the bus between the two bytes of a word, the
two interrupt acknowledgements, and throughout a memory XCHG. The regression
checks the data with CPU loads before and after the first byte is due.
[Motherboard](late_post.rs) · [Floppy controller](fdc.rs) · [DMA controller](dma.rs)

### How the motherboard answers the CPU

The expanded live image uses the eight Brainfuck commands. It powers on from
a zeroed tape at `FFFF:0000` and expects wrapping 16-bit cells with binary
byte I/O. Standard output (`.`) carries bus requests and standard input
(`,`) carries motherboard replies. In the launcher, the motherboard renders
MDA memory and puts terminal keystrokes into the keyboard device.

For each memory cycle the Brainfuck BIU forms
`((segment << 4) + offset) & 0xFFFFF` and serializes the result. For a
word access it increments the 16-bit offset and computes a second address.
The board decodes each request from its bytes alone. [CPU bus macros](bus.bfm) · [Board protocol decoder](bus.rs)

| Tag (decimal) | Request bytes following tag | Reply bytes in order |
| --- | --- | --- |
| 0, read memory | Physical address, three bytes most significant first | Memory byte |
| 1, write memory | Physical address, then data byte | None |
| 3, write port | Clock, port, data byte | DMA active, zero |
| 4, read port | Clock, port | DMA active, port byte |
| 5, sample INTR | Clock | DMA active, INTR level |
| 6, first INTA | Clock | DMA active, zero |
| 7, second INTA | Clock | DMA active, interrupt vector |
| 8, grant DMA | Clock | DMA active, transfer completed |

The clock is four bytes and the port is two bytes, both little-endian.
Signal levels are 0 or 1. The CPU samples both reply bytes on every device
request. The motherboard keeps partial requests and pending replies across
dispatch-budget boundaries and POST checkpoints.

The hardware check also launches the ordinary `bf` CLI on the **same live
image**, starting with a zero tape. A small reset ROM stores and reloads a
byte and writes it to a port. The fixture supplies the motherboard's bytes
on stdin and compares the complete stream on stdout. [Byte-stream regression](fixtures/check-byte-bus.py)

The former on-tape RAM implementation and standalone examples are preserved in commit `38b7a596`. For example, use `git show 38b7a596:80BF88/fixtures/ram-roundtrip.bfm` to read the original demonstration.

A keystroke enters the keyboard device asynchronously. Until then the
motherboard continues to supply its current state, and the CPU, timer and
interrupt controller can keep running. Guest firmware may choose to wait for a key.

## BALLS and the tape

Start `8088.bfm` as a byte-for-byte copy of `c2269480:src/experiments/cpu.bfm`, including its FizzBuzz program and `// MARK:` comments. Record the source revision in the copy commit. Strip down the copy in the next commit so the original listing and the first shell can each be checked out and run.

Keep the lane macros inline while building the first instructions. In `@lane(n, body)`, the wrapper removes the lane offset on exit. If the body moved two rows, the pointer exits at the base of the new row. Revisit a shared `lanes.bfm` once both CPUs show which helpers have the same pointer, value and scratch-cell contracts. If extraction proves worthwhile, give it a separate commit and verify that both expanded BF command streams are preserved.

The historical macros already passed a scratch probe at strides 4, 8 and 12. The final 8088 stride is open. Keep CPU working state local on the tape. Ripple’s fixed four-word instructions, fast-lane instruction trail and PC/PCB banks stay with Ripple. The 8088 fetches a variable-length instruction stream from shared physical memory. A write can change RAM while an older fetched byte remains in the queue. [Original CPU](../src/experiments/cpu.bfm) · [Linker CPU macros](../src/ripple-asm/src/cpu_footer.bfm) · [Brainfuck CPU history](../docs/brainfuck-cpu/history.md)

## Disk, time and speed

On Ripple II, rOS reads a buffer one byte at a time. Each byte selects a block and word address, then reads the word. A 512-byte aligned read performs 1,536 storage MMIO operations. Later Riplix submits a bulk transfer into guest memory. On the 5150, the original BIOS already programs a diskette controller and 8237 DMA channel 2. That is our bulk path. [rOS disk reader](../ripple-ii/ros/disk.c) · [Storage primitives](../runtime/mmio.c) · [Ripple bulk I/O](../docs/arch/bulk-io.md)

CPU fetches, CPU stores and DMA share one physical memory map in either backend. The host may cache or mmap the disk image and batch copying when intermediate effects are unobservable. Preserve controller command/result phases, DMA page and address/count semantics, terminal count, and IRQ6. Timing-sensitive execution must expose transfer progress and bus ownership at the point the guest could observe them. Use disposable media for write tests.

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
| DOS system loader | From cold boot, read the directory and the system sectors from the diskette and execute the handoff to `IBMBIO.COM`. |
| First usable PC | Boot PC DOS 1.00 and type `DIR`. Read back a file written to a disposable disk. Swap media, cold-boot the IBM PC edition of CP/M-86 1.00, and obtain its directory on the same CPU and board implementation. |

Instruction coverage grows throughout these stages. Keep a wider opcode/flag/queue/bus conformance report alongside the boot results. A successful DOS boot exercises only the paths DOS and its firmware take.

## Sources and fixtures

- [Intel, The 8086 Family User’s Manual, October 1979](https://bitsavers.trailing-edge.com/components/intel/8086/9800722-03_The_8086_Family_Users_Manual_Oct79.pdf) and [Intel 8088 datasheet](https://datasheets.chipdb.org/Intel/x86/808x/datashts/8088/231456-006.pdf)
- [IBM Personal Computer Technical Reference, August 1981, including the BIOS listing](https://www.minuszerodegrees.net/manuals/IBM/IBM_5150_Technical_Reference_6025005_AUG81.pdf)
- [SingleStepTests/8088 V2](https://github.com/SingleStepTests/8088) and [MartyPC](https://github.com/dbalsom/martypc). [80.7-bf.json.gz](references/SingleStepTests/v2/80.7-bf.json.gz) contains the original records from [80.7.json.gz](https://raw.githubusercontent.com/SingleStepTests/8088/main/v2/80.7.json.gz) with exactly five instruction bytes starting with `80 BF`. The upstream gzip SHA-256 is `7b355e2c83951f359f5cb5ca21a03050ee68e6c2a0df37bcb764d1defecb01a6`.
- [PC DOS 1.00 boot-sector disassembly](https://www.pcjs.org/software/pcx86/sys/dos/ibm/1.00/debugger/) and [IBM PC CP/M-86 1.00 boot transcript](https://www.pcjs.org/software/pcx86/sys/cpm/1.00/)
- [Research pack with both primary manuals and the INC AX fixture](https://chatgpt.com/library?file_id=libfile_fde3_f-c95a373fe5e08191bbd306705121388e_090ea6eff7308191a7bb35d51b75774b&account_id=personal)
