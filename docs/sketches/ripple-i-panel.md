# Ripple I: the front panel

The machine formerly codenamed Riplix16 is called **Ripple I**. It has a terminal and a screen connected to it, as it does today. This page describes only its **front panel**: lamps, three keys and three buttons, with which the whole machine can also be operated.

[ripple-i-true-misery.html](ripple-i-true-misery.html) is a working sketch of it. It simulates a few instructions and is not RVM. Where the two disagree, this page wins.

The aim is authentic Misery. Anything that looks like a missing convenience is probably deliberate, and the deliberate ones are listed at the end.

## The front

| Part | What it is |
| --- | --- |
| Keys `0`, `1`, `Enter` | the only way to enter anything |
| Buttons STOP, STEP, RESET | hardware: they work whatever the program is doing |
| Bank | 4 lamps, the bank in binary |
| Offset | 16 lamps in groups of four |
| Cell | 4 lamps marked op, 1, 2, 3: which cell of an instruction is shown. All dark for data |
| Contents | 16 large lamps in groups of four |
| Status | Code, Data, Entry, Run, Stopped, What? |
| Switch PANEL / TERMINAL | where the monitor listens |

That is 46 lamps. Most significant bits are on the left. The sizes suit a touchscreen.

On a computer keyboard, the keys are 0, 1 and Enter. STOP and RESET keep the keys they have now. STEP needs one too; F7 would sit next to them.

## Entering things

Pressing 0 or 1 adds a bit to the **line**. Enter ends it. While a line is being entered, the Entry lamp is lit and the Contents lamps show the last sixteen bits pressed, command bits included, moving in from the right.

A line is a command, followed by a number for those that take one:

| Line | Meaning |
| --- | --- |
| *(empty)* | move on |
| `0` number | write the number here, then move on |
| `10` number | go to that offset, in this bank |
| `1100` number | look at code, in that bank, at this offset |
| `1101` number | look at data, in that bank, at this offset |
| `1110` | run from this address |
| `1111` | continue the stopped program |

- No command is the beginning of another, so a line can be read in only one way.
- Numbers are binary. Zeros at the front make no difference, and no digits at all means 0.
- Going to an offset or a bank always selects the op cell.
- **Moving on** goes op, 1, 2, 3, then op of the next instruction. For data it goes to the next cell.

## What?

The What? lamp means: *that was not possible, and nothing has happened.* It goes out at the next press of any key or button. It lights when a line is ended by Enter and:

- it is not a complete command (`1`, `11`, `110` or `111`)
- its number does not fit in 16 bits
- its offset is above `F9FF`, or its bank is not installed
- it writes more than `FF` to the op cell
- it is `1110` or `1111` with anything after it
- it is `1110` while looking at data
- it is `1111` while nothing is stopped
- it is empty, at the last cell of a bank

Writing to the last cell of a bank is allowed. The write is made, the selection stays where it is, and What? stays dark.

STEP while nothing is stopped also lights What?.

## Running

- `1110` calls the program, as `G` does, with the way back in `RA` and `RAB`. Run is lit, and the lamps follow the program as closely as is practical.
- While a program runs, the three keys do nothing, and the program cannot see them. A program cannot use the lamps either. It uses the terminal and the screen exactly as it does now. If it uses neither, look in memory.
- **RET to the monitor:** Run goes out. The address where the program was started is selected.
- **BRK or STOP:** Run goes out and Stopped is lit. The BRK, or the instruction that would have been next, is selected. The registers are saved in data bank 3 as they are today: `3:0100` to `3:011F`, and the stop site at `3:0120` and `3:0121`. **There is no command for looking at registers.** The operator goes there and looks.
- **STEP** carries out one instruction of a stopped program and selects the next one.
- `1111` continues from the saved registers, including any changes the operator made to them.
- **HALT:** Run goes out. From then on, every press of a key lights What? and does nothing else. Only RESET helps.

## RESET and switching on

Both light all 46 lamps for about 0.7 seconds, so that the operator can tell a dark lamp from a dead one. Then code `1:0000` is selected, at the op cell.

- **Switching on** gives an empty machine. There is **no program at `1:0000`**, on the panel or at the terminal. The RET at `1:F9FF` stays.
- **RESET** keeps the operator's program and data, as the warm reset does today. It abandons a line that has been begun and a program that was stopped.

## Looking has consequences

Contents are read **once**, when a cell is selected, and not continuously, because reading some device cells changes them. Going to a device cell on purpose reads it. Arriving at one by moving on does not, and the lamps stay dark. This is the rule the terminal monitor has now.

## The switch

A switch on the panel has two positions, **PANEL** and **TERMINAL**. It decides where the monitor listens, and nothing else. The machine starts in the PANEL position.

| | PANEL | TERMINAL |
| --- | --- | --- |
| 0, 1, Enter | operate the machine | do nothing |
| Lamps | lit as described above | all dark |
| The monitor's prompt and commands | not available | as they are now |
| STOP, STEP, RESET | work | work |
| Programs using the terminal, the screen, the keyboard | work | work |

- There is one monitor and **one current address**. Turning the switch leads to the same place on the other side: with the panel at code `1:0200`, the terminal greets the operator with a fresh `[I 1:0200]` prompt, and the other way round. A stopped program stays stopped, and either side can step or continue it.
- TERMINAL means whichever console the machine was started with, serial or TEXT40.
- The switch may be turned while a program is running. It takes effect when the monitor next has the machine.
- A line that has been begun is abandoned.
- On the panel, the op cell is selected after turning the switch.
- RESET does not move the switch.

## The exhibit

In Mikuseum, the Ripple I is one machine with everything connected: this panel, the terminal, the screen for text and pictures, sound and the disk. Two code banks and four data banks, as now. It opens on the panel, full screen, for a touchscreen, with **nothing loaded**: the first 42 belongs to the visitor.

The addition of 21 and 21 that the monitor loads at `1:0000` today is dropped from the machine altogether, together with the lines that announce it. The book has the reader enter it.

Other exhibits may follow with the same architecture: a larger memory, Ripple Basic, rOS, Riplix. They are not part of this work.

## Examples

Each starts from a machine that has just been switched on, unless it says "then". `⏎` is Enter.

| Press | Lamps afterwards |
| --- | --- |
| *(nothing)* | code 1:0000, op, contents `0042` |
| `0 1110 ⏎` | code 1:0000, cell 1, contents `0000` |
| `0 101` | Entry lit, contents `0005` |
| `10 1000000000 ⏎` | code 1:0200, op |
| `1101 11 ⏎` | data 3:0000 |
| `1100 111 ⏎` | What?, still code 1:0000 |
| `11 ⏎` | What?, still code 1:0000 |
| `0 11111111111111111 ⏎` (17 ones) | What?, nothing written |
| `0 100000000 ⏎` | What?, no opcode is that large |
| `1111 ⏎` | What?, nothing is stopped |
| `10 1111100111111111 ⏎` | code 1:F9FF, op, contents `0014` |

### The first program

21 + 21, at `1:0200`: `LI A0, 21`, `ADD RV0, A0, A0`, `BRK`.

```text
10 1000000000 ⏎
0 1110 ⏎   0 111 ⏎   0 10101 ⏎   ⏎
0 1 ⏎      0 101 ⏎   0 111 ⏎     0 111 ⏎
0 11001 ⏎  ⏎         ⏎           ⏎
10 1000000000 ⏎
1110 ⏎
```

Stopped is lit, with code 1:0202 selected and contents `0019`. Then look for the answer in `RV0`, which is saved at `3:0105`:

```text
1101 11 ⏎
10 100000101 ⏎
```

The lamps show data 3:0105, contents `002A`: three lamps. That took 97 presses.

### HALT

On a fresh machine: `0 ⏎`, `10 ⏎`, `1110 ⏎`. The machine halts. Now `1` lights What?, and so does everything else, until RESET. After RESET, code 1:0000 holds `0000`.

### A line gone wrong

There is no way to take back a bit. To abandon a line, press `1` until the number cannot fit, and then Enter. The machine answers What? and has done nothing.

## Deliberate omissions

Please do not add these, however kind it would be:

- Backspace, or any way to undo
- a hexadecimal display on the panel
- a command for registers
- a program already loaded
- lamps or keys that a program can use

## For testing

The book will photograph this panel during its build, so it needs a way to run it without a window, alongside the terminal:

1. press a list of keys and buttons, in order, waiting for the machine to settle after each
2. report the lamps as JSON. The sketch uses `{"bank":1,"offset":512,"cell":0,"contents":66,"code":true,"data":false,"entry":false,"run":false,"stopped":false,"what":false}`, with `cell` null for data, and everything dark in the TERMINAL position. Turning the switch should be possible in the list of keys and buttons too
3. stop a program that never ends, after a given number of instructions

## Left to the implementer

How the panel is connected to the resident monitor, how the lamps are driven, and how it looks beyond the layout above.
