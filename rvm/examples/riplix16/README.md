# Riplix16 resident monitor

Run `./rvm/examples/riplix16/run.command` from a color terminal at least 40
columns wide and 25 rows tall. On macOS you can also double-click the launcher.
It assembles the monitor, links a single RLINK image and starts the Rust RVM.
Each launch begins with fresh RAM. Build the tools first if necessary:

```sh
cargo build --release --locked -p rvm --bin rvm
cargo build --release --locked --manifest-path src/ripple-asm/Cargo.toml --bins
```

## First experiment

Press Return after each command. All operands are hexadecimal. The monitor
starts with the first instruction of the addition selected.

| Type | What to look for |
| --- | --- |
| `G 1:0` | An asterisk beside **Program output**. |
| `D 2:0` | `002A`, the sum in RAM, followed by its printable character. |
| `I 1:0` | Four instruction fields and the decoded `LI T0 0015`. |
| `W 000E 000F 0021 0000` | The immediate changes from hex 15 to hex 21 (decimal 33). |
| `G 1:0` | The same addition draws `B`. |
| `D 2:0` | The result is now `0042`, decimal 66. |

The sample stores the sum in data bank 2, combines the character with a green
attribute, writes that display word to TEXT40 at `0:0080`, then executes
`RET`. The monitor flushes the screen on return. You can see each instruction
with `I 1:0` followed by successive presses of Return.

## Monitor keys

| Command | Action |
| --- | --- |
| `I [bank:offset]` or `D [bank:offset]` | Select instruction or data memory and examine a location. A lone offset keeps the current bank for that space. Changing spaces starts at I 1:0 or D 2:0. |
| `N` or an empty Return | Examine the next location in the same bank. |
| `W value` | Deposit one 16-bit data cell at the selected address. |
| `W opcode a b c` | Deposit one instruction at the selected address. The opcode occupies eight bits, each operand sixteen. |
| `G [bank:offset]` | Call an instruction address. `RET` returns to the monitor, `HALT` stops RVM. From data view, plain `G` calls I 1:0. |
| `?` / `Q` | Show help / quit. |
| Backspace / Escape | Erase one character / clear the input line. |
| Ctrl+C | Stop RVM even if a guest program loops. Relaunch for a fresh machine. |

## Machine map

Each bank spans offsets 0000–0FFF. Instruction bank 0 holds the resident
monitor. Instruction bank 1 holds the editable sample and space for new code.
Data bank 0 contains MMIO, TEXT40 video RAM at 0020–0407, and the monitor's
strings starting at 0408. Data banks 1 and 2 are available for experiments.
The monitor uses D 3:0000–0003 to save its selection and screen position across
a call. Direct memory access includes real device registers and writable
monitor code.

The monitor reads keyboard bytes from device cells 3 and 2 and draws the
prompt, cursor, disassembly and command history directly in mode 2. The host
terminal presents the 40×25 character/attribute screen. Basic serial output
at D 0:0000 and the RGB565 display modes are separate RVM outputs.

Run the guest regression with `cargo test -p rvm --test riplix16_monitor`.
