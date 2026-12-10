# Ripple I resident monitor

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

The [AhiBasic cassette](basic/README.md) boots the shared assembly interpreter on Ripple I and saves editable programs to visitor tapes.

## Run on the Brainfuck CPU

From the repository root:

```sh
./rvm/examples/riplix16/run-bf.command
./rvm/examples/riplix16/run-bf.command --text40
./rvm/examples/riplix16/run-bf.command < rvm/examples/riplix16/bf-demo.txt
```

The launcher builds the tools and the current monitor, then runs it with RBF.
The demo deposits four instructions into I 1:0200. They double 21, print the
result as ASCII (`*`), and return to the monitor before `Q` quits.

`export_bf.py` also accepts an existing Ripple I monitor binary from RVM:

```sh
python3 rvm/examples/riplix16/export_bf.py monitor.bin src/ripple-asm/target/release/rlink monitor.bf
target/release/rbf monitor.bf --jit --tty-stdin
```

The exporter verifies that the linked instructions are byte-identical and
initializes the data section at D0:0408 on the BF tape. The CPU uses two code
banks, four data banks and IRQ support. RBF reserves the panel register at
D0:000B, so front-panel STOP, STEP and warm RESET require host support.
Cassette operation has not been verified on this backend.

## Local cassette recorder

`run.command` starts with a recorder connected and its deck empty. To try
the reference recording, run these two lines from the repository root:

```sh
cd rvm/examples/riplix16
./run.command --tape first-42.wav
```

The tape is rewound, write-protected and armed for Play. Enter `G 0:4` and
wait for **Tape OK.**, then `G 1:0200` to run the addition. `D 3:0105`
shows `002A`. Use `--visual --tape FILE` for an RGB graphics cassette.

To save your work, start with `./run.command --record-tape "My demos.wav"`.
This creates a new WAV and arms Record. Enter the range at `D 3:0080`
and call `G 0:3` as in the [cassette lesson](../../../docs/arch/ripple-i-cassette.md).
In the monitor's terminal window, **F8** rewinds, **F9** arms Play, **F10**
stops the deck, and **F11** arms Record. Use **Fn** with these keys if your
keyboard maps them to media controls. To read the recording in the same session,
press F8, then F9, then enter `G 0:4`. In a later session open it with
`--tape "My demos.wav"`. Each call transfers one record at 300 baud.

To add another recording after switching off, reopen the same cassette:

```sh
./run.command --append-tape "My demos.wav"
```

The recorder starts at the end of the existing audio with Record armed.
Set the range and enter `G 0:3` as usual. To load the records in
order, reopen with `--tape "My demos.wav"` and enter `G 0:4` once per record.

A direct terminal call to either tape vector prints **Tape OK.** or the
four-digit status, for example **Tape error 000B.** (empty deck) or
**Tape error 000C.** (wrong transport). The panel operator can inspect
`D 3:0084` for the same status and `D 3:0085` for the count transferred.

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

Cold boot selects code bank 1, offset 0000. Its opcode is an empty NOP
(`0042` hex, decimal 66). The only preinstalled instruction in the visitor
bank is the return sentinel at `I 1:F9FF`.

At the terminal, enter these lines to load 21 into A0, add it to itself
in RV0, and break. The last command reads the saved RV0 in decimal 42
(`002A` hex).

```text
I 1:0200
W E 7 15
W 1 5 7 7
W 19
G 0200
D 3:0105
```

## Headless front panel

Build with `cargo build --locked --release -p rvm --bin ripple-i`. The
same executable drives the Envy screen and the book's loop-free JSON checks.
Each invocation cold-boots. The panel starts selected. Specify `--disk FILE`
for a persistent writable disk (otherwise each run gets a scratch disk) and `--text40` to use the TEXT40 terminal
firmware. The default terminal firmware is serial.

```sh
target/release/ripple-i --press '10 1000000000 Enter'
target/release/ripple-i --press '0 101'
python3 rvm/examples/riplix16/check_panel.py target/release/ripple-i
```

`--press` takes whitespace-separated groups of bits, `Enter` (or `⏎`),
`STOP`, `STEP`, `RESET`, `PANEL`, and `TERMINAL`. The output is one JSON
object with bank, offset, cell (null for data), contents, code, data,
entry, run, stopped and what. In TERMINAL all lamps are dark. Power-on and
warm RESET have a 700 ms lamp test on the touchscreen. Headless reads return
the settled state. Use `--stop-after N` to interrupt the first call after
exactly N visitor instructions. See the [panel specification with the complete
21 + 21 coding sheet](../../../docs/sketches/ripple-i-panel.md).

For a persistent session, `ripple-i --serve` accepts one JSON object per
line and returns one object per line. `{"press":"01 Enter"}` operates the
panel. `{"advance":1000}` gives the guest up to 1,000 instructions.
`{"tty":"I 1:0200\r"}` types at the terminal. `{}` reads the lamps without
granting visitor time. The reply carries `lamps`, terminal routing, serial
output and any updated CRT picture. The Envy uses this same interface.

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
hand-entered programs. The typed command `RESET` does the same thing at
a working prompt. On a Mac keyboard with media keys, use **Fn+F5** or **Fn+F6**.

## Single-step the addition

Enter the following routine at the terminal. The first BRK stops before the
load. The second STEP executes the ADD.

```text
I 1:0200
W 19
W E 7 15
W 1 5 7 7
W 14 0 4 3
G 0200
STEP
REGS
STEP
REGS
C
```

The first register dump shows A0=0015. The second shows RV0=002A. Continuing
executes RET and returns to the call address. F5 (or Ctrl+]) stops an endless
program. F7 single-steps a stopped program in the exhibit, and F6 warm-resets.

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
monitor. Instruction bank 1 holds visitor code.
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
| `I 1:0200` | Conventional origin for a book listing. `I 1:1000` is also available for a relocated copy. Cold boot leaves the bank empty except for a return at `I 1:F9FF`. |
| `I 0:F9FE–F9FF` | The last two slots belong to the visitor. Code can fall through into `I 1:0000`. |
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

## Cassette recorder

Ripple I accepts cassette commands through the device mailbox. The [firmware and WAV reference](../../../docs/arch/ripple-i-cassette.md) includes both console workflows, the callable entries, reserved scratch, status codes and the reference recording.
