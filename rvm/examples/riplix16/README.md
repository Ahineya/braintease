# Riplix16 resident monitor

Run `./rvm/examples/riplix16/run.command` in a terminal. The guest writes
ordinary characters to data bank 0, cell 0. On a Mac with Ghostty, add
`--window` to open a dedicated landscape CRT window. Each launch assembles
a fresh guest image and starts the Rust RVM with fresh RAM.

For the video-memory version, use `run.command --text40 --window` or run
`run.command --text40` in a color terminal of at least 40 columns by 25 rows.
TEXT40 draws one guest character per host cell. The Mac window widens those
cells to give the 40×25 display roughly 4:3 proportions.

Build the tools first if necessary.

```sh
cargo build --release --locked -p rvm --bin rvm
cargo build --release --locked --manifest-path src/ripple-asm/Cargo.toml --bins
```

## Running a coding sheet through the monitor

The book's visitor entry is normally `I 1:0200`. The pilot checker enters the
sheet through `I`, `D` and `W`, presses `G`, and reads the real serial monitor.
See the [three tested lessons and author handoff](book-pilot/README.md).

## Cold-booting a standalone image

Use `--program FILE` to cold-boot a standalone RLINK image with two instruction
banks and four data banks of 64,000 addresses each. Cold boot gives an image
its linked addresses, reset registers and interrupt vectors.
The monitor's `G` command is for code loaded alongside the monitor that can
return to it. Running the launcher with no arguments starts a fresh monitor.

From the repository root, for example:

```sh
./rvm/examples/riplix16/run.command --program /path/to/40-an-adding-machine.bin
./rvm/examples/riplix16/run.command --text40 --window --program /path/to/46-the-paint-chart.bin
./rvm/examples/riplix16/run.command --visual --program /path/to/55-ripples.bin
./rvm/examples/riplix16/run.command --disk visitor.disk --program /path/to/50-remember-me.bin
```

- **Display and input.** Serial I/O uses the terminal. For a TEXT40 listing,
  `--text40 --window` sizes a Ghostty terminal for the 40×25 page. The guest
  selects its display mode. Press a key after HALT to dismiss the last TEXT40
  page. Use `--visual` for RGB565 graphics and for listings that read physical
  keys or pointer events. Give the graphics window keyboard focus. A halted
  standalone guest's last RGB picture stays visible until you close its window.
- **Sound.** A guest that submits audio can use the host speakers. Pass
  `--mute` to keep the guest's audio device running silently.
- **Disk.** By default each launch gets a fresh scratch disk. Reuse the same
  `--disk FILE` across launches to keep the sectors written by the guest.
  Choose a dedicated RVM disk image that the guest is allowed to write.
- **Network.** `--network` attaches shared Ethernet on supported hosts. The
  default is offline.

## First experiment

Press Return after each command. All operands are hexadecimal. The monitor
starts at `[I 1:0000]`, the first instruction of the addition. The prompt
always shows where the next write will go. `I` selects instruction memory
and `D` selects data memory.

| Type | What to look for |
| --- | --- |
| `G` | Runs from the address in the prompt. The addition prints an asterisk, beside **Program output** in TEXT40. |
| `D 2:0` | `002A`, the sum in RAM, followed by its printable character. |
| `I 1:0` | Four instruction fields and the decoded `LI T0 0015`. |
| `W E F 21` | Writes `LI T0 0021` (decimal 33), shows the following `ADD`, and prompts at `[I 1:0001]`. |
| `G 0` | Runs from offset zero in the current bank. The patched addition prints `B`. |
| `D 2:0` | The result is now `0042`, decimal 66. |

Try two consecutive data writes in spare RAM. At `D 2:10`, enter `W 2A`
then `W 42`. The prompts advance to `[D 2:0011]` and `[D 2:0012]`.
Enter `D 2:10` to see the asterisk, then press Return to see the `B`.

The default program is six instructions. Ripple data cells hold 16 bits.
The serial device takes the low eight bits, so decimal 42 prints as `*`.
Enter `I 1:4` to see the output instruction, or `I 1:0` and press Return
to walk through the whole program.

```asm
LI    T0, 21
ADD   T1, T0, T0
LI    T2, 2
STORE T1, T2, R0
STORE T1, R0, R0
RET
```

In TEXT40 the example instead combines the sum with a green attribute and
writes the result to video cell `0:0080`. The monitor flushes the screen
when the program returns.

## Monitor keys

| Command | Action |
| --- | --- |
| `I [address]` or `D [address]` | Examine instruction or data memory. With no address, keep the bank and offset shown in the prompt. An offset alone changes only the offset, even when switching spaces. |
| `B bank` | Change the selected bank while keeping the space and offset. Use `I` or `D` to examine the cell. |
| `N` or an empty Return | Examine the next location in the same bank. |
| `W value` | Write one 16-bit data cell and select the next cell. |
| `W opcode [fields]` | Write one instruction and select the next instruction. Trailing fields the opcode ignores default to zero. The full four-field encoding still works. Unknown opcodes require all four fields. |
| `G [address]` | Call the instruction at the displayed bank and offset, or supply an address. From a data prompt, `G` uses the matching instruction address. On `RET` the prompt shows the instruction you called. Starting another call discards any suspended call. |
| `?` / `Q` | Show help / quit. |
| Backspace / Escape | Erase one character / clear the input line. |
| Ctrl+] or F5 | Press STOP while visitor code is running. The prompt selects the suspended instruction. |
| `S` or `STEP` | Run one instruction from the saved continuation and show the next instruction. |
| `REGS` | Display all 32 saved registers. After a step, an asterisk marks values that differ from just before that step. |
| `PC` | Return to the stop site. After a step this selects the next instruction. |
| `C` | Continue the suspended program using its saved registers and current instructions in RAM. |
| F6 or `RESET` | Warm reset. F6 also works during a loop, at HALT, or after a guest instruction fault. |
| Ctrl+C | Exit the default launcher. Relaunch for a fresh machine. |

For example, at `[D 0:0000]`, type `B 1` to get `[D 1:0000]`, then
`I 0200` to examine `[I 1:0200]`. The full `bank:offset` form works
with `I`, `D`, and `G`. Instruction banks are 0–1 and data banks are
0–3. If the selected bank has no instruction memory, `I` and `G` report
the range and leave the data selection in place.

A successful write at the last offset (`F9FF`) leaves that cell selected.
A syntax error also leaves the selection in place. On an automatic advance
into a device register, the prompt shows the new address. Use `D` to read
that register explicitly, since reading the keyboard data register consumes a key.

## Catch and repair a runaway loop

At the local monitor, enter each line and press Return. The second line
deposits a jump back to itself. A write advances the selection, so give
`G` the address of the jump explicitly.

```text
I 1:0200
W 13 0 1 0200
G 0200
```

Press **Ctrl+]** (or **F5**). The prompt shows `[I 1:0200]` and the monitor
decodes the jump. Type `REGS` to see the suspended CPU. You can browse data,
then type `PC` to select the jump again. Enter these two commands to repair and continue.

```text
W 14 0 4 3
C
```

The replacement instruction is `RET`. Continuing executes it, follows the
original return address, and prints **Returned to monitor**. To try a software
breakpoint, deposit `W 19` followed by `W 14 0 4 3` starting at `I 1:0200`.
Run `G 0200`. The monitor selects the `BRK` at 0200. `REGS` shows the saved
continuation PC of 0201. Type `C` to execute the return.

**F6** restores the resident monitor even if its instructions were overwritten.
It discards the stopped context, resets the CPU and devices, and returns to
`[I 1:0000]`. Visitor instruction and data banks keep their contents, including
edits to the addition demo. The typed command `RESET` does the same thing at
a working prompt. On a Mac keyboard with media keys, use **Fn+F5** or **Fn+F6**.

## Single-step the addition

To catch the addition at its first instruction every time, put a breakpoint
and a jump in spare instruction memory. The addition at 1:0000 stays intact.

```text
I 1:0200
W 19
W 13 0 1 0
G 0200
```

The monitor stops at the planted `BRK`. Type `S` once to execute the jump.
You should see `[I 1:0000]` and `LI T0 0015`. Each row below starts where
the previous row left off.

| Type | What you should see |
| --- | --- |
| `S` | The prompt moves to `[I 1:0001]` and shows the upcoming `ADD T1 T0 T0`. |
| `REGS` | `T0=0015*`. The load put decimal 21 in T0. |
| `STEP` then `REGS` | The prompt moves to `[I 1:0002]`. `T1=002A*` is decimal 42. |
| `C` | The rest of the program runs and prints the asterisk. |

`S` works after a physical STOP as well. Browsing with `I` or `D` changes
the selection. `S` and `C` both resume from the saved registers. A jump or
return selects its destination, so stepping a jump to itself shows the same
address again. With an IRQ pending, normal hardware dispatch applies and the
first handler instruction can be the one executed. Stepping across `BRK`
selects its successor. `HALT` halts the machine as usual and F6 warm-resets it.

## Machine map

Ripple addresses are bank and offset pairs. Each bank has **64,000 decimal**
addresses, from `0000` through `F9FF` inclusive. The first invalid offset
is `FA00`. There are two instruction banks (128,000 eight-byte slots) and
four data banks (256,000 sixteen-bit words, 500 KiB of data memory). The
assembler and linker use that same bank size. The RVM image header carries
it into the running machine. Old ABI 1 images with 4,096-address banks
can still run with their original geometry.

The Riplix Unix BIOS and kernel also use this bank size. See the BIOS and
kernel link rules in `ports/fuzix/Makefile` and the RVM launch defaults in
`ports/fuzix/tools/launch.py`. Unix normally gets 16,384,000 data words,
or 256 banks. The resident monitor needs four.

Instruction bank 0 holds the resident
monitor. Instruction bank 1 holds the editable sample and space for new code.
Data bank 0 contains MMIO, TEXT40 video RAM at 0020–0407, and the monitor’s
strings and working buffers starting at 0408. Data banks 1 and 2 are available for experiments.
The monitor uses D 3:0000–0003 to save its selection and screen position across
a call. The default IRQ handler uses D3:0040 as scratch, or D3:0041 while
a visitor is suspended. D3:0100–011F hold the suspended register file in
architectural order (PC 0101, PCB 0102,
T0 010F). Change a saved register using `D` and `W` before `C`. R0 always
reads zero. D3:0120 and 0121 hold the stop-site offset and bank used by
`PC`. Direct memory access includes real device registers and writable monitor code.

### Addresses reserved for visitors

The following are promises of the 64,000-address resident machine. Both its
serial and TEXT40 monitors honor them.

| Address (hex, inclusive) | Use |
| --- | --- |
| `I 1:0200` | Conventional origin for a book listing. `I 1:1000` is also available for a relocated copy. Cold boot seeds the addition at `I 1:0000` and a return at `I 1:F9FF`. |
| `I 0:F9FE–F9FF` | The last two slots belong to the visitor. Code can fall through into `I 1:0000`. Installing the rest of a boundary lesson there replaces the seeded addition. Relaunch to seed it again. |
| `D 1` and `D 2` | Visitor data, including stacks, device descriptors and a full-bank framebuffer. |
| `D 3:0200–03FF` | One aligned, 512-word physical page for visitor data and MMU lessons. The monitor preserves it through calls, interrupts using its own handler, STOP, BRK, STEP, continue and warm RESET. |

Offsets below `D 3:0200` include live monitor state. For a copy-on-write
exercise, direct the copy to `3:0200` and put physical bank 3 **and offset
0200** in the page-table entry. A whole-bank mapping preserves the guest
offset, so a guest using such a mapping can write its example at offset 0200.

The monitor installs an acknowledging IRQ handler and enables both software
and timer IRQs at startup. The timer runs when a program sets a period.
Programs can install their own vector and mask. The host STOP signal works
inside a handler as well as in ordinary code. The visitor’s IRQ frame, timer
and address mappings are suspended while the monitor runs and restored by `C`.

The launcher selects this machine with `--riplix16-panel`. The profile expects
three resident entry jumps in I0 (cold, stop, warm) and the four ABI words
`52 31 36 01` at D0:0408. D0:000B reads 0 for running, 1 for STOP, 2 for
BRK, or 3 after a single step. The monitor writes 1 to arm a call, 2 on return, 3 to continue, 4 to
warm reset, 5 before quitting, and 6 to single-step. Other RVM images keep their usual BRK
debugger and batch behavior.

Both consoles read keyboard bytes from device cells 3 (status) and 2 (data).
The default mode emits the prompt, command echo, replies and program output
through cell zero. This output also works in headless RVM. The TEXT40 option
draws its own cursor and history in the 40×25 character/attribute buffer.

Run the guest regression with `cargo test -p rvm --test riplix16_monitor`.
