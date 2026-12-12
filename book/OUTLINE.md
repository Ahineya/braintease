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
| 1 | What You Have Bought | The machine at a glance, what a cell is, the short family history | drafted |
| 2 | Forty-Six Lamps | The front panel: reading lamps, binary, the first 42 in 97 presses, What?, the buttons, the switch | drafted |
| 3 | The Terminal Side | The monitor: looking, changing, running, stepping, STOP and RESET | drafted |
| 4 | The Tape Recorder | Saving and loading with the monitor's routines, what a tape sounds like, two programs on one tape, what can go wrong | drafted |

## Part II | The Processor

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 5 | Numbers in Sixteen Bits | Cells, hexadecimal, wrapping, negative numbers as a reading of the same bits | drafted |
| 6 | Thirty-Two Registers | R0 that is always zero, PC and PCB, register names and why to prefer them | drafted |
| 7 | Anatomy of an Instruction | Opcode and three operands, the formats, assembling by hand | drafted |
| 8 | Arithmetic and Logic | ADD to MODI, shifts, unsigned division, dividing by zero, building signed division | drafted |
| 9 | Decisions and Loops | No flags register, SLT and SLTU, the four branches, counting in signed offsets | drafted |
| 10 | Going Away and Coming Back | JAL, JALR, RA and RAB, nested calls, building a stack | drafted |

## Part III | Memory

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 11 | Banks | Bank and address pairs, LOAD and STORE, operands that are always registers | drafted |
| 12 | Two Memories | Code and data kept apart, crossing code banks | drafted |
| 13 | Programs That Write Programs | LOADC, STORC, X0 to X3, self-modification | drafted |

## Part IV | The Outside World

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 14 | Thirty-Two Magic Cells | The device header in bank 0, and what reading or writing it does | drafted |
| 15 | The Terminal | Output, input, status cells, printing numbers | drafted |
| 16 | Chance | The random number generator and its seed | drafted |
| 17 | Forty by Twenty-Five | TEXT40, attributes, flushing | drafted |
| 18 | Pixels | RGB565, double buffering, the bank-size limit | drafted |
| 19 | The Disk | Blocks, the auto-advancing address, committing, errors | drafted |
| 20 | The Mailbox | Descriptors, commands, status, asking the machine what it can do | drafted |
| 21 | Keys, Pointer and Time | Events, held keys, logical ticks, host clocks | drafted |

## Part V | The Deep End

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 22 | Interrupts | Pending, enable, busy, cause, acknowledging, IRET, the control registers | drafted |
| 23 | Two Programs at Once | Counting instructions, the interrupt stack, a tiny task switcher | drafted |
| 24 | Strangers | Supervisor and user, ENTERU, SYSCALL, privilege faults | drafted |
| 25 | Maps | Directories, bank maps, 512-cell pages, flushing, copy on write | drafted |

## Part VI | Working at the Machine

| Ch | Title | Contents | Status |
| --- | --- | --- | --- |
| 26 | Finding the Mistake | BRK in a loop, registers at `D 3:0100`, a program that was only lucky, habits | drafted |
| 27 | Repairs | A test bench, changing saved registers, detours, BRK on a working instruction | drafted |
| 28 | Keeping Your Work | A saver and a loader, a night with the power off, bootstrapping | drafted |

## Appendices (drafted, as Part VII)

The build checks the opcode and register tables against `src/ripple-asm/src/types.rs`. 

- A. Instruction card: every opcode with its encoding
- B. Register card
- C. Memory map 
- D. Device cells and mailbox commands
- E. Control registers and fault causes
- F. Characters, colours and key codes
- G. A blank coding sheet for hand assembly
- H. Every program in the book

Sound, networking and cryptography are kept for later "expansion card" supplements.

## Gaps waiting on the author

| | Question | Where it stands |
| --- | --- | --- |
| G1 | What is in the box | Settled for now: 2 code banks and 4 data banks of 64,000 addresses. See `rvm/examples/riplix16/README.md`. Other models (a front panel with 0, 1 and Enter; a Ripple II and III) are ideas, not plans |
| G2 | The resident monitor | Called final for now on 9 December 2026. Chapter 3 introduces it. Part VI can be written |
| G3 | What BRK does | Settled: stops the program and returns to the monitor with the registers saved |
| G4 | Seeing the text screen | Settled: start the serial monitor. The terminal becomes the text screen, and the program waits for a key before BRK. Programs store 3 in cell 8, to turn the screen on and wipe it |

## Conventions

- Six epigraphs are signed by the Institute's staff, one each: Morticia Ledger (6), the Chairman (13), Billy Beginner (15), the Eagle (22), the Professor (25) and Mike (28). That is enough. The cast does not appear in the text.
- Tape: addresses and formats are in `docs/arch/ripple-i-cassette.md`. Sessions with `@deck` run on the whole machine (`ripple-i --serve`) with a cassette and a disk. The first one must produce exactly `first-42.wav`.
- `panel` fences are worked on the real front panel (`ripple-i --serve`), and the lamps in the picture are the ones it reported. The controls that Mikuseum puts around the panel are not part of the machine, and stay out of the book.
- `session` fences are conversations with a freshly started monitor. They are typed and recorded during the build, so nothing in them is written by hand.
- The family history in chapter 1 is true. Its sources are the commit log, `historical-archive.md` in ~/projects/archeology and the author's article on r/brainfuck of August 2025. The entries quoted from the "laboratory notebook" are commit messages. The language is never named.
- A program begins at `I 1:0200`, uses data banks 1 and 2, and ends in BRK. RET is for routines, and HALT for stopping the machine.
- A program that shows a picture or a text screen waits for a key before its BRK.
- Every listing prints its cells. `@sheet` splits them into separate columns, for chapters that discuss the encoding.
- The machine promises visitors `I 0:F9FE` to `F9FF` (chapter 12) and `D 3:0200` to `03FF` (chapter 25).
- Chapters 24 and 25 put the guest at `I 1:0800`, and the supervisor's tables and spare stack in data bank 1.
- The book quotes the prompt, the commands, `REGS`, and the register save area at `D 3:0100`. The coding agent has been asked to say so before changing them.
- The bank size is one constant in `prepare.ts`; the text uses `{{bank}}`, `{{bankhex}}`, `{{last}}`, `{{lasthex}}`, `{{nearhex}}`, `{{pages}}` and `{{pixels}}`.
- The arithmetic unit, sound, networking, cryptography and high-quality random numbers are left to supplements.

## Device behaviour described as it is today

Say so if any of these should change; each takes a sentence or two to update.

- Storing a seed sets only half of the random number generator, so the same seed in the middle of a run does not repeat the sequence. `rvm/mmio.md` says it does.
- The screen control cell turns the display on but cannot turn it off. Mode 0 does.
- With the text screen, key state covers only the arrow keys, Z and X, as short taps.
- Drawing on the front picture in mode 3 is ignored.
- The usual push (store, then move the stack pointer) can be spoiled by an interrupt between the two instructions. Chapter 22 explains it and gives the spare stack as the cure.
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
