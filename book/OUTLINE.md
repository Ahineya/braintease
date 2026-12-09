# The Ripple Machine (working title)

An owner's manual for someone who has just bought a Ripple Machine.
Publisher: Royal Institute of Unnecessary Computing.

## Ground rules

- The machine is treated as a real, slightly peculiar personal computer. The manual has the completeness of an Altair or KIM-1 manual and the voice of the AhiBasic and AhiCardiac books.
- RVM (Rust) is the standard. Where a document and RVM disagree, RVM wins and the document gets fixed.
- The host toolchain (C compiler, assembler, linker, debugger) does not exist in the world of the book. We may use it to check listings while the book builds; the reader never hears about it.
- Mnemonics are introduced as paper notation: the reader writes them down and translates them to cells by hand.
- Every listing runs on RVM during the build, and the printed results are the results it produced.
- Awkward behaviour found while writing is raised with the author before it is written around.
- The Brainfuck implementation gets an acknowledgement, not a chapter: it is where the machine's peculiarities come from.

Status: **ready** = can be written now. **partial** = can be written except for the named gaps. **waiting** = needs something that does not exist yet. **drafted** = written, waiting for the author to read it.

## Part I | Unboxing

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 1 | What You Have Bought | The machine at a glance, what a cell is, the short family history | partial: G1 |
| 2 | Switching It On | First contact, first program | waiting: G1, G2 |

## Part II | The Processor

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 3 | Numbers in Sixteen Bits | Cells, hexadecimal, wrapping, negative numbers as a reading of the same bits | drafted |
| 4 | Thirty-Two Registers | R0 that is always zero, PC and PCB, register names and why to prefer them | drafted |
| 5 | Anatomy of an Instruction | Opcode and three operands, the formats, assembling by hand | drafted |
| 6 | Arithmetic and Logic | ADD to MODI, shifts, unsigned division, dividing by zero, building signed division | drafted |
| 7 | Decisions and Loops | No flags register, SLT and SLTU, the four branches, counting in signed offsets | drafted |
| 8 | Going Away and Coming Back | JAL, JALR, RA and RAB, nested calls, building a stack | drafted |

## Part III | Memory

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 9 | Banks | Bank and address pairs, LOAD and STORE, operands that are always registers | drafted, provisional: G1 |
| 10 | Two Memories | Code and data kept apart, crossing code banks | drafted, provisional: G1 |
| 11 | Programs That Write Programs | LOADC, STORC, X0 to X3, self-modification | drafted |

## Part IV | The Outside World

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 12 | Thirty-Two Magic Cells | The device header in bank 0, and what reading or writing it does | drafted |
| 13 | The Terminal | Output, input, status cells, printing numbers | drafted |
| 14 | Chance | The random number generator and its seed | drafted |
| 15 | Forty by Twenty-Five | TEXT40, attributes, flushing | drafted |
| 16 | Pixels | RGB565, double buffering, the bank-size limit | drafted, provisional: G1 |
| 17 | The Disk | Blocks, the auto-advancing address, committing, errors | drafted |
| 18 | The Mailbox | Descriptors, commands, status, asking the machine what it can do | drafted |
| 19 | Keys, Pointer and Time | Events, held keys, logical ticks, host clocks | drafted |

## Part V | The Deep End

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 20 | Interrupts | Pending, enable, busy, cause, acknowledging, IRET, the control registers | drafted |
| 21 | Two Programs at Once | Counting instructions, the interrupt stack, a tiny task switcher | drafted |
| 22 | Strangers | Supervisor and user, ENTERU, SYSCALL, privilege faults | drafted |
| 23 | Maps | Directories, bank maps, 512-cell pages, flushing, copy on write | drafted |

## Part VI | Operating the Ripple Machine

Waiting: G2, G3. Chapters to be decided once the resident monitor and the hardware debugging exist.

## Appendices (drafted, as Part VII)

The build checks the opcode and register tables against `src/ripple-asm/src/types.rs`. The entry for BRK is provisional (G3), and the memory map follows G1.

- A. Instruction card: every opcode with its encoding
- B. Register card
- C. Memory map (provisional: G1, G2)
- D. Device cells and mailbox commands
- E. Control registers and fault causes
- F. Characters, colours and key codes
- G. A blank coding sheet for hand assembly
- H. Every program in the book

Sound, networking and cryptography are kept for later "expansion card" supplements.

## Gaps waiting on the author

| | Question | Where it stands |
| --- | --- | --- |
| G1 | What is in the box | Snapshot `33413a69`, not final: 64,000-address banks, 2 code banks (0 holds the monitor, 1 is the visitor's), 4 data banks (0 devices and monitor data, 1 and 2 free, 3 partly the monitor's). Peripherals and other configurations are still being discussed |
| G2 | The resident monitor | Working, not final: commands `I D B W G S REGS PC C RESET ? Q`, and a bank-and-offset prompt. Described in `docs/Riplix16-book-handoff-33413a69.zip`. Do not write chapters about it until the author says so |
| G3 | What BRK does | Snapshot: during a G call it stops the program and returns to the monitor with the registers saved, ready for S or C |
| G4 | How programs in the book end, and where they live | New. See [RIPLIX16-FIT.md](RIPLIX16-FIT.md), which compares all 67 programs with the snapshot |

## Provisional choices in the draft

Revisit these when the gaps close:

- The factorial program in chapter 8 keeps its stack in bank 1, starting at address 0 (G1).
- Listings run with 64,000-cell banks and four banks of memory (G1). The bank size is one constant in `prepare.ts`; the text uses `{{bank}}`, `{{bankhex}}`, `{{last}}`, `{{lasthex}}` and `{{nearhex}}` for it.
- Addresses are written `bank:offset` in hex, as in `1:0040`.
- By custom a program keeps data in bank 1 (`GP`) and its stack in bank 2 (`SB`) (G1, G2).
- Chapter 11 says that writing into a code bank fills the rest of it with NOPs. It does not say what reading or running a bank that was never written does; today RVM stops with an error (G1, G2).
- Every program ends in HALT. The draft does not say what the reader sees then, only what the registers hold (G2, G3).

- Chapters 22 and 23 keep the supervisor, its tables and its spare stack in bank 1, and use banks 2 and 3 for guests (G1, G2).
- The largest mode 3 picture follows the bank size (`{{pixels}}`). In chapter 18, "Ripples" fills bank 2 exactly because 320 x 200 is 64,000 (G1).
- `DATA 1:0200 "text", 0` in a listing says what must be in data memory before the program starts. How the owner puts it there is for chapter 2 (G2).
- The arithmetic unit (cell 10, command 15), sound, networking, cryptography and high-quality random numbers are left to supplements.

## Device behaviour described as it is today

Say so if any of these should change; each takes a sentence or two to update.

- Storing a seed sets only half of the random number generator, so the same seed in the middle of a run does not repeat the sequence. `rvm/mmio.md` says it does.
- The screen control cell turns the display on but cannot turn it off. Mode 0 does.
- With the text screen, key state covers only the arrow keys, Z and X, as short taps.
- Drawing on the front picture in mode 3 is ignored.
- The usual push (store, then move the stack pointer) can be spoiled by an interrupt between the two instructions. Chapter 20 explains it and gives the spare stack as the cure.
- For SYSCALL, control registers 23 and 24 are 0. `docs/arch/mmu.md` has been corrected to match.
- A fault while the supervisor door is open, or without a spare stack, stops the machine.

## Settled

- **LOAD and STORE stay as they are.** The bank and address operands are always register numbers. Show the trap once, then use register names everywhere.
- **Division is unsigned.** DIV, DIVI, MOD and MODI treat both operands as 0 to 65535, and a zero divisor gives 0. Checked on RVM: 65529 / 2 = 32764, remainder 1 (signed division would have given -3). The Brainfuck CPU agrees. Signed division is software: take both magnitudes, divide, then restore the sign. `docs/arch/isa.md` has been corrected to match.
- **The Brainfuck inheritance** (from the author, for the family history in chapter 1). These were compromises between capability and speed, made so that the machine could run as a Brainfuck program:
  - the odd layout of opcodes and operands
  - separate code and data memory
  - the way division works
  - banked memory
  - the 16-bit cell
  - LOAD and STORE taking only register numbers. In `src/ripple-asm/src/cpu_footer.bfm`, and already in the first `src/experiments/cpu.bfm` (August 2025), `load` is `two_registers_op(ins_load)`, the same wrapper that makes ADD out of `alu_add`. It fetches registers named by operands 2 and 3 and hands them over, so to the machine a LOAD is an ADD that goes for a walk. STORE and JALR share its twin, `two_registers_op_no_set`
  - the 64,000-cell bank, chosen on purpose to hold one 320 x 200 picture (confirmed by the author; not a Brainfuck compromise, but it belongs in the same story)

  Two costs drove them. Reaching a distant cell means walking the tape to it, and clearing a cell with `[-]` takes one step for every unit in it, so the larger the biggest value a cell can hold, the longer the worst case.
