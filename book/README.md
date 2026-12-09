# The Ripple Machine

The owner's manual. [OUTLINE.md](OUTLINE.md) has the plan, the settled decisions and the gaps. The text is in [manuscript.md](manuscript.md).

## Build the draft

Needs Bun, the release build of `rasm`, and the listing runner. From the repository root:

```sh
(cd src/ripple-asm && cargo build --release)
cargo build --manifest-path book/runner/Cargo.toml --target-dir target/book
bun book/prepare.ts
```

This writes `book/dist/The-Ripple-Machine-draft.html`. Rebuild the runner after changing RVM. It is a separate Cargo workspace linked against the `rvm` library, and it uses a temporary disk image, never your own.

## Listings

Every `asm` fence is assembled and run on RVM, twice: from a machine just switched on, and with junk in the registers. Whatever the book shows afterwards must be the same both times. The build stops if a program does not assemble, does not halt, has a line without a `;` comment, or does not leave the values the text promises. Labels are written `name:` and must not be instruction names.

| Line after the fence | Effect |
| --- | --- |
| `@sheet` | Show addresses and the four cells of each instruction |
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

A line `AT 1:0000 ; comment` places what follows at that code address; the first instruction listed is where the program starts. Code memory between placed pieces holds NOPs. A label in an `LI` stands for its offset.

A line `DATA 1:0200 "Hello", 10, 0 ; comment` fills data memory before the program starts. Every listing gets a blank disk of its own.

`{{bank}}`, `{{bankhex}}`, `{{last}}`, `{{lasthex}}`, `{{nearhex}}`, `{{pages}}` and `{{pixels}}` stand for figures that depend on the bank size, which is set once in `prepare.ts`.

`@characters` prints the character table, `@blanksheet 24` an empty coding sheet, and `@programs` the index of listings. A heading `# A | Title` starts an appendix. Opcodes and register numbers in any reference table are checked against `src/ripple-asm/src/types.rs`.

A `fragment` fence is laid out like a listing but not run. A `text` fence is printed as it is. `>`, `>*` and `>!` start a note, a tip and a warning.
