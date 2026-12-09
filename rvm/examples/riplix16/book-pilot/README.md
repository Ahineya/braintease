# The book at the resident monitor

Machine-side handoff for the author of *The Ripple Machine*. The pilot uses the
three named listings in the manuscript at `6d66eb1e`. It assembles them for
`I 1:0200` and enters every word through the serial monitor's keyboard. The
guest starts when the monitor executes `G 1:0200`. Its registers therefore
include whatever the monitor left there. The book's own runner supplies the
instruction traces and its cold-register and junk-register comparisons.

## The three lessons

| Manuscript listing | Reader's experiment | Verified result |
| --- | --- | --- |
| Ch. 5, *Six times seven, assembled* | Change the final HALT to BRK followed by RET. Run, type REGS, then C. | The monitor selects the BRK at 1:0203. T2=002A, saved PC=0204. C executes RET and returns to the prompt with 1:0200 selected. |
| Ch. 18, *Ripples* | Enter eight DATA words at D 1:0000, then the code. After the picture is presented, wait for a character at D 0:0002 before BRK. | One 320×200 RGB565 picture. All 64,000 pixel values match the chapter's distance formula. A space dismisses the picture. REGS shows RV0=0000 (successful presentation), T1=0020 (space) and the stop site is 1:021F. |
| Ch. 20, *An interruption* | Change the mainline HALT to BRK. Keep the handler's IRET. | The serial output is `A*B`. The star appears between the mainline's letters. At the break at 1:0210, T2=0042 and SP=0000. With the monitor active, D 0:0016 reads 0003 (its interrupt mask) and D 0:0018 reads 0000 (its vector bank). |

In the arithmetic example, the monitor's return address survives, so continuing
into RET is useful. In *Ripples*, the mailbox CALL replaced the incoming link.
In *An interruption*, the next instruction belongs to the interrupt handler.
Both of those lessons finish at BRK. Inspect the result, then enter a new
program or run the same one again with an explicit G address.

For the picture, add the following at the old HALT. The existing `ask`
subroutine still follows this block. Its label and the CALL must be assembled
at their new addresses. Focus the serial terminal and tap Space when finished
looking at the graphics window.

```asm
        LI   T0, 2
wait_key:
        LOAD T1, R0, T0
        BEQ  T1, R0, wait_key
        BRK
```

## A coding sheet to try by hand

At any serial monitor prompt, type each line and press Return. The five W
commands deposit two loads, a multiply, BRK and RET. Each deposit selects
the next instruction slot automatically.

```text
I 1:0200
W 000E 000F 0006 0000
W 000E 0010 0007 0000
W 001A 0011 000F 0010
W 0019 0000 0000 0000
W 0014 0000 0004 0003
G 1:0200
REGS
C
```

## Run the pilot on the Mac

From the braintease repository root, use the same release build of RVM and its
assembler tools as the launcher. Python 3 runs the coding-sheet tool.

```sh
cargo build --release --locked -p rvm --bin rvm --example book_console
cargo build --release --locked --manifest-path src/ripple-asm/Cargo.toml --bins
pilot=$(mktemp -d)
python3 rvm/examples/riplix16/book-pilot/check.py --out "$pilot"
cat "$pilot/arithmetic.monitor"
python3 rvm/examples/riplix16/book_monitor.py "$pilot/picture.json" --live
```

`check.py` writes the exact hex coding sheets (`.monitor`), the three resolved
jobs, the real console transcripts and the captured RGB565 image in the chosen
folder. With no `--out`, it checks all three in a temporary directory. The live
command leaves the reader at the monitor after the visitor breaks. Type
`REGS` to inspect and `Q` to quit.

## Interface for the book checker

Give `book_monitor.py` **one resolved program object** from the format already
produced by the book's listing builder. The first code row is the entry point.
Labels and explicit origins should already be resolved to the addresses printed
on the coding sheet. Comments, source formatting and traces stay with the book.

| Field | Format |
| --- | --- |
| `code` | Array of `[bank, offset, opcode, a, b, c]` rows, in listing order. |
| `data` | Optional array of `[bank, offset, [word, ...]]` rows. |
| `input` | Optional string of serial bytes for the visitor (UTF-8 for non-ASCII text). |
| `keys` | Optional RVM input-event script in the book's JSON string format or as an array. Ticks are relative to guest entry. |

`--sheet` emits the same I, D, W and G commands a reader can type. An automated
run boots the actual serial monitor, types the deposits, and waits for the call
to reach the first instruction before supplying visitor input. It waits for
the monitor to regain control before sending each `--then` command. This keeps
the R of REGS out of programs polling the keyboard. It captures the first RGB
presentation upon request, before BRK restores the monitor display. A HALT or
a missing return to the monitor produces a failed check. Use counted STOP
for a deliberately endless listing.

```sh
python3 rvm/examples/riplix16/book_monitor.py "$pilot/arithmetic.json" --then REGS --then C
python3 rvm/examples/riplix16/book_monitor.py "$pilot/picture.json" --then REGS --frame "$pilot/ripples.png"
```

Each run uses a private temporary disk. In a separate worktree, `RIPPLE_ROOT`
can point to the checkout containing the built tools. The source of the monitor
and the manuscript are taken from the worktree running the pilot.

The [machine map and visitor reservations](../README.md#addresses-reserved-for-visitors)
cover the bank-boundary and MMU chapters. The two boundary slots are I 0:F9FE
and F9FF. D 3:0200–03FF is a whole aligned page. Both console implementations
have a regression test for those reservations.

## Captures and counted STOP

The following options belong to `book_monitor.py` in automated mode. Paths
may be absolute or relative to the caller. Each invocation starts a fresh
monitor. The outputs describe the visitor run entered by G. Later commands
such as `--then S` and `--then REGS` can inspect that run.

| Option | What it records |
| --- | --- |
| `--frame FILE` | First guest RGB presentation, as before. Use `.png` or little-endian `.rgb565`. |
| `--last-frame FILE` | Last guest RGB presentation up to BRK, RET or counted STOP. May be combined with `--frame` using different files. |
| `--text40 FILE` | Last enabled mode-2 flush. A `.txt` file has 25 lines of 40 printable cells each, including trailing spaces, with LF after each row. A `.json` file has `{"cells":[...]}` with 1,000 row-major unsigned 16-bit words, including their original character and colour bits. |
| `--stop-after N` | Execute N instructions from the entry reached by G, then send the hardware panel STOP before the next instruction. N is decimal. Zero stops before the first instruction. Interrupt-handler instructions count. Monitor startup, typing and return to the prompt are outside the count. |

A capture requires a guest presentation of the requested type. Writes made
since the last presentation do not appear on the captured screen. A counted
run requires an actual STOP. If the visitor returns or executes BRK first
(including BRK as instruction N), the check fails. Serial bytes the visitor
has yet to read at STOP are discarded before `--then` commands are typed.

Three example invocations, using the author's resolved jobs:

```sh
python3 rvm/examples/riplix16/book_monitor.py sketch.json --frame first.png --last-frame house.png
python3 rvm/examples/riplix16/book_monitor.py visitor.json --stop-after 20 --then REGS
python3 rvm/examples/riplix16/book_monitor.py hello.json --text40 hello-cells.json
```

Checked against the manuscript at `c785981e`. With its recorded arrow keys, *The sketching machine* presents
one yellow dot at (20, 50) in its first 64×64 frame. The last frame has the
completed house, 88 distinct yellow pixels. In *Two dots, allegedly*, the
first frame has one red dot at (4, 4) and the last has one green dot at (11, 4).
At 20 instructions, *A subroutine
that forgets* has `PC=0203` and `RA=0203`. *The visitor who will not leave*
has `S0=0004` (four visits) and `S1=0000` (no progress in the mainline).
These addresses assume the listings start at `I 1:0200`.

All 1,000 cells were checked for each of the three text lessons. *Hello, in the
middle* puts six letters with attribute `1A` starting at cell 497. *The paint
chart* draws the sixteen labelled colour bars. *A thousand cells in one go*
fills the page with `3B2A`.

## Which monitor to start for “Hello, in the middle”

**Start a fresh serial monitor** with `./rvm/examples/riplix16/run.command --tty`.
The same terminal becomes the text screen when the visitor selects mode 2.
Give the terminal at least 40 columns and 25 rows. The revised lesson waits
after its final STORE to cell 9. Its ending is equivalent to:

```asm
        LI   T0, 2
wait:   LOAD T1, R0, T0
        BEQ  T1, R0, wait
        BRK
```

The reader sees just yellow-on-dark-blue `RIPPLE` on row 13, starting at column
18 (row 12, column 17 when counting from zero). It stays there until the
reader taps Space in that terminal. Space alone returns to the serial prompt.
For this listing at `1:0200`, the prompt selects the BRK at `1:0216` and
`REGS` shows `T1=0020`.

The same wait and Space key worked with `run.command --text40`. That monitor
has already painted addresses and commands into the very same page. The
listing's original control value of 1 enables the display and leaves those
other cells visible around the six letters. For a clean page on **either**
monitor, change the value written to control cell 8 from 1 to **3** (enable
and clear) before drawing. This also erases the old TEXT40 monitor title and
history. BRK still returns a working prompt. All three combinations were
checked by entering the coding sheet into running Mac terminals, inspecting
the page before the keypress, and reading REGS afterward.
