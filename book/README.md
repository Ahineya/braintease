# The Ripple Machine

The owner's manual. [OUTLINE.md](OUTLINE.md) has the plan, the settled decisions and the gaps. The text is in [manuscript.md](manuscript.md).

## Build the draft

Needs Bun, Python 3, the release build of the assembler, and the listing runner. The monitor driver is built automatically into `target/book-root`, which takes a minute or two the first time. From the repository root:

```sh
cargo build --release --locked --manifest-path src/ripple-asm/Cargo.toml --bins
cargo build --manifest-path book/runner/Cargo.toml --target-dir target/book
bun book/prepare.ts
```

This writes `book/dist/The-Ripple-Machine-draft.html`. Rebuild the runner after changing RVM. It is a separate Cargo workspace linked against the `rvm` library, and it uses a temporary disk image, never your own.

## Listings

Every `asm` fence is assembled and run on RVM, twice: from a machine just switched on, and with junk in the registers. Whatever the book shows afterwards must be the same both times. It is then typed into the resident monitor and run with `G`, and must give the same result there. The build stops if a program does not assemble, does not halt, has a line without a `;` comment, or does not leave the values the text promises. Labels are written `name:` and must not be instruction names.

| Line after the fence | Effect |
| --- | --- |
| `@sheet` | Show the four cells of each instruction in separate columns, not in one |
| `@press` | Press a key at the end, for programs that wait before BRK |
| `@ret` | The program ends in RET, not BRK |
| `@returns` | `C` after the BRK must return to the monitor |
| `@after T0=42 T1` | Show registers after the run; a value after `=` is checked |
| `@output "42"` | Show terminal output, checked if given |
| `@trace 1-8 T0 RA \| caption` | Show steps with the registers after each one; `all` for the whole run, and `MODE` for user or supervisor |
| `@memory 1:0100-0109=0,1,4 \| caption` | Show data memory after the run; values after `=` are checked |
| `@code 1:0000-0002` | Show code memory after the run |
| `@steps` | Show how many instructions ran |
| `@stuck` | The program must *not* halt |
| `@input "21\n"` | Type this at the terminal, and show it |
| `@keys [{"tick":1,"key":"UP","down":true}]` | Press keys on the given beats (RVM's input script format) |
| `@screen caption` | Show the last text screen or picture the program displayed |

A line `AT 1:0000 ; comment` places what follows at that code address; without it, a program starts at `1:0200`; the first instruction listed is where the program starts. Code memory between placed pieces holds NOPs. A label in an `LI` stands for its offset.

A line `DATA 1:0200 "Hello", 10, 0 ; comment` fills data memory before the program starts. Every listing gets a blank disk of its own.

`{{bank}}`, `{{bankhex}}`, `{{last}}`, `{{lasthex}}`, `{{nearhex}}`, `{{pages}}` and `{{pixels}}` stand for figures that depend on the bank size, which is set once in `prepare.ts`.

`@characters` prints the character table, `@blanksheet 24` an empty coding sheet, and `@programs` the index of listings. A heading `# A | Title` starts an appendix. Opcodes and register numbers in any reference table are checked against `src/ripple-asm/src/types.rs`.

A `panel` fence lists what is pressed on the front panel: bits, `⏎`, the buttons, and `PANEL` or `TERMINAL`, with notes after `;`. A line beginning with `>` is typed at the terminal. The lamps are drawn as they were at the end. `@continue` carries on from the previous panel figure, or `@continue caption` from that one. `@expect` takes any of `code data entry run stopped what dark at=1:0200 cell=0 contents=002A`, and `@presses 97` checks the number of presses so far.

Sessions with `@deck` have the tape recorder connected. ` ^CASSETTE` puts in a new cassette, and ` ^RECORD`, ` ^PLAY` and ` ^REWIND` press its buttons. `@deck first-42` also checks that the cassette ends up the same as the reference recording. In a `panel` fence, the same words go on lines of their own. A listing with `@tape` finds the reference recording in the recorder, with PLAY pressed.

A `session` fence is a conversation with a freshly started monitor, one typed line per line. `^STOP` or `^RESET` at the end of a line presses that button a moment later. ` ^POWER` on a line of its own switches the machine off and on, keeping its disk. `^TYPE caption` enters the whole coding sheet of that listing, and shows only that it did. `@continue` carries on from where the previous session ended. `@boot` also shows the opening screen, and `@expect text` must appear somewhere in it.

A `fragment` fence is laid out like a listing but not run. A `text` fence is printed as it is. `>`, `>*` and `>!` start a note, a tip and a warning.

## The PDF

`print.py` typesets `dist/The-Ripple-Machine.pdf` from the pages that the build has just checked, with `print.css` for the design. Chrome prints it, more than once, until the page numbers in the contents are right. It needs Python with `pypdf`, and Chrome (set `CHROME` if it is somewhere unusual).

```sh
bun book/prepare.ts && python3 book/print.py
```

The covers are `cover-front.svg` and `cover-back.svg`, in the colours and lettering of the front panel. Edit them directly.
