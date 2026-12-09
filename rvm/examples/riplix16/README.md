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

## First experiment

Press Return after each command. All operands are hexadecimal. The monitor
starts at `[I 1:0000]`, the first instruction of the addition. The prompt
always shows where the next write will go. `I` selects instruction memory
and `D` selects data memory.

| Type | What to look for |
| --- | --- |
| `G 1:0` | An asterisk on the console, or beside **Program output** in TEXT40. |
| `D 2:0` | `002A`, the sum in RAM, followed by its printable character. |
| `I 1:0` | Four instruction fields and the decoded `LI T0 0015`. |
| `W E F 21` | Writes `LI T0 0021` (decimal 33), shows the following `ADD`, and prompts at `[I 1:0001]`. |
| `G 1:0` | The same addition prints `B`. |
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
| `I [bank:offset]` or `D [bank:offset]` | Select instruction or data memory and examine a location. A lone offset keeps the current bank for that space. Changing spaces starts at I 1:0 or D 2:0. |
| `N` or an empty Return | Examine the next location in the same bank. |
| `W value` | Write one 16-bit data cell and select the next cell. |
| `W opcode [fields]` | Write one instruction and select the next instruction. Trailing fields the opcode ignores default to zero. The full four-field encoding still works. Unknown opcodes require all four fields. |
| `G [bank:offset]` | Call an instruction address. `RET` returns to the monitor, `HALT` stops RVM. From data view, plain `G` calls I 1:0. |
| `?` / `Q` | Show help / quit. |
| Backspace / Escape | Erase one character / clear the input line. |
| Ctrl+C | Stop RVM even if a guest program loops. Relaunch for a fresh machine. |

A successful write at the last offset (`0FFF`) leaves that cell selected.
A syntax error also leaves the selection in place. On an automatic advance
into a device register, the prompt shows the new address. Use `D` to read
that register explicitly, since reading the keyboard data register consumes a key.

## Machine map

Each bank spans offsets 0000–0FFF. Instruction bank 0 holds the resident
monitor. Instruction bank 1 holds the editable sample and space for new code.
Data bank 0 contains MMIO, TEXT40 video RAM at 0020–0407, and the monitor’s
strings and working buffers starting at 0408. Data banks 1 and 2 are available for experiments.
The monitor uses D 3:0000–0003 to save its selection and screen position across
a call. Direct memory access includes real device registers and writable
monitor code.

Both consoles read keyboard bytes from device cells 3 (status) and 2 (data).
The default mode emits the prompt, command echo, replies and program output
through cell zero. This output also works in headless RVM. The TEXT40 option
draws its own cursor and history in the 40×25 character/attribute buffer.

Run the guest regression with `cargo test -p rvm --test riplix16_monitor`.
