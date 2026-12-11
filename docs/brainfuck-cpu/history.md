# How the Brainfuck CPU grew

In July and August 2025 a Brainfuck editor turned into a computer. This file has every version of the Brainfuck and Brainfuck-macro (BFM) listings on that way: from a loop that walks to the next zero, to the processor that printed Doom's banner fourteen months later. It is made from the git history of Braintease by `build.ts`. `index.html` beside it shows the same versions with diffs.

**How to read this file.** The timeline, the measurements and the story come first and are short. “The listings” after them is long: landmarks are printed in full and the versions between them as diffs, so any version can be rebuilt. `git show <commit>:<path>` prints each one.

**Where the CPU was.**

| When | Path | What it was |
| --- | --- | --- |
| August 1–2, 2025 | `src/experiments/p-adder.bfm` | The register machine before it, with ADD and then SUB |
| August 3–9, 2025 | `src/experiments/cpu.bfm` | The CPU and its test program in one file. “cpu achieves turing-completeness” (`8f7f9214`, August 7, 08:53) is a version of this |
| August 8–9, 2025 | `src/cpu/template.ts` | The CPU without a program, for the IDE |
| Since August 9, 2025 | `src/ripple-asm/src/cpu_header.bfm` and `cpu_footer.bfm` | The CPU that the linker wraps around a program. `cpu.bfm` still exists and has not changed since |

**What the words mean.**

- **BFM** is Brainfuck with macros: `#define`, `@name` or `#name` to use one, and `{repeat(…)}`, `{if(…)}`, `{for(…)}`, `{reverse(…)}`. The IDE's name for it is the Brainfuck Advanced Language Layer System.
- A **lane** is every eighth cell. A **word** is eight cells in a row, one from each lane. From August 6, 2025 the lanes are: 0 start, 1 registers, 2 pointer, 3 code, 4 memory, 5 scratch A, 6 scratch B, 7 fast lane. Before that, lane 2 was the instruction pointer until August 5, and lanes 3 and 4 were called value and type.
- The **fast lane** is a trail of ones that ends at the current instruction. The machine finds its place by walking to the first zero.
- An **instruction** is four words: three operands and then the opcode.

**What was checked.** In December 2026 the macro versions were expanded again. Up to `cpu.bfm` they used the TypeScript expander from their own commit. The later ones used the expander of August 27, 2025, and the last one used the Rust expander. Everything then ran on a small interpreter with 16-bit cells that wrap around. The plain `.bf` files ran with 8-bit cells and without their comments, because some comments contain Brainfuck. Results are in lines that begin with “Run again in 2026”. The times are commit times, so the work itself is somewhat older than its date.

**What is not here.** The macro expanders, the assembler's generated programs, the Rust virtual machine, and the BFM files for Doom's title picture from August 2025. Those use the macro language to write assembly, not Brainfuck.

## Timeline

| # | Date | Commit | File | Lines | + / − | What happened |
| --- | --- | --- | --- | ---: | ---: | --- |
| 1 | 2025-07-24 05:10 | `706c0ed3` | smallies.bf | 5 | new | Two walks to the next zero |
| 2 | 2025-07-24 05:10 | `706c0ed3` | dup.bf | 8 | new | Copy a cell |
| 3 | 2025-07-24 05:10 | `706c0ed3` | move-n.bf | 36 | new | Move as far as a number says |
| 4 | 2025-07-24 21:42 | `50e64da3` | if-condition.bf | 20 | new | An if |
| 5 | 2025-07-24 21:42 | `50e64da3` | move-n.bf | 38 | +2 −0 | Move as far as a number says, to the left too |
| 6 | 2025-07-24 21:42 | `50e64da3` | simple-interpreter-building-block.bf | 80 | new | The first thing that executes commands |
| 7 | 2025-07-24 22:01 | `0f09437f` | simple-interpreter-building-block.bf | 75 | +4 −9 | The same, tidied |
| 8 | 2025-07-25 00:00 | `e8dae678` | macro.bf | 151 | new | The first macro library |
| 9 | 2025-08-01 23:11 | `536db813` | p-adder.bfm | 386 | new | R2 = R2 + R3 |
| 10 | 2025-08-02 01:06 | `8454e5ca` | p-adder.bfm | 406 | +112 −92 | SUB, and a switch |
| 11 | 2025-08-02 03:01 | `c7c3d32e` | dec2bin.bfm | 419 | +72 −59 | 37, divided by two |
| 12 | 2025-08-02 23:45 | `e4f8d2e0` | dec2bin.bfm | 412 | +61 −68 | It becomes a macro |
| 13 | 2025-08-03 01:54 | `e9f3a4d9` | dec2bin_and_bin2dec.bfm | 455 | +49 −6 | And back again |
| 14 | 2025-08-03 13:55 | `25bf7afb` | cpu.bfm | 549 | +116 −22 | cpu.bfm appears, with AND |
| 15 | 2025-08-03 16:51 | `bf650706` | cpu.bfm | 644 | +340 −245 | A real loop, and HALT |
| 16 | 2025-08-03 18:18 | `25bf3705` | cpu.bfm | 710 | +132 −66 | Shift left |
| 17 | 2025-08-04 01:26 | `d51b38a3` | cpu.bfm | 904 | +229 −35 | Shift right, and comparing |
| 18 | 2025-08-04 03:17 | `e4f3caff` | cpu.bfm | 953 | +57 −8 | “cpu alu done” |
| 19 | 2025-08-04 22:37 | `5a09424b` | cpu.bfm | 944 | +2 −11 | Only tidying |
| 20 | 2025-08-05 18:37 | `0b6204c8` | cpu.bfm | 1172 | +357 −129 | The first jump |
| 21 | 2025-08-06 20:38 | `57f7891a` | cpu.bfm | 1120 | +412 −464 | Lanes become one macro |
| 22 | 2025-08-07 03:13 | `f6178866` | cpu.bfm | 1397 | +478 −201 | Branches and memory |
| 23 | 2025-08-07 08:53 | `8f7f9214` | cpu.bfm | 1422 | +46 −21 | Turing-complete, by one letter |
| 24 | 2025-08-07 12:19 | `14f6047d` | cpu.bfm | 1496 | +150 −76 | Hello, Ripple |
| 25 | 2025-08-07 15:05 | `f592815c` | cpu.bfm | 1498 | +7 −5 | And a new line |
| 26 | 2025-08-08 01:40 | `903126fe` | cpu.bfm | 1520 | +81 −59 | The program moves to the top |
| 27 | 2025-08-08 02:32 | `1f42bd68` | cpu.bfm | 1526 | +10 −4 | JAL in the loop |
| 28 | 2025-08-08 23:22 | `f7edb480` | cpu.bfm | 1609 | +105 −22 | FizzBuzz |
| 29 | 2025-08-08 23:22 | `f7edb480` | template.ts | 1529 | +14 −94 | The CPU without a program |
| 30 | 2025-08-09 04:52 | `7136f85c` | template.ts | 1544 | +16 −1 | Room for MUL, DIV and MOD |
| 31 | 2025-08-09 07:01 | `c2269480` | cpu.bfm | 1610 | +1 −0 | cpu.bfm stops here |
| 32 | 2025-08-09 07:49 | `d24fee00` | cpu_header.bfm + cpu_footer.bfm | 1515 | +11 −40 | asm → obj → bfm → bf → run |
| 33 | 2025-08-09 15:16 | `0ac4afb8` | cpu_header.bfm + cpu_footer.bfm | 1546 | +32 −1 | Pointers find a mistake |
| 34 | 2025-08-09 16:47 | `f64d688a` | cpu_header.bfm + cpu_footer.bfm | 1544 | +4 −6 | SLTU, first attempt |
| 35 | 2025-08-09 20:43 | `bcb01fab` | cpu_header.bfm + cpu_footer.bfm | 1577 | +45 −12 | DIV and MOD |
| 36 | 2025-08-09 23:00 | `9e90891d` | cpu_header.bfm + cpu_footer.bfm | 1581 | +11 −7 | SLTU, done |
| 37 | 2025-08-10 19:10 | `3e4c4547` | cpu_header.bfm + cpu_footer.bfm | 1580 | +0 −1 | The breakpoint goes |
| 38 | 2025-08-10 21:54 | `b8616a06` | cpu_header.bfm + cpu_footer.bfm | 1535 | +34 −79 | MUL, and a much shorter SLT |
| 39 | 2025-08-26 16:30 | `977ab098` | cpu_header.bfm + cpu_footer.bfm | 1589 | +74 −20 | 32 registers |
| 40 | 2025-08-26 16:54 | `bab560ae` | cpu_header.bfm + cpu_footer.bfm | 1589 | +4 −4 | SLLI and SRLI |
| 41 | 2025-08-27 00:10 | `50b9ff27` | cpu_header.bfm + cpu_footer.bfm | 1588 | +8 −9 | Ten becomes nine |
| 42 | 2026-08-18 20:59 | `0d9591c3` | cpu_header.bfm + cpu_footer.bfm | 1632 | +49 −5 | Long jumps |
| 43 | 2026-08-18 22:32 | `e1443bf1` | cpu_header.bfm + cpu_footer.bfm | 1636 | +13 −9 | A piece gets a name |
| 44 | 2026-08-19 00:24 | `070310b3` | cpu_header.bfm + cpu_footer.bfm | 1638 | +2 −0 | Two more numbers |
| 45 | 2026-08-19 03:39 | `3bd55263` | cpu_header.bfm + cpu_footer.bfm | 1596 | +13 −55 | Long jumps disappear |
| 46 | 2026-10-12 22:43 | `4ad26c63` | cpu_header.bfm + cpu_footer.bfm | 1664 | +90 −22 | A host for the CPU |
| 47 | 2026-10-12 22:56 | `dcb4ce4b` | cpu_header.bfm + cpu_footer.bfm | 1695 | +67 −36 | Code across banks |
| 48 | 2026-10-13 01:51 | `45fc69a9` | cpu_header.bfm + cpu_footer.bfm | 1710 | +17 −2 | The one number `lt` got wrong |
| 49 | 2026-10-13 03:45 | `9a70a0a7` | cpu_header.bfm + cpu_footer.bfm | 1712 | +8 −6 | LI stops being an OR |
| 50 | 2026-10-13 04:29 | `32159939` | cpu_header.bfm + cpu_footer.bfm | 1749 | +73 −36 | Doom's banner |
| 51 | 2026-10-16 15:46 | `3b46ec15` | cpu_header.bfm + cpu_footer.bfm | 1307 | +151 −593 | The bits from August retire |

## Speed and size

The same two programs on every version that can take them. “Steps” are Brainfuck instructions executed and “size” is the expanded CPU with the greeting, in Brainfuck characters. The greeting is “Hello, Ripple!”, read from memory. FizzBuzz counts to 100. From `4ad26c63` on, its calls have to name the return register, so five targets were edited for those versions.

| Commit | Date | Size | Greeting | FizzBuzz |
| --- | --- | ---: | ---: | ---: |
| `903126fe` | 2025-08-08 | 846,772 | 22,592,278 | – |
| `1f42bd68` | 2025-08-08 | 846,770 | 22,404,855 | – |
| `f7edb480` | 2025-08-08 | 865,043 | – | 12,996,649,725 |
| `d24fee00` | 2025-08-09 | 846,403 | 22,318,675 | 12,996,649,725 |
| `0ac4afb8` | 2025-08-09 | 846,515 | 22,322,004 | 12,996,796,580 |
| `f64d688a` | 2025-08-09 | 845,893 | 22,322,004 | 12,996,796,580 |
| `bcb01fab` | 2025-08-09 | 856,803 | 22,322,004 | 12,996,796,580 |
| `9e90891d` | 2025-08-09 | 856,250 | 22,322,004 | 12,996,830,178 |
| `3e4c4547` | 2025-08-10 | 856,250 | 22,322,004 | 12,996,830,178 |
| `b8616a06` | 2025-08-10 | 917,639 | 22,322,004 | 13,875,714,564 |
| `977ab098` | 2025-08-26 | 1,432,263 | silent | silent |
| `bab560ae` | 2025-08-26 | 1,432,263 | silent | silent |
| `50b9ff27` | 2025-08-27 | 1,432,039 | 38,398,036 | 16,268,948,804 |
| `0d9591c3` | 2026-08-18 | 1,816,855 | 38,398,006 | 16,268,943,228 |
| `e1443bf1` | 2026-08-18 | 1,816,855 | 38,398,006 | 16,268,943,228 |
| `070310b3` | 2026-08-19 | 1,816,855 | 38,398,006 | 16,268,943,228 |
| `3bd55263` | 2026-08-19 | 1,432,063 | 38,398,036 | 16,268,948,804 |
| `4ad26c63` | 2026-10-12 | 1,565,818 | 32,414,657 | 20,419,061,609 |
| `dcb4ce4b` | 2026-10-12 | 3,043,382 | 36,415,406 | 21,477,504,478 |
| `45fc69a9` | 2026-10-13 | 3,044,202 | 36,423,566 | 21,479,641,558 |
| `9a70a0a7` | 2026-10-13 | 2,973,743 | 35,810,498 | 21,307,514,935 |
| `32159939` | 2026-10-13 | 1,947,804 | 35,021,888 | 20,501,423,286 |
| `3b46ec15` | 2026-10-16 | 8,828,861 | 37,642,538 | 17,954,779,556 |

## The story

### Plain Brainfuck (July 24, 2025)

The editor is a day old and already has an interpreter. The first experiments are plain Brainfuck with comments, saved as files next to the editor's source. The first three arrived in one commit, so git can't say which was written first. The order here goes from the smallest to the one that uses the others' tricks.

**1. Two walks to the next zero** · 2025-07-24 05:10 · `706c0ed3` “A lot of stuff” · `src/experiments/smallies.bf`

Two one-line loops that walk right until they meet a zero. One takes 1 from every cell on the way and the other clears them. Walking along a trail until it ends is the trick the whole CPU will stand on.

*Run again in 2026:* On an empty tape both loops are skipped, as they should be.

**2. Copy a cell** · 2025-07-24 05:10 · `706c0ed3` “A lot of stuff” · `src/experiments/dup.bf`

Brainfuck can only move a value, so copying means moving it into two cells and moving one of them back. The same three-cell pattern is still in today's CPU as `copy_to_A` and `copy_to_B`.

*Run again in 2026:* Copies 2, then cleans up after itself.

**3. Move as far as a number says** · 2025-07-24 05:10 · `706c0ed3` “A lot of stuff” · `src/experiments/move-n.bf`

The pointer can only move by a distance written in the program. Here the distance is in a cell: lay a trail of ones that long, then follow it to the end and clean it up. This is indirect addressing. It comes back as the fast lane and as the pointer lane.

*Run again in 2026:* With 8-bit cells, the second experiment starts from −1 and so jumps 255 cells. The pointer ends at cell 264.

**4. An if** · 2025-07-24 21:42 · `50e64da3` “bf experiments” · `src/experiments/if-condition.bf`

A loop that clears its own condition runs at most once. The comments explain it as pseudocode, down to where the pointer must be at the end. The same commit has `carrying-one.bf`, which is an empty file. It stayed empty until it was deleted on August 5.

**5. Move as far as a number says, to the left too** · 2025-07-24 21:42 · `50e64da3` “bf experiments” · `src/experiments/move-n.bf`

The same trail, laid in the other direction. One line is the mirrored trail, and the other repeats the original so that the pointer goes there and back.

**6. The first thing that executes commands** · 2025-07-24 21:42 · `50e64da3` “bf experiments” · `src/experiments/simple-interpreter-building-block.bf`

The tape holds a program: operands 2 and 3, and then command 2, which means add. The code finds the command, decodes it with nested ifs, does the addition, carries the result to a results area and goes back for the next command. It calls this position the backwards program counter. Everything after this is an answer to what was awkward here.

*Run again in 2026:* Leaves 5 in cell 11. A copy that keeps the comments doesn't work, because `[5]` and the dots in them are Brainfuck too.

**7. The same, tidied** · 2025-07-24 22:01 · `0f09437f` “Lanes coloring” · `src/experiments/simple-interpreter-building-block.bf`

Nineteen minutes later only comments have changed. The commit itself matters more: it teaches the debugger to colour the tape in **lanes**, so that every fifth cell, say, belongs together. The next program is laid out that way.

### A macro language (July 24–26, 2025)

At 23:35 the same evening the IDE gets a macro expander: `#define`, `@name` to use a macro, and `{repeat(n, …)}`. The name came later. On August 26 the About box calls the language the **Brainfuck Advanced Language Layer System**. On July 26 `doc/vm_arch.md` describes the machine to aim at: 16 bits, eight registers, R0 always zero, only load and store touch memory. It is written for hardware and ends with “This is what a sane person would implement in Brainfuck”.

**8. The first macro library** · 2025-07-25 00:00 · `e8dae678` “Macro decorations” · `src/services/macro.bf`

Twenty-five minutes after the expander there are 57 macros, with documentation. Some are for everyone, such as `clear`, `set`, `copy` and `print`. Others are already for a machine: five lanes, words, and commands called `nop`, `add_cmd`, `sub_cmd`, `jmp_cmd` and `jz_cmd`. Eight of them are in today's CPU unchanged: `clear`, `inc`, `dec`, `next`, `prev`, `right`, `left` and `set`.

*Run again in 2026:* Prints “Hello World!” and a new line.

### One register machine (August 1–2, 2025)

After five days of work on the debugger and the macro language comes the first real machine. It has eight lanes. A word is eight cells side by side, one from each lane: start, register, instruction pointer, value, type, two scratch cells and the fast lane. The fast lane is a trail of ones that ends at the current instruction, so the machine finds its place by walking to the first zero.

**9. R2 = R2 + R3** · 2025-08-01 23:11 · `536db813` “Stuff” · `src/experiments/p-adder.bfm`

Eight registers, instructions of four words, and one opcode that works: add. The main loop fetches both registers, adds them, finds the destination and stores the result there. After one instruction it stops: “One operation finished. Let's chill forever”. Getting a value into a register was worth capitals: “AND WE MOVED VALUE IN THE REGISTER!!!!”.

*Run again in 2026:* 4 + 2 = 6, in R2, after 11,161 Brainfuck steps.

**10. SUB, and a switch** · 2025-08-02 01:06 · `8454e5ca` “Fixes” · `src/experiments/p-adder.bfm`

Two hours later the body of add is split into steps with names: fetch, operate, find the destination, store. Subtraction then needs only its own arithmetic. Nested ifs become `@switch` and `@case`, and the CPU still decodes its opcodes with them. (A case ignores the number it is given. Only the order counts.)

*Run again in 2026:* 4 − 2 = 2, in R1.

### Numbers into bits (August 2–3, 2025)

AND, OR and shifts need bits, and a cell is just a number. These files keep the whole machine on top as a library and use the bottom as a workbench for one problem.

**11. 37, divided by two** · 2025-08-02 03:01 · `c7c3d32e` “Saving files” · `src/experiments/dec2bin.bfm`

Divide by two, keep the remainder, repeat. The division is one line with the comment “This monstrosity is divmod algo”. The open question is written down too: “TODO: HERE figure out how the fuck to move modulo to the correct binary place”. The last comment already shows the answer it should give, 0010 0101.

*Run again in 2026:* As committed, it finds the lowest bit, leaves 18 in the wrong word and stops.

**12. It becomes a macro** · 2025-08-02 23:45 · `e4f8d2e0` “Macro system v2” · `src/experiments/dec2bin.bfm`

The TODO is solved with a trail of ones again: each bit goes to the first free place and shortens the trail. The conversion is now `dec2bin(lane)`. It chooses the lane with `{if(…)}`, which came with the second version of the macro language in this very commit.

*Run again in 2026:* As committed, four small slips (`{if (` with a space, twice, and `@lane_end` and `@lane_start` where the parameters were meant) make every bit come out as 1. With those corrected it gives the right bits for both 163 and 37.

**13. And back again** · 2025-08-03 01:54 · `e9f3a4d9` “More stuff” · `src/experiments/dec2bin_and_bin2dec.bfm`

Now `bin2dec` too. It puts the powers of two beside the bits with `{for(v in {reverse(…)})}`, another addition of that night, and adds up those that have a one. The test at the end is called “Operation ‘nothing changed’”.

*Run again in 2026:* 163 goes to bits and back and is 163 again. It takes 317,209 steps to change nothing.

### The CPU (August 3–7, 2025)

The adder and the conversion become one file, `src/experiments/cpu.bfm`. In four days it goes from one AND to a machine that can loop.

**14. cpu.bfm appears, with AND** · 2025-08-03 13:55 · `25bf7afb` “thingies” · `src/experiments/cpu.bfm`

The main loop of the adder is back and the bits are put to work. `alu_and` converts both operands, goes along the sixteen places with a switch on 0, 1 or 2 ones, and converts the result back. Of the 149 macros in this file, 44 are in today's CPU unchanged.

*Run again in 2026:* 37 & 172 = 36, as its comment expects. 392,350 steps.

**15. A real loop, and HALT** · 2025-08-03 16:51 · `bf650706` “Update cpu” · `src/experiments/cpu.bfm`

Until now the machine stopped forever after one instruction. Now word zero holds a state, RUNNING or HALT, and the loop goes on until HALT is executed. OR and XOR join. Macros can have several lines without backslashes since 16:34 that day, so nearly every line of the file is touched. Turn on “Ignore spacing” to see what really changed.

*Run again in 2026:* Two instructions in a row for the first time: 37 XOR 172, minus 37, is 100. The comment in the file says 100 as well.

**16. Shift left** · 2025-08-03 18:18 · `25bf3705` “SL opcode” · `src/experiments/cpu.bfm`

To shift, move every bit one place along, as many times as asked. The first `// MARK:` headings split the file into chapters, and operations are now sorted by how many registers they read.

*Run again in 2026:* 65535 << 1 = 65534, in 104 million steps. Converting 65535 to bits is expensive when division is counting.

**17. Shift right, and comparing** · 2025-08-04 01:26 · `d51b38a3` “SLT, SLTU” · `src/experiments/cpu.bfm`

SR, SLT and SLTU. A signed comparison first has to look at the signs, so SLT takes both numbers to bits, compares the top ones, and only then compares the rest. There is a warning beside its helper: “NEVER! NEVER CALL THIS ONE DIRECTLY WITHOUT CHECKING THAT B IS 0!”

*Run again in 2026:* −2 < 3 is true. 65 million steps, and some bits are left behind in the scratch lane.

**18. “cpu alu done”** · 2025-08-04 03:17 · `e4f3caff` “cpu alu done” · `src/experiments/cpu.bfm`

Seven instructions that carry a number inside them: ADDI, ANDI, ORI, XORI, LI, SLI and SRI. They reuse the arithmetic that is there, so this step is small. LI is done as an OR with nothing, which will be noticed fourteen months later.

*Run again in 2026:* 9 >> 1 = 4.

**19. Only tidying** · 2025-08-04 22:37 · `5a09424b` “Somehow works” · `src/experiments/cpu.bfm`

The instruction table moves out of the file and a few empty lines go. “Somehow works”, says the commit, about source maps in the macro expander.

**20. The first jump** · 2025-08-05 18:37 · `0b6204c8` “Macro expander v3” · `src/experiments/cpu.bfm`

The biggest rebuild. Registers get their own zone of twenty words, and PC, PCB, RA and RAB live in it: the machine now knows where it is and where to return to. Programs are cut into banks. The separate instruction pointer disappears, because the end of the fast lane already says the same thing. Its lane becomes a pointer that can walk to any word. JAL has to rebuild the fast lane to the new address, four cells for each instruction.

*Run again in 2026:* The jump lands past the instruction behind it, and 1 is in RA.

**21. Lanes become one macro** · 2025-08-06 20:38 · `57f7891a` “thingies” · `src/experiments/cpu.bfm`

`@lane_sA … @lane_sA_end` becomes `@lane(@L_SA, …)`, so a forgotten return is no longer possible. One exception is confessed in place: “Bad Pavlo, starts at sA, ends at sB”. JAL takes its address from the instruction, and the new JALR takes it from registers.

**22. Branches and memory** · 2025-08-07 03:13 · `f6178866` “Stuff and cpu” · `src/experiments/cpu.bfm`

BEQ, BNE, BLT, BGE, LOAD and STOR, all in one night commit. Memory is lane 4, right beside the code. `lt` is introduced as “this abomination works ONLY in sA”. The PC now counts. On paper every piece of a complete computer is here. A program can finally be written with `@cmd`, one line for each instruction.

*Run again in 2026:* LOAD empties the memory cell it reads. The loop in the next step's comments runs away in this version and never stops.

**23. Turing-complete, by one letter** · 2025-08-07 08:53 · `8f7f9214` “cpu achieves turing-completeness” · `src/experiments/cpu.bfm`

The commit says “cpu achieves turing-completeness”, and here is what it took. JAL and JALR save the return address, and they were reading it from the wrong register: `@goto_PCB` instead of `@goto_PC`. Deleting the **B** makes loops work. LOAD now gives back what it reads, STOR clears the right cell, and a bank grows to 16,384. The proof is still in the file, commented out under the last test: a loop that counts R3 down from 5 and R8 up.

*Run again in 2026:* With that loop uncommented, R3 = 0 and R8 = 5 after 5.3 million steps. In the version before it, the same loop never ends. With only the letter B deleted there, it works.

### It speaks (August 7–9, 2025)

A machine that can loop can run programs. Within two days it has printed a greeting, got an assembler and played FizzBuzz.

**24. Hello, Ripple** · 2025-08-07 12:19 · `14f6047d` “Good fixes” · `src/experiments/cpu.bfm`

Writing to memory cell 0 prints a character, and cell 1 is set when it is done. Every Ripple since has kept that. The program goes through a string in memory with LOAD, BNE, ADDI, STOR and JALR. Constants are now written with `#`, as `#L_SA`, which was added to the macro language an hour and a half earlier.

*Run again in 2026:* Prints “Hello, Ripple”. 21.7 million steps for 13 letters.

**25. And a new line** · 2025-08-07 15:05 · `f592815c` “Feature-chan works ^_^” · `src/experiments/cpu.bfm`

`ENDL` goes at the end of the string. Three of the changed lines only write numbers in hex or constants with `#`.

**26. The program moves to the top** · 2025-08-08 01:40 · `903126fe` “rnd + fix microcode jump pc calculation” · `src/experiments/cpu.bfm`

The program is now a macro of its own at the start of the file, and the CPU is below it. The assembler, written the evening before, needs a place to put its output. Jumps used to land one instruction early to make up for the step that follows. Now they raise a flag that cancels the step, so branch distances are counted from the branch itself.

*Run again in 2026:* “Hello, Ripple!”, with an exclamation mark.

**27. JAL in the loop** · 2025-08-08 02:32 · `1f42bd68` “Fix bugs” · `src/experiments/cpu.bfm`

A small one. The loop uses JAL with a number instead of an address kept in R4, and strings start after the two cells that belong to the output.

**28. FizzBuzz** · 2025-08-08 23:22 · `f7edb480` “Assembly auto-compilation” · `src/experiments/cpu.bfm`

The assembler's FizzBuzz is pasted in: 78 instructions with functions, remainders and printing of numbers. Calls show that RA held the address of the call itself: “Here is the bug! We need to put +1 here!” BRK stops the debugger. The file still holds both the program and the machine.

*Run again in 2026:* Counts to 100 correctly. 13 billion Brainfuck steps.

**29. The CPU without a program** · 2025-08-08 23:22 · `f7edb480` “Assembly auto-compilation” · `src/cpu/template.ts`

The same commit also puts the CPU into `template.ts`, cut in two where the program was. The IDE can now assemble, expand and run in one go. The first line gives the machine's instructions a name, and the initials are no accident.

**30. Room for MUL, DIV and MOD** · 2025-08-09 04:52 · `7136f85c` “Assembler and linker fully work in UI” · `src/cpu/template.ts`

Six opcodes get numbers. All of them just stop in the debugger for now.

**31. cpu.bfm stops here** · 2025-08-09 07:01 · `c2269480` “savepoint” · `src/experiments/cpu.bfm`

One empty line is the last change this file ever got. It is still in the repository, and it still counts to 100. From here on the CPU lives with the assembler.

### Part of a toolchain (August 9–27, 2025)

The tools are being rewritten in Rust, and the linker needs the CPU to wrap programs in. From now on it is two files, `cpu_header.bfm` and `cpu_footer.bfm`, and the program goes between them. Here they are shown as one listing. On August 9 the C compiler starts too, and it finds the CPU's remaining mistakes.

**32. asm → obj → bfm → bf → run** · 2025-08-09 07:49 · `d24fee00` “asm -> obj -> bfm -> bf -> run peepeeline works” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

“peepeeline works”. This is the first template from August 8, one evening old, so the six reserved opcodes are missing for a few hours.

*Run again in 2026:* Prints the greeting and plays FizzBuzz, as does every version below unless it says otherwise.

**33. Pointers find a mistake** · 2025-08-09 15:16 · `0ac4afb8` “Pointers, array access, strings” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

The day the C compiler learned pointers, arrays and strings. Two steps were missing around the memory pointer, one while laying it out and one before walking back, and both are added. The reserved opcodes are back.

**34. SLTU, first attempt** · 2025-08-09 16:47 · `f64d688a` “Structs, ifs, arrays, and a lot of other shit without which even other shit won't work” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

Unsigned comparison is switched to the newer `lt`. It is undone in the next version and done properly in the one after.

**35. DIV and MOD** · 2025-08-09 20:43 · `bcb01fab` “Fix A LOT OF ISSUES” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

`divmod`, written to find the bits of 37, becomes two real instructions. The same commit makes `template.ts` read these two files, so there is one CPU again.

**36. SLTU, done** · 2025-08-09 23:00 · `9e90891d` “I killed myself today, For second life replay” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

`lt` now cleans up after itself and SLTU can use it. A `$` is forgotten in the branch code. It is a breakpoint.

**37. The breakpoint goes** · 2025-08-10 19:10 · `3e4c4547` “Fix issues, make new bugs, usual developer shit” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

One line.

**38. MUL, and a much shorter SLT** · 2025-08-10 21:54 · `b8616a06` “More fixes” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

Multiplication completes the instruction set. SLT no longer looks at bits: it adds 0x8000 to both numbers and compares them without signs. With its two helpers gone that is 64 lines fewer, and the comment needs one to say why: “Unsigned comparison is the same as signed minus bias”.

*Run again in 2026:* FizzBuzz takes 7% more steps than before.

**39. 32 registers** · 2025-08-26 16:30 · `977ab098` “Upgrade bf rvm” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

The Rust virtual machine, written in the meantime, has moved on. The Brainfuck one catches up with 32 registers, their names, and banks of 64,000. These are the numbers the Ripple manual gives.

*Run again in 2026:* Silent. The zone before the program is one instruction too long, so nothing runs where it should.

**40. SLLI and SRLI** · 2025-08-26 16:54 · `bab560ae` “Moo” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

Two opcodes get the names the assembler uses.

*Run again in 2026:* Still silent.

**41. Ten becomes nine** · 2025-08-27 00:10 · `50b9ff27` “Tutorials” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

`REG_ZONE_CW` goes from 10 to 9, and the CPU works again. This is the one the IDE's tutorials use, and the last version of 2025.

*Run again in 2026:* Speaks again. Every step through the register zone is longer, so the greeting costs 38 million steps instead of 22.

### A year later (August 18–19, 2026)

The repository wakes up on its way to an operating system. The CPU gets one evening.

**42. Long jumps** · 2026-08-18 20:59 · `0d9591c3` “Update test suite and add long jumps to bfm implementation” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

Since the first jump there was a comment: “HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!”. Now it is done, with three loops inside each other.

**43. A piece gets a name** · 2026-08-18 22:32 · `e1443bf1` “Tiny refactor” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

Copying the fast lane to the pointer lane is taken out into its own macro.

**44. Two more numbers** · 2026-08-19 00:24 · `070310b3` “LOADC AND STORC” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

LOADC and STORC get opcode numbers here. They work only in the Rust machine.

**45. Long jumps disappear** · 2026-08-19 03:39 · `3bd55263` “Ripple OS successful boot” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

NOP gets an opcode of its own, so that an empty instruction is HALT. The same commit takes out the long jumps, seven hours after they came, and puts the old comment back. It is called “Ripple OS successful boot” and says nothing about this, so it may have been an accident. They are written again on October 12.

### Doom, in Brainfuck (October 12–16, 2026)

The last goal is absurd: run the C compiler's Doom on the CPU written in macros. A Rust program hosts the Brainfuck and gives it a terminal, graphics, a clock and storage. The comments change their tone here too. They explain and warn, and nobody swears any more.

**46. A host for the CPU** · 2026-10-12 22:43 · `4ad26c63` “Brainfuck VM host” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

The host can see loads and stores. Programs can start anywhere. JAL saves the return address in the register it is told to, or nowhere if that is R0, as the Rust machine does. R0 is made zero after each instruction.

*Run again in 2026:* The old FizzBuzz gets stuck, because its calls rely on RA always being set. With the calls changed to say RA, it works.

**47. Code across banks** · 2026-10-12 22:56 · `dcb4ce4b` “Brainfuck host improvements; Brainfuck CPU cross-bank code support” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

Long jumps are back, and a program can also walk from the end of one bank into the next. The comment explains what the cells can't hold: a bank times four is more than 65,535, so it has to be done with loops.

**48. The one number lt got wrong** · 2026-10-13 01:51 · `45fc69a9` “And more perf” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

`lt`, the abomination from the night before turing-completeness, gets a guard for the one number it was wrong about, and proper documentation.

**49. LI stops being an OR** · 2026-10-13 03:45 · `9a70a0a7` “Optimizations aimed at large codebase like Doom” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

Loading a constant used to take it to bits, OR it with nothing and put it together again. Now it is moved. This had been so since “cpu alu done”.

**50. Doom's banner** · 2026-10-13 04:29 · `32159939` “Even more perf to reach Doom banner output” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

Branches stay inside a bank, so they no longer rebuild the fast lane from the beginning. They lengthen or shorten it by the difference. This took the CPU as far as printing Doom's banner, as the commit says. It is also the last version in which all the arithmetic is written by hand.

*Run again in 2026:* The greeting takes 35.0 million steps.

**51. The bits from August retire** · 2026-10-16 15:46 · `3b46ec15` “Traits in rfl. More apps in fuzix” · `src/ripple-asm/src/cpu_header.bfm` + `src/ripple-asm/src/cpu_footer.bfm`

The bitwise operations, shifts, division and memory access are now generated by a Rust program, as plain Brainfuck. `dec2bin`, `bin2dec` and `divmod` go, fourteen months after 37 was first divided by two. So do “What the fuck is this sorcery?” and 444 lines more than were added. What stays is the frame: lanes, words, the fast lane, the switch, and those first macros for `clear` and `set`. Nothing has changed here since.

*Run again in 2026:* The greeting and FizzBuzz still work. The machine is now 8.8 million characters of Brainfuck.

## The listings

Every version, in the same order and with the same numbers. Landmarks are complete. The others are diffs against the version named in the heading. To see any of them complete, use the `git show` command under its heading.

### 1. Two walks to the next zero

`git show 706c0ed3:src/experiments/smallies.bf`

````brainfuck
// Move right to the next 0 cell — decrementing every cell in between
[->]

// Move right to the next 0 cell — zeroing every cell in between
[[-]>]
````

### 2. Copy a cell

`git show 706c0ed3:src/experiments/dup.bf`

````brainfuck
++

// Dup value to the next cell. Uses 3 cells, A as input, B as dup, C as scratch
[->+>+<<]
>>[-<<+>>]<<

// Cleanup
[-]>[-]<
````

### 3. Move as far as a number says

`git show 706c0ed3:src/experiments/move-n.bf`

````brainfuck
// First cell is zero cell marker
>

// New experiment. Set up counter to the value corresponding to how far to the right we want to jump
// To jump from the cell 1 to cell 5, we need to jump over three cells.
+++

[
// Move to the next empty value and put 1 there
[>]+

// Move back to 0 cell
[<]

// Move back to the counter and decrement it
>-
]

// Move one cell after the counter
>

// Move towards the end of the trail of ones, and clean the ones
[->]

// We are in the cell 5








-[[>]+[<]>-]>[->]

>++[-[+>]+[<]>-]>[[-]>]
````

### 4. An if

`git show 50e64da3:src/experiments/if-condition.bf`

````brainfuck
//+ // Start on cell that has a one in it. This cell is our condition — 0 for false, non-zero for true
[
  // If current cell is nonzero, then

  // Do some stuff on the right and return to the current cell
  // Let's just move right, increment something, and get back
  >>> // Move right 3 cells
  + // Increment it
  <<< // Mandatory move back to the cell containing the condition

  [-] // Zero it out, so we can exit the loop
]

>>> // Move right three cells again to rest on the cell we incremented

// So basically we made
// if (currentCell)
//   doWork()
//
// move(+3)
````

### 5. Move as far as a number says, to the left too

`git show 50e64da3:src/experiments/move-n.bf`

Changes since 3 (`706c0ed3`):

````diff
@@ -28,5 +28,7 @@
 
 
+-[[>]+[<]>-]>[->]
 
+[[<]+[>]<-]<[-<]
````

### 6. The first thing that executes commands

`git show 50e64da3:src/experiments/simple-interpreter-building-block.bf`

````brainfuck
// Tape setup
// Let's fill commands data
+ // 1: nop command
>
++ // Operand 1
>
+++ // Operand 2
>
++ // 2: Add command

// So now we have a stack. [nop, 2, 3, add]

<<< // Move pointer to cell 0 for easier goto() with absolute addressing

// Let cell 7 contain total number of commands, we call it PBC — backwards program counter. It is required that BPC has two 0 cells on the left
>>>>>>> // goto(BPC) // TODO: Needed for the compiler
++ // poke(BPC, 2)
<<<<<<< // goto(0)

// Main loop
>>>>>>> // goto(BPC)
[ // Loop until we have no commands

  // Go to the next non-zero command on the left
  << // goto(BPC-2), a second zeroed cell to the left

  // Go to the leftmost non-zero cell
  +[<[>-]>[-<+>]<]<

  // Command executor here
  -[ // This will not execute if the current command was 1, and will in other cases. Essentially our nop operation. The case of if(>1)

   -[ // This will not execute if the current command was 1 or 2. So this is the case of (>2). Not necessary here, but nice to have
       [-]
    ]

    // -- EXECUTING COMMAND 2(Add) --

    // This will execute if > 1, so 2
    // And 2 is our addition operation
    // Addition cell will be a cell on the right to the current command cell. Let's call it "anchor" cell.
    > // goto(anchor)

    // Move to the first operand
    << //goto(anchor - 2)

    [>>+<<-] // Move to the cell on the right of the first operand, increment it, move to operand, decrement it, repeat

    >> //goto(anchor)
    <<< // goto(anchor - 3) — the second operand

    [>>>+<<<-]

    >>> // goto(anchor)

    < // goto(command_cell)

    // -- END OF EXECUTING COMMAND 2(Add) --

    [-]
  ]

  > goto(anchor)
  // It contains the result of the command. So here we can do work based on it. For now let's just zero it.
  //[-]
  // Actually no, let's do one more building block.

  // We know that BPC is at the address 7 now. So if we move 7 cells to the right, it is safe to say we will overshoot BPC

  // Now we know the relative offset needed to move our anchor here
  [->>>>>>>+<<<<<<<] // poke(result_stack_top, peek(anchor))


  // We guaranteed that there are no non-zero cells between commands stack and BPC, so:
  +[>[<-]<[->+<]>]> // Go to BPC
  - // Decrement [5]
]

// So now we can go to the top of the result stack and halt
+[>[<-]<[->+<]>]>
````

### 7. The same, tidied

`git show 0f09437f:src/experiments/simple-interpreter-building-block.bf`

Changes since 6 (`50e64da3`):

````diff
@@ -13,6 +13,6 @@
 <<< // Move pointer to cell 0 for easier goto() with absolute addressing
 
-// Let cell 7 contain total number of commands, we call it PBC — backwards program counter. It is required that BPC has two 0 cells on the left
->>>>>>> // goto(BPC) // TODO: Needed for the compiler
+// Let cell 7 contain total number of commands, we call it PBC — backwards program counter. It is required thaat BPC has two 0 cells on the left
+>>>>>>> // goto(BPC)
 ++ // poke(BPC, 2)
 <<<<<<< // goto(0)
@@ -23,10 +23,9 @@
 
   // Go to the next non-zero command on the left
-  << // goto(BPC-2), a second zeroed cell to the left
+  << // goto(BPC-2), secondzeroed cell to the left
 
   // Go to the leftmost non-zero cell
   +[<[>-]>[-<+>]<]<
 
-  // Command executor here
   -[ // This will not execute if the current command was 1, and will in other cases. Essentially our nop operation. The case of if(>1)
 
@@ -35,6 +34,4 @@
     ]
 
-    // -- EXECUTING COMMAND 2(Add) --
-
     // This will execute if > 1, so 2
     // And 2 is our addition operation
@@ -56,7 +53,5 @@
     < // goto(command_cell)
 
-    // -- END OF EXECUTING COMMAND 2(Add) --
-
-    [-]
+    [-] // This will zero the fuck out of our anchor
   ]
````

### 8. The first macro library

`git show e8dae678:src/services/macro.bf`

````brainfuck
// ===== BASIC OPERATIONS =====

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}

// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)
#define zero @clear

// ===== MEMORY OPERATIONS =====

// Move value n cells to the right (destructive)
#define move(n) [-@next(n)+@prev(n)]

// Copy value n cells to the right (non-destructive)
#define copy(n) [-@next(n)+>+@prev(n)<]@next(n)[-@prev(n)+@next(n)]@prev(n)

// Swap current cell with next cell
#define swap >[-<+>]<[->+<]

// ===== LANE OPERATIONS (for your 5-lane architecture) =====

#define nextword @next(5)
#define prevword @prev(5)
#define lane(n) @next(n)
#define tolane(n) @lane(n)

// Go to specific lane from lane 0
#define value_lane      // Already at lane 0
#define type_lane @next(1)
#define jump_lane @next(2)
#define nav_lane @next(3)
#define scratch_lane @next(4)

// Return to lane 0 from any lane (uses nav lane)
#define reset_lane @nav_lane[-]@prev(3)+@next(3)@prev(3)[@prev(1)]

// ===== ARITHMETIC =====

// Add value from next cell to current cell
#define add_next >[-<+>]

// Subtract value from next cell from current cell
#define sub_next >[-<->]

// Multiply current cell by n (destroys current cell)
#define mul(n) [->{repeat(n, +)}<]>[-<+>]

// Set cell to specific value
#define set(n) @clear @inc(n)

// ===== CONTROL FLOW HELPERS =====

// If current cell is non-zero, execute then clear
#define if [
#define endif @clear]

// While current cell is non-zero
#define while [
#define endwhile ]

// Basic loop n times (requires empty cell to the right)
#define loop(n) @inc(n)[@dec(1)
#define endloop ]

// ===== COMMON PATTERNS =====

// Print ASCII character
#define print(c) @set(c).@clear

// Print newline
#define newline @print(10)

// Print space
#define space @print(32)

// Store value in cell n (from current position)
#define store(n) @copy(n)@clear

// Load value from cell n (to current position)
#define load(n) @clear@next(n)@copy(-n)@prev(n)

// ===== STACK OPERATIONS =====
// Assumes stack grows to the right, SP at fixed position

#define push >[-]<[->+<]>>
#define pop <<[->>+<<]>

// ===== STRING/OUTPUT MACROS =====

// Print "Hello World!"
#define hello_world @print(72)@print(101)@print(108)@print(108)@print(111)@space@print(87)@print(111)@print(114)@print(108)@print(100)@print(33)@newline

// ===== ADVANCED PATTERNS =====

// Find next zero cell to the right
#define find_zero [>]

// Find next non-zero cell to the right
#define find_nonzero [>]<[>>]

// Boolean NOT (0->1, non-zero->0)
#define not @inc(1)[@clear@dec(1)]

// Compare with next cell (result in current: 0 if equal, non-zero otherwise)
#define compare >[-<->]

// ===== DEBUG HELPERS =====

// Mark current position with value 255 (useful for debugging)
#define mark @set(255)

// Create a "breakpoint" (infinite loop)
#define break @inc(1)[]

// ===== YOUR VM HELPERS =====

// For your command-based VM
#define nop @set(1)
#define add_cmd @set(2)
#define sub_cmd @set(3)
#define jmp_cmd @set(4)
#define jz_cmd @set(5)

// Push command with two operands
#define cmd(op, a, b) @set(op)>@set(a)>@set(b)>

// ===== MATH OPERATIONS =====

// Increment by 10 (faster than inc(10))
#define inc10 ++++++++++

// Common small increments
#define inc2 ++
#define inc3 +++
#define inc4 ++++
#define inc5 +++++

// Powers of 2
#define pow2(n) @set(1){repeat(n, @add_next@copy(1))}@clear


// ====== Program ======

@set(65)

@hello_world
````

### 9. R2 = R2 + R3

`git show 536db813:src/experiments/p-adder.bfm`

````brainfuck
// ===== BASIC OPERATIONS =====

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}

#define nop +-

// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, execute then clear
#define if [
#define endif @clear]

// While current cell is non-zero
#define while [
#define endwhile ]

// Basic loop n times
#define loop(n) @clear @inc(n)[@dec(1)
#define endloop ]

// ===== ADVANCED PATTERNS =====

// Find next zero cell to the right
#define find_zero [>]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) []
#define halt @break

// MARK: ====== Program defines ======

#define LANES_COUNT 8

#define L_START 0

// [R0-R7]
#define L_REG 1

#define L_IP 2

#define L_VALUE 3
#define L_TYPE 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// FASTLANE is always the last lane

// Think about the following three
#define L_STACK 8
#define L_SP 9
#define L_MEM 10

#define nextword @next(@LANES_COUNT)
#define prevword @prev(@LANES_COUNT)
#define lane(n) @next(n)

// TODO: Would be cool to have macro generation
#define lane_value @lane(@L_VALUE)
#define lane_value_end {repeat(@L_VALUE, <)}

#define lane_type @lane(@L_TYPE)
#define lane_type_end {repeat(@L_TYPE, <)}

#define lane_ip @lane(@L_IP)
#define lane_ip_end {repeat(@L_IP, <)}

#define lane_reg @lane(@L_REG)
#define lane_reg_end {repeat(@L_REG, <)}

#define lane_sA @lane(@L_SCRATCH_A)
#define lane_sA_end {repeat(@L_SCRATCH_A, <)}
#define lane_sB @lane(@L_SCRATCH_B)
#define lane_sB_end {repeat(@L_SCRATCH_B, <)}

#define fastlane @nextword <
#define fastlane_end > @prevword

#define goto_nonzero_left +[<[>-]>[-<+>]<]<
#define goto_nonzero_right +[>[<-]<[->+<]>]>

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define fillword(type, value, ftl) @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword

#define move_l [-@prevword+@nextword]@prevword
#define move_r [-@nextword+@prevword]@nextword

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fastlane \
  @goto_zero_left_lane \
  @fastlane_end

// To make sure it always works: go to start, and then go to IP from the left
// Think about marking macros as non-returning to lane 0
#define goto_ip_slow @goto_start @lane_ip @goto_nonzero_right_lane
#define goto_ip @goto_start @nextword @fastlane @goto_zero_right_lane @fastlane_end @lane_ip

// ======= IP movement
#define move_ip_left @goto_ip @move_l @lane_ip_end
// Perhaps bound checking via start marker? Think about this
#define move_ip_left_n(n) @goto_ip {repeat(n, @move_l)} @lane_ip_end

// Requires to be on IP
#define find_next_command @lane_ip_end @prevword @lane_type @goto_zero_left_lane @lane_type_end
#define find_prev_command @goto_ip @lane_ip_end @nextword @lane_type @goto_zero_right_lane @lane_type_end

#define move_ip_here_r @lane_ip @set(1) @nextword @goto_nonzero_right_lane @clear @goto_nonzero_left_lane
#define move_ip_here_l @lane_ip @set(1) @prevword @goto_nonzero_left_lane @clear @goto_nonzero_right_lane

#define move_ip_next_command @find_next_command @move_ip_here_r @lane_ip_end \
   @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end @lane_ip
#define move_ip_prev_command @find_prev_command @move_ip_here_l

#define move_ip_n_next_commands(n) {repeat(n, @move_ip_next_command @lane_ip_end)} @lane_ip
#define move_ip_n_prev_commands(n) {repeat(n, @move_ip_prev_command @lane_ip_end)} @lane_ip

// so now the only thing we need to do to achieve relative IP jumps is to
// create a macro jp

// registers
#define R0 0
#define R1 1
#define R2 2
#define R3 3
#define R4 4
#define R5 5
#define R6 6
#define R7 7

// registers movement
#define goto_R0 @goto_start @lane_reg
#define goto_R1 @goto_start @lane_reg {repeat(1, @nextword)}
#define goto_R2 @goto_start @lane_reg {repeat(2, @nextword)}
#define goto_R3 @goto_start @lane_reg {repeat(3, @nextword)}
#define goto_R4 @goto_start @lane_reg {repeat(4, @nextword)}
#define goto_R5 @goto_start @lane_reg {repeat(5, @nextword)}
#define goto_R6 @goto_start @lane_reg {repeat(6, @nextword)}
#define goto_R7 @goto_start @lane_reg {repeat(7, @nextword)}

// Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<
#define copy_to_A_via_next_B [->>+>@nextword+<<<@prevword] >>>@nextword [-<<<@prevword+>>>@nextword] <<<@prevword

#define copy_value_to_A @lane_value @copy_to_A @lane_value_end
#define copy_value_to_A_via_next_B @lane_value @copy_to_A_via_next_B @lane_value_end

// Registers fetch

#define mark_register(offs) @lane_sA \
    [- \
      @lane_sA_end \
      @goto_start \
      @lane_sA \
      @goto_nonzero_right_lane \
      @move_r \
      @lane_sA_end \
      \
      @goto_start \
      @nextword \
 \
      @goto_ip \
      @lane_ip_end \
      offs \
      @lane_sA \
    ] \
    @lane_sA_end

#define goto_marked_register(action) @goto_start \
    @nextword \
    @lane_sA \
    @goto_nonzero_right_lane \
    action \
    @lane_sA_end

#define move_register_to_ip_sA(offs) @lane_reg \
    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<< \
    @lane_reg_end \
    @lane_sA \
    [- \
      @lane_sA_end \
      @goto_start \
      @nextword \
      @goto_ip \
      \
      offs @lane_ip_end \
      @lane_sA \
      + \
      @lane_sA_end \
      @lane_sB \
      @goto_nonzero_left_lane < \
    ] \
    @lane_sA_end

#define fetch_register_cleanup @lane_sB \
    @clear \
    @lane_sB_end \
    @goto_start \
    @nextword \
    @lane_sA \
    @set(1) \
    @lane_sA_end \
    @goto_ip \
    @lane_ip_end \

// commands
#define cmd_halt @halt

#define T_OP 0
#define T_VAL 1

#define OP_HALT 0

#define OP_ADD 2

// PROGRAM BEGIN

// Set START marker
@set(1)
@lane_sA
@nextword
@set(1) // Mark the R1 register
@lane_sA_end
@prevword

// Set registers
@nextword
@goto_R2
@set(4)
@nextword
@set(2)
@lane_reg_end

@goto_start_slow

// ===== CMD =======
@fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
@fillword(@T_OP, @OP_HALT, 1)
@fillword(@T_OP, @OP_HALT, 1)
@fillword(@T_OP, @OP_HALT, 1)
@fillword(@T_OP, @OP_HALT, 1)

// ADD R2, R3, R2
@fillword(@T_VAL, @R2, 1) // rt
@fillword(@T_VAL, @R3, 1) // rs
@fillword(@T_VAL, @R2, 1) // rd
@fillword(@T_OP, @OP_ADD, 0)
// ===== CMD END ===

// Set IP
@lane_ip
@prevword
@set(1)
@lane_ip_end

@prevword
@goto_start

// Main loop
@while
  @nextword
  @goto_ip
  @lane_ip_end

  // execute command
  // decode command start
  @lane_value // Now we are at the opcode
    //[] // If zero, we need to halt?

    @copy_to_A
  @lane_value_end

  @lane_sA
  -[
   -[
     // if 3
     @clear
   ]
   // if opcode ADD, we want to fetch values from rs and rd, add them,
   // and put to rt.
    @lane_sA_end

    // Fetch from rs
    @prevword @prevword
    @copy_value_to_A

    @mark_register(@prevword @prevword)
    @goto_marked_register(@clear)
    @move_register_to_ip_sA(@prevword @prevword)
    @fetch_register_cleanup

    // Fetch from rd
    @prevword @prevword @prevword
    @copy_value_to_A

    @mark_register(@prevword @prevword @prevword)
    @goto_marked_register(@clear)
    @move_register_to_ip_sA(@prevword @prevword @prevword)
    @fetch_register_cleanup

    // Addition
    @prevword @prevword @prevword
    @lane_sA
    @move_r
    @move_r
    [->+<] // Move to sB
    >
    // MARK: Result is stored in sB of the IP word
    @move_r
    <

    @lane_sA_end

    // And now we want to move the value to the correct register.
    // Same shit but another direction
// MARK: Move from the result cell to dest register
    @prevword
    @copy_value_to_A

    @mark_register(@prevword)
    @goto_marked_register(@nop)
    @lane_reg
    @clear // Do not forget to clean destination register
    @lane_reg_end
    @goto_ip
    @lane_ip_end

    // Just the long regular copy
    @lane_sB
    @while
      -
      @lane_sB_end
      @prevword
      @goto_marked_register(@nop)
      @lane_reg
      +
      @lane_reg_end
      @goto_ip
      @lane_ip_end
      @lane_sB
    @endwhile
    @lane_sB_end // AND WE MOVED VALUE IN THE REGISTER!!!!

    @prevword
    @goto_marked_register(@clear)

    // Restore the register start pointer
    @goto_start
    @nextword
    @lane_sA
    @set(1)
    @lane_sA_end
    @goto_ip

    @lane_ip_end
  ]

  @lane_ip
  @move_ip_next_command

  @lane_ip_end
  @goto_start

  @halt // MARK: One operation finished. Let's chill forever
@endwhile
````

### 10. SUB, and a switch

`git show 8454e5ca:src/experiments/p-adder.bfm`

Changes since 9 (`536db813`):

````diff
@@ -27,4 +27,8 @@
 #define endloop ]
 
+#define default [@clear]
+#define switch(n_branches, default, flag, x) flag [-]+ x {repeat(n_branches, [-)} default
+#define case(n, code, flag, x) flag [@clear code] x ]
+
 // ===== ADVANCED PATTERNS =====
 
@@ -214,4 +218,11 @@
     @lane_sA_end
 
+#define fetch_from_register(offs_from_ip) offs_from_ip \
+    @copy_value_to_A \
+    @mark_register(offs_from_ip) \
+    @goto_marked_register(@clear) \
+    @move_register_to_ip_sA(offs_from_ip) \
+    @fetch_register_cleanup
+
 #define fetch_register_cleanup @lane_sB \
     @clear \
@@ -223,5 +234,85 @@
     @lane_sA_end \
     @goto_ip \
-    @lane_ip_end \
+    @lane_ip_end
+
+#define clear_and_mark_destination_register @prevword \
+    @copy_value_to_A \
+    @mark_register(@prevword) \
+    @goto_marked_register(@nop) \
+    @lane_reg \
+    @clear \
+    @lane_reg_end \
+    @goto_ip \
+    @lane_ip_end
+
+#define move_result_to_destination_register @lane_sB \
+    @while \
+      - \
+      @lane_sB_end \
+      @prevword \
+      @goto_marked_register(@nop) \
+      @lane_reg \
+      + \
+      @lane_reg_end \
+      @goto_ip \
+      @lane_ip_end \
+      @lane_sB \
+    @endwhile \
+    @lane_sB_end
+
+#define reset_register_mark @move_result_to_destination_register \
+    @prevword \
+    @goto_marked_register(@clear) \
+    @goto_start \
+    @nextword \
+    @lane_sA \
+    @set(1) \
+    @lane_sA_end \
+    @goto_ip \
+    @lane_ip_end
+
+// MARK: ops
+
+#define simple_register_op(op) @fetch_from_register(@prevword @prevword) \
+    @fetch_from_register(@prevword @prevword @prevword) \
+    op \
+    @clear_and_mark_destination_register \
+    @move_result_to_destination_register \
+    @reset_register_mark
+
+// MARK: ops end
+
+// MARK: ALU ops
+// MARK: Result is stored in sB of the IP word
+
+#define alu_add @prevword @prevword @prevword \
+    @lane_sA \
+    @move_r \
+    @move_r \
+    [->+<] \
+    > \
+    @move_r \
+    < \
+    @lane_sA_end
+
+//temp0[-]
+//y[x-temp0+y-]
+//temp0[y+temp0-]
+
+#define alu_sub @prevword @prevword @prevword \
+    @lane_sA \
+    [@nextword-@prevword>+<-] \
+    >[<+>-]< \
+    @clear \
+    @nextword \
+    @move_r \
+    @nextword \
+    @clear \
+    @prevword \
+    @move_r \
+    [->+<] \
+    @lane_sA_end
+
+// MARK: ALU ops end
 
 // commands
@@ -232,6 +323,8 @@
 
 #define OP_HALT 0
+#define OP_NOP 0
 
 #define OP_ADD 2
+#define OP_SUB 3
 
 // PROGRAM BEGIN
@@ -257,14 +350,14 @@
 // ===== CMD =======
 @fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
-@fillword(@T_OP, @OP_HALT, 1)
-@fillword(@T_OP, @OP_HALT, 1)
-@fillword(@T_OP, @OP_HALT, 1)
-@fillword(@T_OP, @OP_HALT, 1)
-
-// ADD R2, R3, R2
-@fillword(@T_VAL, @R2, 1) // rt
-@fillword(@T_VAL, @R3, 1) // rs
-@fillword(@T_VAL, @R2, 1) // rd
-@fillword(@T_OP, @OP_ADD, 0)
+@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_NOP, 1)
+
+// SUB R1, R2, R3 -- (4 - 2)
+@fillword(@T_VAL, @R3, 1) // rt
+@fillword(@T_VAL, @R2, 1) // rs
+@fillword(@T_VAL, @R1, 1) // rd
+@fillword(@T_OP, @OP_SUB, 0)
 // ===== CMD END ===
 
@@ -292,88 +385,15 @@
   @lane_value_end
 
-  @lane_sA
-  -[
-   -[
-     // if 3
-     @clear
-   ]
-   // if opcode ADD, we want to fetch values from rs and rd, add them,
-   // and put to rt.
-    @lane_sA_end
-
-    // Fetch from rs
-    @prevword @prevword
-    @copy_value_to_A
-
-    @mark_register(@prevword @prevword)
-    @goto_marked_register(@clear)
-    @move_register_to_ip_sA(@prevword @prevword)
-    @fetch_register_cleanup
 
-    // Fetch from rd
-    @prevword @prevword @prevword
-    @copy_value_to_A
 
-    @mark_register(@prevword @prevword @prevword)
-    @goto_marked_register(@clear)
-    @move_register_to_ip_sA(@prevword @prevword @prevword)
-    @fetch_register_cleanup
-
-    // Addition
-    @prevword @prevword @prevword
-    @lane_sA
-    @move_r
-    @move_r
-    [->+<] // Move to sB
-    >
-    // MARK: Result is stored in sB of the IP word
-    @move_r
-    <
-
-    @lane_sA_end
+#define add @lane_sB_end @simple_register_op(@alu_add) >
+#define sub @lane_sB_end @simple_register_op(@alu_sub) >
 
-    // And now we want to move the value to the correct register.
-    // Same shit but another direction
-// MARK: Move from the result cell to dest register
-    @prevword
-    @copy_value_to_A
-
-    @mark_register(@prevword)
-    @goto_marked_register(@nop)
-    @lane_reg
-    @clear // Do not forget to clean destination register
-    @lane_reg_end
-    @goto_ip
-    @lane_ip_end
-
-    // Just the long regular copy
-    @lane_sB
-    @while
-      -
-      @lane_sB_end
-      @prevword
-      @goto_marked_register(@nop)
-      @lane_reg
-      +
-      @lane_reg_end
-      @goto_ip
-      @lane_ip_end
-      @lane_sB
-    @endwhile
-    @lane_sB_end // AND WE MOVED VALUE IN THE REGISTER!!!!
-
-    @prevword
-    @goto_marked_register(@clear)
-
-    // Restore the register start pointer
-    @goto_start
-    @nextword
-    @lane_sA
-    @set(1)
-    @lane_sA_end
-    @goto_ip
+  @lane_sA
 
-    @lane_ip_end
-  ]
+  @switch(3, @default, >, <)
+  @case(3, @sub, >, <)
+  @case(2, @add, >, <)
+  @case(1, @nop, >, <)
 
   @lane_ip
@@ -382,5 +402,5 @@
   @lane_ip_end
   @goto_start
-
+$
   @halt // MARK: One operation finished. Let's chill forever
 @endwhile
````

Complete:

````brainfuck
// ===== BASIC OPERATIONS =====

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}

#define nop +-

// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, execute then clear
#define if [
#define endif @clear]

// While current cell is non-zero
#define while [
#define endwhile ]

// Basic loop n times
#define loop(n) @clear @inc(n)[@dec(1)
#define endloop ]

#define default [@clear]
#define switch(n_branches, default, flag, x) flag [-]+ x {repeat(n_branches, [-)} default
#define case(n, code, flag, x) flag [@clear code] x ]

// ===== ADVANCED PATTERNS =====

// Find next zero cell to the right
#define find_zero [>]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) []
#define halt @break

// MARK: ====== Program defines ======

#define LANES_COUNT 8

#define L_START 0

// [R0-R7]
#define L_REG 1

#define L_IP 2

#define L_VALUE 3
#define L_TYPE 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// FASTLANE is always the last lane

// Think about the following three
#define L_STACK 8
#define L_SP 9
#define L_MEM 10

#define nextword @next(@LANES_COUNT)
#define prevword @prev(@LANES_COUNT)
#define lane(n) @next(n)

// TODO: Would be cool to have macro generation
#define lane_value @lane(@L_VALUE)
#define lane_value_end {repeat(@L_VALUE, <)}

#define lane_type @lane(@L_TYPE)
#define lane_type_end {repeat(@L_TYPE, <)}

#define lane_ip @lane(@L_IP)
#define lane_ip_end {repeat(@L_IP, <)}

#define lane_reg @lane(@L_REG)
#define lane_reg_end {repeat(@L_REG, <)}

#define lane_sA @lane(@L_SCRATCH_A)
#define lane_sA_end {repeat(@L_SCRATCH_A, <)}
#define lane_sB @lane(@L_SCRATCH_B)
#define lane_sB_end {repeat(@L_SCRATCH_B, <)}

#define fastlane @nextword <
#define fastlane_end > @prevword

#define goto_nonzero_left +[<[>-]>[-<+>]<]<
#define goto_nonzero_right +[>[<-]<[->+<]>]>

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define fillword(type, value, ftl) @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword

#define move_l [-@prevword+@nextword]@prevword
#define move_r [-@nextword+@prevword]@nextword

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fastlane \
  @goto_zero_left_lane \
  @fastlane_end

// To make sure it always works: go to start, and then go to IP from the left
// Think about marking macros as non-returning to lane 0
#define goto_ip_slow @goto_start @lane_ip @goto_nonzero_right_lane
#define goto_ip @goto_start @nextword @fastlane @goto_zero_right_lane @fastlane_end @lane_ip

// ======= IP movement
#define move_ip_left @goto_ip @move_l @lane_ip_end
// Perhaps bound checking via start marker? Think about this
#define move_ip_left_n(n) @goto_ip {repeat(n, @move_l)} @lane_ip_end

// Requires to be on IP
#define find_next_command @lane_ip_end @prevword @lane_type @goto_zero_left_lane @lane_type_end
#define find_prev_command @goto_ip @lane_ip_end @nextword @lane_type @goto_zero_right_lane @lane_type_end

#define move_ip_here_r @lane_ip @set(1) @nextword @goto_nonzero_right_lane @clear @goto_nonzero_left_lane
#define move_ip_here_l @lane_ip @set(1) @prevword @goto_nonzero_left_lane @clear @goto_nonzero_right_lane

#define move_ip_next_command @find_next_command @move_ip_here_r @lane_ip_end \
   @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end @lane_ip
#define move_ip_prev_command @find_prev_command @move_ip_here_l

#define move_ip_n_next_commands(n) {repeat(n, @move_ip_next_command @lane_ip_end)} @lane_ip
#define move_ip_n_prev_commands(n) {repeat(n, @move_ip_prev_command @lane_ip_end)} @lane_ip

// so now the only thing we need to do to achieve relative IP jumps is to
// create a macro jp

// registers
#define R0 0
#define R1 1
#define R2 2
#define R3 3
#define R4 4
#define R5 5
#define R6 6
#define R7 7

// registers movement
#define goto_R0 @goto_start @lane_reg
#define goto_R1 @goto_start @lane_reg {repeat(1, @nextword)}
#define goto_R2 @goto_start @lane_reg {repeat(2, @nextword)}
#define goto_R3 @goto_start @lane_reg {repeat(3, @nextword)}
#define goto_R4 @goto_start @lane_reg {repeat(4, @nextword)}
#define goto_R5 @goto_start @lane_reg {repeat(5, @nextword)}
#define goto_R6 @goto_start @lane_reg {repeat(6, @nextword)}
#define goto_R7 @goto_start @lane_reg {repeat(7, @nextword)}

// Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<
#define copy_to_A_via_next_B [->>+>@nextword+<<<@prevword] >>>@nextword [-<<<@prevword+>>>@nextword] <<<@prevword

#define copy_value_to_A @lane_value @copy_to_A @lane_value_end
#define copy_value_to_A_via_next_B @lane_value @copy_to_A_via_next_B @lane_value_end

// Registers fetch

#define mark_register(offs) @lane_sA \
    [- \
      @lane_sA_end \
      @goto_start \
      @lane_sA \
      @goto_nonzero_right_lane \
      @move_r \
      @lane_sA_end \
      \
      @goto_start \
      @nextword \
 \
      @goto_ip \
      @lane_ip_end \
      offs \
      @lane_sA \
    ] \
    @lane_sA_end

#define goto_marked_register(action) @goto_start \
    @nextword \
    @lane_sA \
    @goto_nonzero_right_lane \
    action \
    @lane_sA_end

#define move_register_to_ip_sA(offs) @lane_reg \
    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<< \
    @lane_reg_end \
    @lane_sA \
    [- \
      @lane_sA_end \
      @goto_start \
      @nextword \
      @goto_ip \
      \
      offs @lane_ip_end \
      @lane_sA \
      + \
      @lane_sA_end \
      @lane_sB \
      @goto_nonzero_left_lane < \
    ] \
    @lane_sA_end

#define fetch_from_register(offs_from_ip) offs_from_ip \
    @copy_value_to_A \
    @mark_register(offs_from_ip) \
    @goto_marked_register(@clear) \
    @move_register_to_ip_sA(offs_from_ip) \
    @fetch_register_cleanup

#define fetch_register_cleanup @lane_sB \
    @clear \
    @lane_sB_end \
    @goto_start \
    @nextword \
    @lane_sA \
    @set(1) \
    @lane_sA_end \
    @goto_ip \
    @lane_ip_end

#define clear_and_mark_destination_register @prevword \
    @copy_value_to_A \
    @mark_register(@prevword) \
    @goto_marked_register(@nop) \
    @lane_reg \
    @clear \
    @lane_reg_end \
    @goto_ip \
    @lane_ip_end

#define move_result_to_destination_register @lane_sB \
    @while \
      - \
      @lane_sB_end \
      @prevword \
      @goto_marked_register(@nop) \
      @lane_reg \
      + \
      @lane_reg_end \
      @goto_ip \
      @lane_ip_end \
      @lane_sB \
    @endwhile \
    @lane_sB_end

#define reset_register_mark @move_result_to_destination_register \
    @prevword \
    @goto_marked_register(@clear) \
    @goto_start \
    @nextword \
    @lane_sA \
    @set(1) \
    @lane_sA_end \
    @goto_ip \
    @lane_ip_end

// MARK: ops

#define simple_register_op(op) @fetch_from_register(@prevword @prevword) \
    @fetch_from_register(@prevword @prevword @prevword) \
    op \
    @clear_and_mark_destination_register \
    @move_result_to_destination_register \
    @reset_register_mark

// MARK: ops end

// MARK: ALU ops
// MARK: Result is stored in sB of the IP word

#define alu_add @prevword @prevword @prevword \
    @lane_sA \
    @move_r \
    @move_r \
    [->+<] \
    > \
    @move_r \
    < \
    @lane_sA_end

//temp0[-]
//y[x-temp0+y-]
//temp0[y+temp0-]

#define alu_sub @prevword @prevword @prevword \
    @lane_sA \
    [@nextword-@prevword>+<-] \
    >[<+>-]< \
    @clear \
    @nextword \
    @move_r \
    @nextword \
    @clear \
    @prevword \
    @move_r \
    [->+<] \
    @lane_sA_end

// MARK: ALU ops end

// commands
#define cmd_halt @halt

#define T_OP 0
#define T_VAL 1

#define OP_HALT 0
#define OP_NOP 0

#define OP_ADD 2
#define OP_SUB 3

// PROGRAM BEGIN

// Set START marker
@set(1)
@lane_sA
@nextword
@set(1) // Mark the R1 register
@lane_sA_end
@prevword

// Set registers
@nextword
@goto_R2
@set(4)
@nextword
@set(2)
@lane_reg_end

@goto_start_slow

// ===== CMD =======
@fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
@fillword(@T_OP, @OP_NOP, 1)
@fillword(@T_OP, @OP_NOP, 1)
@fillword(@T_OP, @OP_NOP, 1)
@fillword(@T_OP, @OP_NOP, 1)

// SUB R1, R2, R3 -- (4 - 2)
@fillword(@T_VAL, @R3, 1) // rt
@fillword(@T_VAL, @R2, 1) // rs
@fillword(@T_VAL, @R1, 1) // rd
@fillword(@T_OP, @OP_SUB, 0)
// ===== CMD END ===

// Set IP
@lane_ip
@prevword
@set(1)
@lane_ip_end

@prevword
@goto_start

// Main loop
@while
  @nextword
  @goto_ip
  @lane_ip_end

  // execute command
  // decode command start
  @lane_value // Now we are at the opcode
    //[] // If zero, we need to halt?

    @copy_to_A
  @lane_value_end



#define add @lane_sB_end @simple_register_op(@alu_add) >
#define sub @lane_sB_end @simple_register_op(@alu_sub) >

  @lane_sA

  @switch(3, @default, >, <)
  @case(3, @sub, >, <)
  @case(2, @add, >, <)
  @case(1, @nop, >, <)

  @lane_ip
  @move_ip_next_command

  @lane_ip_end
  @goto_start
$
  @halt // MARK: One operation finished. Let's chill forever
@endwhile
````

### 11. 37, divided by two

`git show c7c3d32e:src/experiments/dec2bin.bfm`

Changes since 10 (`8454e5ca`):

````diff
@@ -70,4 +70,7 @@
 #define lane(n) @next(n)
 
+#define nextwords(n) {repeat(n, @nextword)}
+#define prevwords(n) {repeat(n, @prevword)}
+
 // TODO: Would be cool to have macro generation
 #define lane_value @lane(@L_VALUE)
@@ -330,77 +333,87 @@
 // PROGRAM BEGIN
 
-// Set START marker
-@set(1)
+// PREFILL LANE 0
+
+#define prefill_fastlane(n) @nextword @clear {repeat(n, + @nextword)} @prevwords(n)
+
+@prefill_fastlane(24)
+
 @lane_sA
-@nextword
-@set(1) // Mark the R1 register
-@lane_sA_end
-@prevword
 
-// Set registers
-@nextword
-@goto_R2
-@set(4)
+// Compute 5&2, binary AND
+@set(37)
 @nextword
 @set(2)
-@lane_reg_end
-
-@goto_start_slow
-
-// ===== CMD =======
-@fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
-@fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_NOP, 1)
-
-// SUB R1, R2, R3 -- (4 - 2)
-@fillword(@T_VAL, @R3, 1) // rt
-@fillword(@T_VAL, @R2, 1) // rs
-@fillword(@T_VAL, @R1, 1) // rd
-@fillword(@T_OP, @OP_SUB, 0)
-// ===== CMD END ===
-
-// Set IP
-@lane_ip
-@prevword
-@set(1)
-@lane_ip_end
+
+[-@prevword>+<@nextword]
 
 @prevword
-@goto_start
 
-// Main loop
-@while
-  @nextword
-  @goto_ip
-  @lane_ip_end
+// Now 37 is in scratch A, 2 is in scratch B
+
+// Division layout is n, 0, d, 0, 0, 0, 0
+// Result layout is >0, n, d-n%d, n%d, n/d
+@nextwords(2)
+@set(2)
+>
+@set(2)
+@prevwords(2)
+<
+
+[
+  [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)] // This monstrosity is divmod algo. 
 
-  // execute command
-  // decode command start
-  @lane_value // Now we are at the opcode
-    //[] // If zero, we need to halt?
+  @nextword @clear
+  @nextword @clear
 
-    @copy_to_A
-  @lane_value_end
+  @nextword // modulo is here, n%d
 
+  +
 
+  // Now it is 1 or 2, so we can use switch
 
-#define add @lane_sB_end @simple_register_op(@alu_add) >
-#define sub @lane_sB_end @simple_register_op(@alu_sub) >
+  #define set_bit_1 @lane_sA_end \
+    @goto_zero_right_lane \
+    @lane_sA \
+    + \
+    @lane_sA_end \
+    @prevword \
+    @clear \
+    @prevword \
+    @goto_zero_left_lane \
+    @lane_sA \
+    @nextwords(2) 
+
+#define set_bit_0 @lane_sA_end \
+    @goto_zero_right_lane \
+    @prevword \
+    @clear \
+    @prevword \
+    @goto_zero_left_lane \
+    @lane_sA \
+    @nextwords(2) 
+    
+
+  @switch(2, @default, @prevword, @nextword)
+  @case(2, @set_bit_1, @prevword, @nextword)
+  @case(1, @set_bit_0, @prevword, @nextword)
+  
+   // div is here, n/d
+
+  // Move n/d back as new n
+  @nextword
 
-  @lane_sA
+  [-@prevwords(4)+@nextwords(4)] @prevwords(4)
 
-  @switch(3, @default, >, <)
-  @case(3, @sub, >, <)
-  @case(2, @add, >, <)
-  @case(1, @nop, >, <)
+  // TODO: HERE figure out how the fuck to move modulo to the correct binary place.
+  
+  // Restore d = 2
+  @nextwords(2)
+  @set(2)
+  @prevwords(2)
 
-  @lane_ip
-  @move_ip_next_command
+] // Repeat division
 
-  @lane_ip_end
-  @goto_start
-$
-  @halt // MARK: One operation finished. Let's chill forever
-@endwhile
+// And now, in sA, from word 9:
+// 0000 0000 0010 0101
+// Which is damn binary 37.
````

### 12. It becomes a macro

`git show e4f8d2e0:src/experiments/dec2bin.bfm`

Changes since 11 (`c7c3d32e`):

````diff
@@ -114,4 +114,7 @@
 #define move_r [-@nextword+@prevword]@nextword
 
+#define move_l_n(n) [-@prevwords(n)+@nextwords(n)] @prevwords(n)
+#define move_r_n(n) [-@nextwords(n)+@prevwords(n)] @nextwords(n)
+
 #define goto_start_slow @goto_nonzero_left_lane
 #define goto_start @fastlane \
@@ -331,59 +334,20 @@
 #define OP_SUB 3
 
-// PROGRAM BEGIN
-
-// PREFILL LANE 0
-
-#define prefill_fastlane(n) @nextword @clear {repeat(n, + @nextword)} @prevwords(n)
-
-@prefill_fastlane(24)
-
-@lane_sA
-
-// Compute 5&2, binary AND
-@set(37)
-@nextword
-@set(2)
-
-[-@prevword>+<@nextword]
-
-@prevword
-
-// Now 37 is in scratch A, 2 is in scratch B
-
-// Division layout is n, 0, d, 0, 0, 0, 0
-// Result layout is >0, n, d-n%d, n%d, n/d
-@nextwords(2)
-@set(2)
->
-@set(2)
-@prevwords(2)
-<
-
-[
-  [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)] // This monstrosity is divmod algo. 
-
-  @nextword @clear
-  @nextword @clear
+#define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
+#define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)
 
-  @nextword // modulo is here, n%d
-
-  +
-
-  // Now it is 1 or 2, so we can use switch
-
-  #define set_bit_1 @lane_sA_end \
+  #define set_bit_1(lane_start, lane_end) lane_end \
     @goto_zero_right_lane \
-    @lane_sA \
+    lane_start \
     + \
-    @lane_sA_end \
+    lane_end \
     @prevword \
     @clear \
     @prevword \
     @goto_zero_left_lane \
-    @lane_sA \
-    @nextwords(2) 
+    lane_start \
+    @nextwords(2)
 
-#define set_bit_0 @lane_sA_end \
+#define set_bit_0(lane_start, lane_end) @lane_end \
     @goto_zero_right_lane \
     @prevword \
@@ -391,29 +355,58 @@
     @prevword \
     @goto_zero_left_lane \
-    @lane_sA \
-    @nextwords(2) 
-    
+    @lane_start \
+    @nextwords(2)
+
+#define sb0a @set_bit_0(@lane_sA, @lane_sA_end)
+#define sb1a @set_bit_1(@lane_sA, @lane_sA_end)
+
+#define sb0b @set_bit_0(@lane_sB, @lane_sB_end)
+#define sb1b @set_bit_1(@lane_sB, @lane_sB_end)
 
-  @switch(2, @default, @prevword, @nextword)
-  @case(2, @set_bit_1, @prevword, @nextword)
-  @case(1, @set_bit_0, @prevword, @nextword)
-  
-   // div is here, n/d
+#define scratch_lane(n) {if(n, @lane_sA, @lane_sB)}
+#define scratch_lane_end(n) {if(n, @lane_sA_end, @lane_sB_end)}
 
-  // Move n/d back as new n
-  @nextword
+#define sA 1
+#define sB 0
 
-  [-@prevwords(4)+@nextwords(4)] @prevwords(4)
+#define set_next_bit(lane, bit) {if(lane, {if (bit, @sb1a, @sb0a)}, {if (bit, @sb1b, @sb0b)})}
+
+// Division layout is n, 0, d, 0, 0, 0, 0
+// Result layout is >0, n, d-n%d, n%d, n/d
+#define divmod [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)]
+
+// Result will be stored in scratch lane 16 cells starting from current_word + 9
+#define dec2bin(sl) @prefill_fastlane(24) \
+@scratch_lane(sl) \
+[ \
+  @nextwords(2) \
+  @set(2) \
+  @prevwords(2) \
+  @divmod \
+  @nextword @clear \
+  @nextword @clear \
+  @nextword \
+  + \
+  @switch(2, @default, @prevword, @nextword) \
+  @case(2, @set_next_bit(sl, 1), @prevword, @nextword) \
+  @case(1, @set_next_bit(sl, 0), @prevword, @nextword) \
+  @nextword \
+  @move_l_n(4) \
+] \
+@scratch_lane_end(sl) \
+@clear_fastlane(24)
 
-  // TODO: HERE figure out how the fuck to move modulo to the correct binary place.
-  
-  // Restore d = 2
-  @nextwords(2)
-  @set(2)
-  @prevwords(2)
 
-] // Repeat division
+// PROGRAM BEGIN
+// PREFILL LANE 0
+
+@lane_sA
+@set(163)
+@lane_sA_end
+
+@lane_sB
+@set(37)
+@lane_sB_end
 
-// And now, in sA, from word 9:
-// 0000 0000 0010 0101
-// Which is damn binary 37.
+@dec2bin(@sA)
+@dec2bin(@sB)
````

### 13. And back again

`git show e9f3a4d9:src/experiments/dec2bin_and_bin2dec.bfm`

Changes since 12 (`e4f8d2e0`):

````diff
@@ -322,5 +322,5 @@
 // MARK: ALU ops end
 
-// commands
+// MARK: commands
 #define cmd_halt @halt
 
@@ -333,9 +333,12 @@
 #define OP_ADD 2
 #define OP_SUB 3
+// MARK: commands end
+
+#define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}
 
 #define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
 #define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)
 
-  #define set_bit_1(lane_start, lane_end) lane_end \
+#define set_bit_1(lane_start, lane_end) lane_end \
     @goto_zero_right_lane \
     lane_start \
@@ -349,5 +352,5 @@
     @nextwords(2)
 
-#define set_bit_0(lane_start, lane_end) @lane_end \
+#define set_bit_0(lane_start, lane_end) lane_end \
     @goto_zero_right_lane \
     @prevword \
@@ -355,5 +358,5 @@
     @prevword \
     @goto_zero_left_lane \
-    @lane_start \
+    lane_start \
     @nextwords(2)
 
@@ -370,5 +373,21 @@
 #define sB 0
 
-#define set_next_bit(lane, bit) {if(lane, {if (bit, @sb1a, @sb0a)}, {if (bit, @sb1b, @sb0b)})}
+#define set_next_bit(lane, bit) {if(lane, {if(bit, @sb1a, @sb0a)}, {if(bit, @sb1b, @sb0b)})}
+
+#define set_and_nextword(v) @set(v) @nextword
+
+#define b2d_add_dec @lane_sB [- @lane_sB_end \
+  @set(1) \
+  @goto_zero_left_lane \
+  @lane_sA \
+  @inc(1) \
+  @lane_sA_end \
+  @nextword \
+  @goto_zero_right_lane \
+  @prevword  \
+  @lane_sB \
+] @lane_sB_end
+
+#define b2d_skip_bit @lane_sB @clear @lane_sB_end
 
 // Division layout is n, 0, d, 0, 0, 0, 0
@@ -397,4 +416,27 @@
 @clear_fastlane(24)
 
+#define b2d_setup @prefill_fastlane(24) \
+  @nextwords(10) \
+  @scratch_lane(@sB) \
+  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))} \
+  @prevword \
+  @scratch_lane_end(@sB)
+
+#define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)
+
+// bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
+#define bin2dec @b2d_setup \
+@scratch_lane(@sB) \
+@while \
+  @prev(1) \
+  @inc(1) \
+  @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
+  @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
+  @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
+  @prevword \
+  @next(1) \
+@endwhile \
+@scratch_lane_end(@sB) \
+@b2d_cleanup
 
 // PROGRAM BEGIN
@@ -409,4 +451,5 @@
 @lane_sB_end
 
+// MARK: Operation "nothing changed":
 @dec2bin(@sA)
-@dec2bin(@sB)
+@bin2dec
````

Complete:

````brainfuck
// ===== BASIC OPERATIONS =====

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}

#define nop +-

// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, execute then clear
#define if [
#define endif @clear]

// While current cell is non-zero
#define while [
#define endwhile ]

// Basic loop n times
#define loop(n) @clear @inc(n)[@dec(1)
#define endloop ]

#define default [@clear]
#define switch(n_branches, default, flag, x) flag [-]+ x {repeat(n_branches, [-)} default
#define case(n, code, flag, x) flag [@clear code] x ]

// ===== ADVANCED PATTERNS =====

// Find next zero cell to the right
#define find_zero [>]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) []
#define halt @break

// MARK: ====== Program defines ======

#define LANES_COUNT 8

#define L_START 0

// [R0-R7]
#define L_REG 1

#define L_IP 2

#define L_VALUE 3
#define L_TYPE 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// FASTLANE is always the last lane

// Think about the following three
#define L_STACK 8
#define L_SP 9
#define L_MEM 10

#define nextword @next(@LANES_COUNT)
#define prevword @prev(@LANES_COUNT)
#define lane(n) @next(n)

#define nextwords(n) {repeat(n, @nextword)}
#define prevwords(n) {repeat(n, @prevword)}

// TODO: Would be cool to have macro generation
#define lane_value @lane(@L_VALUE)
#define lane_value_end {repeat(@L_VALUE, <)}

#define lane_type @lane(@L_TYPE)
#define lane_type_end {repeat(@L_TYPE, <)}

#define lane_ip @lane(@L_IP)
#define lane_ip_end {repeat(@L_IP, <)}

#define lane_reg @lane(@L_REG)
#define lane_reg_end {repeat(@L_REG, <)}

#define lane_sA @lane(@L_SCRATCH_A)
#define lane_sA_end {repeat(@L_SCRATCH_A, <)}
#define lane_sB @lane(@L_SCRATCH_B)
#define lane_sB_end {repeat(@L_SCRATCH_B, <)}

#define fastlane @nextword <
#define fastlane_end > @prevword

#define goto_nonzero_left +[<[>-]>[-<+>]<]<
#define goto_nonzero_right +[>[<-]<[->+<]>]>

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define fillword(type, value, ftl) @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword

#define move_l [-@prevword+@nextword]@prevword
#define move_r [-@nextword+@prevword]@nextword

#define move_l_n(n) [-@prevwords(n)+@nextwords(n)] @prevwords(n)
#define move_r_n(n) [-@nextwords(n)+@prevwords(n)] @nextwords(n)

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fastlane \
  @goto_zero_left_lane \
  @fastlane_end

// To make sure it always works: go to start, and then go to IP from the left
// Think about marking macros as non-returning to lane 0
#define goto_ip_slow @goto_start @lane_ip @goto_nonzero_right_lane
#define goto_ip @goto_start @nextword @fastlane @goto_zero_right_lane @fastlane_end @lane_ip

// ======= IP movement
#define move_ip_left @goto_ip @move_l @lane_ip_end
// Perhaps bound checking via start marker? Think about this
#define move_ip_left_n(n) @goto_ip {repeat(n, @move_l)} @lane_ip_end

// Requires to be on IP
#define find_next_command @lane_ip_end @prevword @lane_type @goto_zero_left_lane @lane_type_end
#define find_prev_command @goto_ip @lane_ip_end @nextword @lane_type @goto_zero_right_lane @lane_type_end

#define move_ip_here_r @lane_ip @set(1) @nextword @goto_nonzero_right_lane @clear @goto_nonzero_left_lane
#define move_ip_here_l @lane_ip @set(1) @prevword @goto_nonzero_left_lane @clear @goto_nonzero_right_lane

#define move_ip_next_command @find_next_command @move_ip_here_r @lane_ip_end \
   @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end @lane_ip
#define move_ip_prev_command @find_prev_command @move_ip_here_l

#define move_ip_n_next_commands(n) {repeat(n, @move_ip_next_command @lane_ip_end)} @lane_ip
#define move_ip_n_prev_commands(n) {repeat(n, @move_ip_prev_command @lane_ip_end)} @lane_ip

// so now the only thing we need to do to achieve relative IP jumps is to
// create a macro jp

// registers
#define R0 0
#define R1 1
#define R2 2
#define R3 3
#define R4 4
#define R5 5
#define R6 6
#define R7 7

// registers movement
#define goto_R0 @goto_start @lane_reg
#define goto_R1 @goto_start @lane_reg {repeat(1, @nextword)}
#define goto_R2 @goto_start @lane_reg {repeat(2, @nextword)}
#define goto_R3 @goto_start @lane_reg {repeat(3, @nextword)}
#define goto_R4 @goto_start @lane_reg {repeat(4, @nextword)}
#define goto_R5 @goto_start @lane_reg {repeat(5, @nextword)}
#define goto_R6 @goto_start @lane_reg {repeat(6, @nextword)}
#define goto_R7 @goto_start @lane_reg {repeat(7, @nextword)}

// Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<
#define copy_to_A_via_next_B [->>+>@nextword+<<<@prevword] >>>@nextword [-<<<@prevword+>>>@nextword] <<<@prevword

#define copy_value_to_A @lane_value @copy_to_A @lane_value_end
#define copy_value_to_A_via_next_B @lane_value @copy_to_A_via_next_B @lane_value_end

// Registers fetch

#define mark_register(offs) @lane_sA \
    [- \
      @lane_sA_end \
      @goto_start \
      @lane_sA \
      @goto_nonzero_right_lane \
      @move_r \
      @lane_sA_end \
      \
      @goto_start \
      @nextword \
 \
      @goto_ip \
      @lane_ip_end \
      offs \
      @lane_sA \
    ] \
    @lane_sA_end

#define goto_marked_register(action) @goto_start \
    @nextword \
    @lane_sA \
    @goto_nonzero_right_lane \
    action \
    @lane_sA_end

#define move_register_to_ip_sA(offs) @lane_reg \
    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<< \
    @lane_reg_end \
    @lane_sA \
    [- \
      @lane_sA_end \
      @goto_start \
      @nextword \
      @goto_ip \
      \
      offs @lane_ip_end \
      @lane_sA \
      + \
      @lane_sA_end \
      @lane_sB \
      @goto_nonzero_left_lane < \
    ] \
    @lane_sA_end

#define fetch_from_register(offs_from_ip) offs_from_ip \
    @copy_value_to_A \
    @mark_register(offs_from_ip) \
    @goto_marked_register(@clear) \
    @move_register_to_ip_sA(offs_from_ip) \
    @fetch_register_cleanup

#define fetch_register_cleanup @lane_sB \
    @clear \
    @lane_sB_end \
    @goto_start \
    @nextword \
    @lane_sA \
    @set(1) \
    @lane_sA_end \
    @goto_ip \
    @lane_ip_end

#define clear_and_mark_destination_register @prevword \
    @copy_value_to_A \
    @mark_register(@prevword) \
    @goto_marked_register(@nop) \
    @lane_reg \
    @clear \
    @lane_reg_end \
    @goto_ip \
    @lane_ip_end

#define move_result_to_destination_register @lane_sB \
    @while \
      - \
      @lane_sB_end \
      @prevword \
      @goto_marked_register(@nop) \
      @lane_reg \
      + \
      @lane_reg_end \
      @goto_ip \
      @lane_ip_end \
      @lane_sB \
    @endwhile \
    @lane_sB_end

#define reset_register_mark @move_result_to_destination_register \
    @prevword \
    @goto_marked_register(@clear) \
    @goto_start \
    @nextword \
    @lane_sA \
    @set(1) \
    @lane_sA_end \
    @goto_ip \
    @lane_ip_end

// MARK: ops

#define simple_register_op(op) @fetch_from_register(@prevword @prevword) \
    @fetch_from_register(@prevword @prevword @prevword) \
    op \
    @clear_and_mark_destination_register \
    @move_result_to_destination_register \
    @reset_register_mark

// MARK: ops end

// MARK: ALU ops
// MARK: Result is stored in sB of the IP word

#define alu_add @prevword @prevword @prevword \
    @lane_sA \
    @move_r \
    @move_r \
    [->+<] \
    > \
    @move_r \
    < \
    @lane_sA_end

//temp0[-]
//y[x-temp0+y-]
//temp0[y+temp0-]

#define alu_sub @prevword @prevword @prevword \
    @lane_sA \
    [@nextword-@prevword>+<-] \
    >[<+>-]< \
    @clear \
    @nextword \
    @move_r \
    @nextword \
    @clear \
    @prevword \
    @move_r \
    [->+<] \
    @lane_sA_end

// MARK: ALU ops end

// MARK: commands
#define cmd_halt @halt

#define T_OP 0
#define T_VAL 1

#define OP_HALT 0
#define OP_NOP 0

#define OP_ADD 2
#define OP_SUB 3
// MARK: commands end

#define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}

#define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
#define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)

#define set_bit_1(lane_start, lane_end) lane_end \
    @goto_zero_right_lane \
    lane_start \
    + \
    lane_end \
    @prevword \
    @clear \
    @prevword \
    @goto_zero_left_lane \
    lane_start \
    @nextwords(2)

#define set_bit_0(lane_start, lane_end) lane_end \
    @goto_zero_right_lane \
    @prevword \
    @clear \
    @prevword \
    @goto_zero_left_lane \
    lane_start \
    @nextwords(2)

#define sb0a @set_bit_0(@lane_sA, @lane_sA_end)
#define sb1a @set_bit_1(@lane_sA, @lane_sA_end)

#define sb0b @set_bit_0(@lane_sB, @lane_sB_end)
#define sb1b @set_bit_1(@lane_sB, @lane_sB_end)

#define scratch_lane(n) {if(n, @lane_sA, @lane_sB)}
#define scratch_lane_end(n) {if(n, @lane_sA_end, @lane_sB_end)}

#define sA 1
#define sB 0

#define set_next_bit(lane, bit) {if(lane, {if(bit, @sb1a, @sb0a)}, {if(bit, @sb1b, @sb0b)})}

#define set_and_nextword(v) @set(v) @nextword

#define b2d_add_dec @lane_sB [- @lane_sB_end \
  @set(1) \
  @goto_zero_left_lane \
  @lane_sA \
  @inc(1) \
  @lane_sA_end \
  @nextword \
  @goto_zero_right_lane \
  @prevword  \
  @lane_sB \
] @lane_sB_end

#define b2d_skip_bit @lane_sB @clear @lane_sB_end

// Division layout is n, 0, d, 0, 0, 0, 0
// Result layout is >0, n, d-n%d, n%d, n/d
#define divmod [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)]

// Result will be stored in scratch lane 16 cells starting from current_word + 9
#define dec2bin(sl) @prefill_fastlane(24) \
@scratch_lane(sl) \
[ \
  @nextwords(2) \
  @set(2) \
  @prevwords(2) \
  @divmod \
  @nextword @clear \
  @nextword @clear \
  @nextword \
  + \
  @switch(2, @default, @prevword, @nextword) \
  @case(2, @set_next_bit(sl, 1), @prevword, @nextword) \
  @case(1, @set_next_bit(sl, 0), @prevword, @nextword) \
  @nextword \
  @move_l_n(4) \
] \
@scratch_lane_end(sl) \
@clear_fastlane(24)

#define b2d_setup @prefill_fastlane(24) \
  @nextwords(10) \
  @scratch_lane(@sB) \
  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))} \
  @prevword \
  @scratch_lane_end(@sB)

#define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)

// bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
#define bin2dec @b2d_setup \
@scratch_lane(@sB) \
@while \
  @prev(1) \
  @inc(1) \
  @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
  @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
  @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
  @prevword \
  @next(1) \
@endwhile \
@scratch_lane_end(@sB) \
@b2d_cleanup

// PROGRAM BEGIN
// PREFILL LANE 0

@lane_sA
@set(163)
@lane_sA_end

@lane_sB
@set(37)
@lane_sB_end

// MARK: Operation "nothing changed":
@dec2bin(@sA)
@bin2dec
````

### 14. cpu.bfm appears, with AND

`git show 25bf7afb:src/experiments/cpu.bfm`

Changes since 13 (`e9f3a4d9`):

````diff
@@ -6,5 +6,4 @@
 #define next(n) {repeat(n, >)}
 #define prev(n) {repeat(n, <)}
-
 #define nop +-
 
@@ -111,9 +110,11 @@
 #define fillword(type, value, ftl) @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword
 
-#define move_l [-@prevword+@nextword]@prevword
-#define move_r [-@nextword+@prevword]@nextword
+#define move_to(dest, source) [-dest+source]dest
+
+#define move_l @move_to(@prevword, @nextword)
+#define move_r @move_to(@nextword, @prevword)
 
-#define move_l_n(n) [-@prevwords(n)+@nextwords(n)] @prevwords(n)
-#define move_r_n(n) [-@nextwords(n)+@prevwords(n)] @nextwords(n)
+#define move_l_n(n) @move_to(@prevwords(n), @nextwords(n))
+#define move_r_n(n) @move_to(@nextwords(n), @prevwords(n))
 
 #define goto_start_slow @goto_nonzero_left_lane
@@ -302,8 +303,4 @@
     @lane_sA_end
 
-//temp0[-]
-//y[x-temp0+y-]
-//temp0[y+temp0-]
-
 #define alu_sub @prevword @prevword @prevword \
     @lane_sA \
@@ -320,6 +317,42 @@
     @lane_sA_end
 
+#define _alu_bin(binop) #define alu_and @prevwords(3) \
+  @lane_sA \
+  @move_to(@nextwords(3), @prevwords(3)) \
+  @prevwords(2) \
+  @move_to(@nextwords(2) >, < @prevwords(2)) < \
+  @lane_sA_end \
+  @dec2bin(@sA) \
+  @dec2bin(@sB) \
+  @nextwords(9) \
+  @prefill_fastlane(15) \
+  @nextword \
+  @goto_zero_right_lane \
+  @set(1) \
+  [ \
+  binop \
+  @prevword \
+  ] \
+  @prevwords(9) \
+  @bin2dec \
+  @lane_sA \
+  [->+<] \
+  @lane_sA_end
+
+#define alu_and @_alu_bin(@bit_and)
+
 // MARK: ALU ops end
 
+#define bit_and @lane_sA \
+  [->+<]>+[-<+>]< \
+  @switch(3, @default, @lane_sA_end, @lane_sA) \
+  @case(3, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA) \
+  @case(2, @clear, @lane_sA_end, @lane_sA) \
+  @case(1, @clear, @lane_sA_end, @lane_sA) \
+  @lane_sA_end \
+  @lane_sB \
+  [-<+>]< \
+  @lane_sA_end
+
 // MARK: commands
 #define cmd_halt @halt
@@ -331,6 +364,7 @@
 #define OP_NOP 0
 
-#define OP_ADD 2
-#define OP_SUB 3
+#define OP_ADD 1
+#define OP_SUB 2
+#define OP_AND 3
 // MARK: commands end
 
@@ -440,16 +474,76 @@
 @b2d_cleanup
 
-// PROGRAM BEGIN
-// PREFILL LANE 0
+#define add @lane_sB_end @simple_register_op(@alu_add) >
+#define sub @lane_sB_end @simple_register_op(@alu_sub) >
+#define and @lane_sB_end @simple_register_op(@alu_and) >
 
+// Set START marker
+@set(1)
 @lane_sA
-@set(163)
+@nextword
+@set(1) // Mark the R1 register
 @lane_sA_end
-
-@lane_sB
-@set(37)
-@lane_sB_end
-
-// MARK: Operation "nothing changed":
-@dec2bin(@sA)
-@bin2dec
+@prevword
+
+// Set registers
+@nextword
+@goto_R2
+@set(37)  // binary 0000 0000 0010 0101
+@nextword
+@set(172) // binary 0000 0000 1010 1100
+@lane_reg_end
+
+@goto_start_slow
+
+// ===== CMD =======
+@fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
+@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_NOP, 1)
+
+// AND R1, R2, R3 -- (37 & 172) — expecting 36 (0000 0000 0010 0100)
+@fillword(@T_VAL, @R3, 1) // rt
+@fillword(@T_VAL, @R2, 1) // rs
+@fillword(@T_VAL, @R1, 1) // rd
+@fillword(@T_OP, @OP_AND, 0)
+// ===== CMD END ===
+
+// Set IP
+@lane_ip
+@prevword
+@set(1)
+@lane_ip_end
+
+@prevword
+@goto_start
+
+// Main loop
+@while
+  @nextword
+  @goto_ip
+  @lane_ip_end
+
+  // execute command
+  // decode command start
+  @lane_value // Now we are at the opcode
+    //[] // If zero, we need to halt?
+
+    @copy_to_A
+  @lane_value_end
+
+  @lane_sA
+
+  @switch(3, @default, >, <)
+  @case(3, @and, >, <)
+  @case(2, @sub, >, <)
+  @case(1, @add, >, <)
+
+  @lane_ip
+  @move_ip_next_command
+
+  @lane_ip_end
+  @goto_start
+$
+  @halt // MARK: One operation finished. Let's chill forever
+@endwhile
````

Complete:

````brainfuck
// ===== BASIC OPERATIONS =====

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}
#define nop +-

// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, execute then clear
#define if [
#define endif @clear]

// While current cell is non-zero
#define while [
#define endwhile ]

// Basic loop n times
#define loop(n) @clear @inc(n)[@dec(1)
#define endloop ]

#define default [@clear]
#define switch(n_branches, default, flag, x) flag [-]+ x {repeat(n_branches, [-)} default
#define case(n, code, flag, x) flag [@clear code] x ]

// ===== ADVANCED PATTERNS =====

// Find next zero cell to the right
#define find_zero [>]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) []
#define halt @break

// MARK: ====== Program defines ======

#define LANES_COUNT 8

#define L_START 0

// [R0-R7]
#define L_REG 1

#define L_IP 2

#define L_VALUE 3
#define L_TYPE 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// FASTLANE is always the last lane

// Think about the following three
#define L_STACK 8
#define L_SP 9
#define L_MEM 10

#define nextword @next(@LANES_COUNT)
#define prevword @prev(@LANES_COUNT)
#define lane(n) @next(n)

#define nextwords(n) {repeat(n, @nextword)}
#define prevwords(n) {repeat(n, @prevword)}

// TODO: Would be cool to have macro generation
#define lane_value @lane(@L_VALUE)
#define lane_value_end {repeat(@L_VALUE, <)}

#define lane_type @lane(@L_TYPE)
#define lane_type_end {repeat(@L_TYPE, <)}

#define lane_ip @lane(@L_IP)
#define lane_ip_end {repeat(@L_IP, <)}

#define lane_reg @lane(@L_REG)
#define lane_reg_end {repeat(@L_REG, <)}

#define lane_sA @lane(@L_SCRATCH_A)
#define lane_sA_end {repeat(@L_SCRATCH_A, <)}
#define lane_sB @lane(@L_SCRATCH_B)
#define lane_sB_end {repeat(@L_SCRATCH_B, <)}

#define fastlane @nextword <
#define fastlane_end > @prevword

#define goto_nonzero_left +[<[>-]>[-<+>]<]<
#define goto_nonzero_right +[>[<-]<[->+<]>]>

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define fillword(type, value, ftl) @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword

#define move_to(dest, source) [-dest+source]dest

#define move_l @move_to(@prevword, @nextword)
#define move_r @move_to(@nextword, @prevword)

#define move_l_n(n) @move_to(@prevwords(n), @nextwords(n))
#define move_r_n(n) @move_to(@nextwords(n), @prevwords(n))

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fastlane \
  @goto_zero_left_lane \
  @fastlane_end

// To make sure it always works: go to start, and then go to IP from the left
// Think about marking macros as non-returning to lane 0
#define goto_ip_slow @goto_start @lane_ip @goto_nonzero_right_lane
#define goto_ip @goto_start @nextword @fastlane @goto_zero_right_lane @fastlane_end @lane_ip

// ======= IP movement
#define move_ip_left @goto_ip @move_l @lane_ip_end
// Perhaps bound checking via start marker? Think about this
#define move_ip_left_n(n) @goto_ip {repeat(n, @move_l)} @lane_ip_end

// Requires to be on IP
#define find_next_command @lane_ip_end @prevword @lane_type @goto_zero_left_lane @lane_type_end
#define find_prev_command @goto_ip @lane_ip_end @nextword @lane_type @goto_zero_right_lane @lane_type_end

#define move_ip_here_r @lane_ip @set(1) @nextword @goto_nonzero_right_lane @clear @goto_nonzero_left_lane
#define move_ip_here_l @lane_ip @set(1) @prevword @goto_nonzero_left_lane @clear @goto_nonzero_right_lane

#define move_ip_next_command @find_next_command @move_ip_here_r @lane_ip_end \
   @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end @lane_ip
#define move_ip_prev_command @find_prev_command @move_ip_here_l

#define move_ip_n_next_commands(n) {repeat(n, @move_ip_next_command @lane_ip_end)} @lane_ip
#define move_ip_n_prev_commands(n) {repeat(n, @move_ip_prev_command @lane_ip_end)} @lane_ip

// so now the only thing we need to do to achieve relative IP jumps is to
// create a macro jp

// registers
#define R0 0
#define R1 1
#define R2 2
#define R3 3
#define R4 4
#define R5 5
#define R6 6
#define R7 7

// registers movement
#define goto_R0 @goto_start @lane_reg
#define goto_R1 @goto_start @lane_reg {repeat(1, @nextword)}
#define goto_R2 @goto_start @lane_reg {repeat(2, @nextword)}
#define goto_R3 @goto_start @lane_reg {repeat(3, @nextword)}
#define goto_R4 @goto_start @lane_reg {repeat(4, @nextword)}
#define goto_R5 @goto_start @lane_reg {repeat(5, @nextword)}
#define goto_R6 @goto_start @lane_reg {repeat(6, @nextword)}
#define goto_R7 @goto_start @lane_reg {repeat(7, @nextword)}

// Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<
#define copy_to_A_via_next_B [->>+>@nextword+<<<@prevword] >>>@nextword [-<<<@prevword+>>>@nextword] <<<@prevword

#define copy_value_to_A @lane_value @copy_to_A @lane_value_end
#define copy_value_to_A_via_next_B @lane_value @copy_to_A_via_next_B @lane_value_end

// Registers fetch

#define mark_register(offs) @lane_sA \
    [- \
      @lane_sA_end \
      @goto_start \
      @lane_sA \
      @goto_nonzero_right_lane \
      @move_r \
      @lane_sA_end \
      \
      @goto_start \
      @nextword \
 \
      @goto_ip \
      @lane_ip_end \
      offs \
      @lane_sA \
    ] \
    @lane_sA_end

#define goto_marked_register(action) @goto_start \
    @nextword \
    @lane_sA \
    @goto_nonzero_right_lane \
    action \
    @lane_sA_end

#define move_register_to_ip_sA(offs) @lane_reg \
    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<< \
    @lane_reg_end \
    @lane_sA \
    [- \
      @lane_sA_end \
      @goto_start \
      @nextword \
      @goto_ip \
      \
      offs @lane_ip_end \
      @lane_sA \
      + \
      @lane_sA_end \
      @lane_sB \
      @goto_nonzero_left_lane < \
    ] \
    @lane_sA_end

#define fetch_from_register(offs_from_ip) offs_from_ip \
    @copy_value_to_A \
    @mark_register(offs_from_ip) \
    @goto_marked_register(@clear) \
    @move_register_to_ip_sA(offs_from_ip) \
    @fetch_register_cleanup

#define fetch_register_cleanup @lane_sB \
    @clear \
    @lane_sB_end \
    @goto_start \
    @nextword \
    @lane_sA \
    @set(1) \
    @lane_sA_end \
    @goto_ip \
    @lane_ip_end

#define clear_and_mark_destination_register @prevword \
    @copy_value_to_A \
    @mark_register(@prevword) \
    @goto_marked_register(@nop) \
    @lane_reg \
    @clear \
    @lane_reg_end \
    @goto_ip \
    @lane_ip_end

#define move_result_to_destination_register @lane_sB \
    @while \
      - \
      @lane_sB_end \
      @prevword \
      @goto_marked_register(@nop) \
      @lane_reg \
      + \
      @lane_reg_end \
      @goto_ip \
      @lane_ip_end \
      @lane_sB \
    @endwhile \
    @lane_sB_end

#define reset_register_mark @move_result_to_destination_register \
    @prevword \
    @goto_marked_register(@clear) \
    @goto_start \
    @nextword \
    @lane_sA \
    @set(1) \
    @lane_sA_end \
    @goto_ip \
    @lane_ip_end

// MARK: ops

#define simple_register_op(op) @fetch_from_register(@prevword @prevword) \
    @fetch_from_register(@prevword @prevword @prevword) \
    op \
    @clear_and_mark_destination_register \
    @move_result_to_destination_register \
    @reset_register_mark

// MARK: ops end

// MARK: ALU ops
// MARK: Result is stored in sB of the IP word

#define alu_add @prevword @prevword @prevword \
    @lane_sA \
    @move_r \
    @move_r \
    [->+<] \
    > \
    @move_r \
    < \
    @lane_sA_end

#define alu_sub @prevword @prevword @prevword \
    @lane_sA \
    [@nextword-@prevword>+<-] \
    >[<+>-]< \
    @clear \
    @nextword \
    @move_r \
    @nextword \
    @clear \
    @prevword \
    @move_r \
    [->+<] \
    @lane_sA_end

#define _alu_bin(binop) #define alu_and @prevwords(3) \
  @lane_sA \
  @move_to(@nextwords(3), @prevwords(3)) \
  @prevwords(2) \
  @move_to(@nextwords(2) >, < @prevwords(2)) < \
  @lane_sA_end \
  @dec2bin(@sA) \
  @dec2bin(@sB) \
  @nextwords(9) \
  @prefill_fastlane(15) \
  @nextword \
  @goto_zero_right_lane \
  @set(1) \
  [ \
  binop \
  @prevword \
  ] \
  @prevwords(9) \
  @bin2dec \
  @lane_sA \
  [->+<] \
  @lane_sA_end

#define alu_and @_alu_bin(@bit_and)

// MARK: ALU ops end

#define bit_and @lane_sA \
  [->+<]>+[-<+>]< \
  @switch(3, @default, @lane_sA_end, @lane_sA) \
  @case(3, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA) \
  @case(2, @clear, @lane_sA_end, @lane_sA) \
  @case(1, @clear, @lane_sA_end, @lane_sA) \
  @lane_sA_end \
  @lane_sB \
  [-<+>]< \
  @lane_sA_end

// MARK: commands
#define cmd_halt @halt

#define T_OP 0
#define T_VAL 1

#define OP_HALT 0
#define OP_NOP 0

#define OP_ADD 1
#define OP_SUB 2
#define OP_AND 3
// MARK: commands end

#define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}

#define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
#define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)

#define set_bit_1(lane_start, lane_end) lane_end \
    @goto_zero_right_lane \
    lane_start \
    + \
    lane_end \
    @prevword \
    @clear \
    @prevword \
    @goto_zero_left_lane \
    lane_start \
    @nextwords(2)

#define set_bit_0(lane_start, lane_end) lane_end \
    @goto_zero_right_lane \
    @prevword \
    @clear \
    @prevword \
    @goto_zero_left_lane \
    lane_start \
    @nextwords(2)

#define sb0a @set_bit_0(@lane_sA, @lane_sA_end)
#define sb1a @set_bit_1(@lane_sA, @lane_sA_end)

#define sb0b @set_bit_0(@lane_sB, @lane_sB_end)
#define sb1b @set_bit_1(@lane_sB, @lane_sB_end)

#define scratch_lane(n) {if(n, @lane_sA, @lane_sB)}
#define scratch_lane_end(n) {if(n, @lane_sA_end, @lane_sB_end)}

#define sA 1
#define sB 0

#define set_next_bit(lane, bit) {if(lane, {if(bit, @sb1a, @sb0a)}, {if(bit, @sb1b, @sb0b)})}

#define set_and_nextword(v) @set(v) @nextword

#define b2d_add_dec @lane_sB [- @lane_sB_end \
  @set(1) \
  @goto_zero_left_lane \
  @lane_sA \
  @inc(1) \
  @lane_sA_end \
  @nextword \
  @goto_zero_right_lane \
  @prevword  \
  @lane_sB \
] @lane_sB_end

#define b2d_skip_bit @lane_sB @clear @lane_sB_end

// Division layout is n, 0, d, 0, 0, 0, 0
// Result layout is >0, n, d-n%d, n%d, n/d
#define divmod [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)]

// Result will be stored in scratch lane 16 cells starting from current_word + 9
#define dec2bin(sl) @prefill_fastlane(24) \
@scratch_lane(sl) \
[ \
  @nextwords(2) \
  @set(2) \
  @prevwords(2) \
  @divmod \
  @nextword @clear \
  @nextword @clear \
  @nextword \
  + \
  @switch(2, @default, @prevword, @nextword) \
  @case(2, @set_next_bit(sl, 1), @prevword, @nextword) \
  @case(1, @set_next_bit(sl, 0), @prevword, @nextword) \
  @nextword \
  @move_l_n(4) \
] \
@scratch_lane_end(sl) \
@clear_fastlane(24)

#define b2d_setup @prefill_fastlane(24) \
  @nextwords(10) \
  @scratch_lane(@sB) \
  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))} \
  @prevword \
  @scratch_lane_end(@sB)

#define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)

// bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
#define bin2dec @b2d_setup \
@scratch_lane(@sB) \
@while \
  @prev(1) \
  @inc(1) \
  @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
  @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
  @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
  @prevword \
  @next(1) \
@endwhile \
@scratch_lane_end(@sB) \
@b2d_cleanup

#define add @lane_sB_end @simple_register_op(@alu_add) >
#define sub @lane_sB_end @simple_register_op(@alu_sub) >
#define and @lane_sB_end @simple_register_op(@alu_and) >

// Set START marker
@set(1)
@lane_sA
@nextword
@set(1) // Mark the R1 register
@lane_sA_end
@prevword

// Set registers
@nextword
@goto_R2
@set(37)  // binary 0000 0000 0010 0101
@nextword
@set(172) // binary 0000 0000 1010 1100
@lane_reg_end

@goto_start_slow

// ===== CMD =======
@fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
@fillword(@T_OP, @OP_NOP, 1)
@fillword(@T_OP, @OP_NOP, 1)
@fillword(@T_OP, @OP_NOP, 1)
@fillword(@T_OP, @OP_NOP, 1)

// AND R1, R2, R3 -- (37 & 172) — expecting 36 (0000 0000 0010 0100)
@fillword(@T_VAL, @R3, 1) // rt
@fillword(@T_VAL, @R2, 1) // rs
@fillword(@T_VAL, @R1, 1) // rd
@fillword(@T_OP, @OP_AND, 0)
// ===== CMD END ===

// Set IP
@lane_ip
@prevword
@set(1)
@lane_ip_end

@prevword
@goto_start

// Main loop
@while
  @nextword
  @goto_ip
  @lane_ip_end

  // execute command
  // decode command start
  @lane_value // Now we are at the opcode
    //[] // If zero, we need to halt?

    @copy_to_A
  @lane_value_end

  @lane_sA

  @switch(3, @default, >, <)
  @case(3, @and, >, <)
  @case(2, @sub, >, <)
  @case(1, @add, >, <)

  @lane_ip
  @move_ip_next_command

  @lane_ip_end
  @goto_start
$
  @halt // MARK: One operation finished. Let's chill forever
@endwhile
````

### 15. A real loop, and HALT

`git show bf650706:src/experiments/cpu.bfm`

Changes since 14 (`25bf7afb`):

````diff
@@ -43,4 +43,7 @@
 // MARK: ====== Program defines ======
 
+#define STATE_RUNNING 2
+#define STATE_HALT 1
+
 #define LANES_COUNT 8
 
@@ -60,9 +63,4 @@
 // FASTLANE is always the last lane
 
-// Think about the following three
-#define L_STACK 8
-#define L_SP 9
-#define L_MEM 10
-
 #define nextword @next(@LANES_COUNT)
 #define prevword @prev(@LANES_COUNT)
@@ -119,7 +117,5 @@
 
 #define goto_start_slow @goto_nonzero_left_lane
-#define goto_start @fastlane \
-  @goto_zero_left_lane \
-  @fastlane_end
+#define goto_start @fastlane @goto_zero_left_lane @fastlane_end
 
 // To make sure it always works: go to start, and then go to IP from the left
@@ -140,6 +136,5 @@
 #define move_ip_here_l @lane_ip @set(1) @prevword @goto_nonzero_left_lane @clear @goto_nonzero_right_lane
 
-#define move_ip_next_command @find_next_command @move_ip_here_r @lane_ip_end \
-   @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end @lane_ip
+#define move_ip_next_command @lane_ip @move_to(@prevwords(4), @nextwords(4)) @lane_ip_end @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end
 #define move_ip_prev_command @find_prev_command @move_ip_here_l
 
@@ -180,111 +175,129 @@
 // Registers fetch
 
-#define mark_register(offs) @lane_sA \
-    [- \
-      @lane_sA_end \
-      @goto_start \
-      @lane_sA \
-      @goto_nonzero_right_lane \
-      @move_r \
-      @lane_sA_end \
-      \
-      @goto_start \
-      @nextword \
- \
-      @goto_ip \
-      @lane_ip_end \
-      offs \
-      @lane_sA \
-    ] \
+#define mark_register(offs) {
+  @lane_sA
+    [-
+      @lane_sA_end
+      @goto_start
+      @lane_sA
+      @goto_nonzero_right_lane
+      @move_r
+      @lane_sA_end
+
+      @goto_start
+      @nextword
+
+      @goto_ip
+      @lane_ip_end
+      offs
+      @lane_sA
+    ]
     @lane_sA_end
-
-#define goto_marked_register(action) @goto_start \
-    @nextword \
-    @lane_sA \
-    @goto_nonzero_right_lane \
-    action \
+}
+
+#define goto_marked_register(action) {
+    @goto_start
+    @nextword
+    @lane_sA
+    @goto_nonzero_right_lane
+    action
     @lane_sA_end
-
-#define move_register_to_ip_sA(offs) @lane_reg \
-    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<< \
-    @lane_reg_end \
-    @lane_sA \
-    [- \
-      @lane_sA_end \
-      @goto_start \
-      @nextword \
-      @goto_ip \
-      \
-      offs @lane_ip_end \
-      @lane_sA \
-      + \
-      @lane_sA_end \
-      @lane_sB \
-      @goto_nonzero_left_lane < \
-    ] \
+}
+
+#define move_register_to_ip_sA(offs) {
+    @lane_reg
+    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
+    @lane_reg_end
+    @lane_sA
+    [-
+      @lane_sA_end
+      @goto_start
+      @nextword
+      @goto_ip
+
+      offs @lane_ip_end
+      @lane_sA
+      +
+      @lane_sA_end
+      @lane_sB
+      @goto_nonzero_left_lane <
+    ]
     @lane_sA_end
-
-#define fetch_from_register(offs_from_ip) offs_from_ip \
-    @copy_value_to_A \
-    @mark_register(offs_from_ip) \
-    @goto_marked_register(@clear) \
-    @move_register_to_ip_sA(offs_from_ip) \
+}
+
+#define fetch_from_register(offs_from_ip) {
+    offs_from_ip
+    @copy_value_to_A
+    @mark_register(offs_from_ip)
+    @goto_marked_register(@clear)
+    @move_register_to_ip_sA(offs_from_ip)
     @fetch_register_cleanup
+}
 
-#define fetch_register_cleanup @lane_sB \
-    @clear \
-    @lane_sB_end \
-    @goto_start \
-    @nextword \
-    @lane_sA \
-    @set(1) \
-    @lane_sA_end \
-    @goto_ip \
+#define fetch_register_cleanup {
+    @lane_sB
+    @clear
+    @lane_sB_end
+    @goto_start
+    @nextword
+    @lane_sA
+    @set(1)
+    @lane_sA_end
+    @goto_ip
     @lane_ip_end
-
-#define clear_and_mark_destination_register @prevword \
-    @copy_value_to_A \
-    @mark_register(@prevword) \
-    @goto_marked_register(@nop) \
-    @lane_reg \
-    @clear \
-    @lane_reg_end \
-    @goto_ip \
+}
+
+#define clear_and_mark_destination_register {
+    @prevword
+    @copy_value_to_A
+    @mark_register(@prevword)
+    @goto_marked_register(@nop)
+    @lane_reg
+    @clear
+    @lane_reg_end
+    @goto_ip
     @lane_ip_end
-
-#define move_result_to_destination_register @lane_sB \
-    @while \
-      - \
-      @lane_sB_end \
-      @prevword \
-      @goto_marked_register(@nop) \
-      @lane_reg \
-      + \
-      @lane_reg_end \
-      @goto_ip \
-      @lane_ip_end \
-      @lane_sB \
-    @endwhile \
+}
+
+#define move_result_to_destination_register {
+    @lane_sB
+    @while
+      -
+      @lane_sB_end
+      @prevword
+      @goto_marked_register(@nop)
+      @lane_reg
+      +
+      @lane_reg_end
+      @goto_ip
+      @lane_ip_end
+      @lane_sB
+    @endwhile
     @lane_sB_end
-
-#define reset_register_mark @move_result_to_destination_register \
-    @prevword \
-    @goto_marked_register(@clear) \
-    @goto_start \
-    @nextword \
-    @lane_sA \
-    @set(1) \
-    @lane_sA_end \
-    @goto_ip \
+}
+
+#define reset_register_mark {
+    @move_result_to_destination_register
+    @prevword
+    @goto_marked_register(@clear)
+    @goto_start
+    @nextword
+    @lane_sA
+    @set(1)
+    @lane_sA_end
+    @goto_ip
     @lane_ip_end
+}
 
 // MARK: ops
 
-#define simple_register_op(op) @fetch_from_register(@prevword @prevword) \
-    @fetch_from_register(@prevword @prevword @prevword) \
-    op \
-    @clear_and_mark_destination_register \
-    @move_result_to_destination_register \
+#define simple_register_op(op) {
+    @fetch_from_register(@prevword @prevword)
+    @fetch_from_register(@prevword @prevword @prevword)
+    op
+    @clear_and_mark_destination_register
+    @move_result_to_destination_register
     @reset_register_mark
+}
 
 // MARK: ops end
@@ -293,65 +306,104 @@
 // MARK: Result is stored in sB of the IP word
 
-#define alu_add @prevword @prevword @prevword \
-    @lane_sA \
-    @move_r \
-    @move_r \
-    [->+<] \
-    > \
-    @move_r \
-    < \
+#define alu_add {
+    @prevword @prevword @prevword
+    @lane_sA
+    @move_r
+    @move_r
+    [->+<]
+    >
+    @move_r
+    <
     @lane_sA_end
-
-#define alu_sub @prevword @prevword @prevword \
-    @lane_sA \
-    [@nextword-@prevword>+<-] \
-    >[<+>-]< \
-    @clear \
-    @nextword \
-    @move_r \
-    @nextword \
-    @clear \
-    @prevword \
-    @move_r \
-    [->+<] \
+}
+
+#define alu_sub {
+    @prevword @prevword @prevword
+    @lane_sA
+    [@nextword-@prevword>+<-]
+    >[<+>-]<
+    @clear
+    @nextword
+    @move_r
+    @nextword
+    @clear
+    @prevword
+    @move_r
+    [->+<]
     @lane_sA_end
+}
 
-#define _alu_bin(binop) #define alu_and @prevwords(3) \
-  @lane_sA \
-  @move_to(@nextwords(3), @prevwords(3)) \
-  @prevwords(2) \
-  @move_to(@nextwords(2) >, < @prevwords(2)) < \
-  @lane_sA_end \
-  @dec2bin(@sA) \
-  @dec2bin(@sB) \
-  @nextwords(9) \
-  @prefill_fastlane(15) \
-  @nextword \
-  @goto_zero_right_lane \
-  @set(1) \
-  [ \
-  binop \
-  @prevword \
-  ] \
-  @prevwords(9) \
-  @bin2dec \
-  @lane_sA \
-  [->+<] \
+#define _alu_bin(binop) {
+  @prevwords(3)
+  @lane_sA
+  @move_to(@nextwords(3), @prevwords(3))
+  @prevwords(2)
+  @move_to(@nextwords(2) >, < @prevwords(2)) <
+  @lane_sA_end
+  @dec2bin(@sA)
+  @dec2bin(@sB)
+  @nextwords(9)
+  @prefill_fastlane(15)
+  @nextword
+  @goto_zero_right_lane
+  @set(1)
+  [
+  binop
+  @prevword
+  ]
+  @prevwords(9)
+  @bin2dec
+  @lane_sA
+  [->+<]
   @lane_sA_end
+}
 
 #define alu_and @_alu_bin(@bit_and)
+#define alu_or @_alu_bin(@bit_or)
+#define alu_xor @_alu_bin(@bit_xor)
+
+#define alu_sl @nop
+#define alu_sr @nop
 
 // MARK: ALU ops end
 
-#define bit_and @lane_sA \
-  [->+<]>+[-<+>]< \
-  @switch(3, @default, @lane_sA_end, @lane_sA) \
-  @case(3, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA) \
-  @case(2, @clear, @lane_sA_end, @lane_sA) \
-  @case(1, @clear, @lane_sA_end, @lane_sA) \
-  @lane_sA_end \
-  @lane_sB \
-  [-<+>]< \
+#define bit_and {
+  @lane_sA
+  [->+<]>+[-<+>]<
+  @switch(3, @default, @lane_sA_end, @lane_sA)
+  @case(3, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA)
+  @case(2, @clear, @lane_sA_end, @lane_sA)
+  @case(1, @clear, @lane_sA_end, @lane_sA)
+  @lane_sA_end
+  @lane_sB
+  [-<+>]<
+  @lane_sA_end
+}
+
+#define bit_or {
+  @lane_sA
+  [->+<]>+[-<+>]<
+  @switch(3, @default, @lane_sA_end, @lane_sA)
+  @case(3, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA)
+  @case(2, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA)
+  @case(1, @clear, @lane_sA_end, @lane_sA)
+  @lane_sA_end
+  @lane_sB
+  [-<+>]<
+  @lane_sA_end
+}
+
+#define bit_xor {
+  @lane_sA
+  [->+<]>+[-<+>]<
+  @switch(3, @default, @lane_sA_end, @lane_sA)
+  @case(3, @clear, @lane_sA_end, @lane_sA)
+  @case(2, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA)
+  @case(1, @clear, @lane_sA_end, @lane_sA)
+  @lane_sA_end
+  @lane_sB
+  [-<+>]<
   @lane_sA_end
+}
 
 // MARK: commands
@@ -367,4 +419,9 @@
 #define OP_SUB 2
 #define OP_AND 3
+#define OP_OR  4
+#define OP_XOR 5
+#define OP_SL  6 // Bit Shift Left
+#define OP_SR  7 // Bit Shift Right
+
 // MARK: commands end
 
@@ -374,24 +431,28 @@
 #define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)
 
-#define set_bit_1(lane_start, lane_end) lane_end \
-    @goto_zero_right_lane \
-    lane_start \
-    + \
-    lane_end \
-    @prevword \
-    @clear \
-    @prevword \
-    @goto_zero_left_lane \
-    lane_start \
+#define set_bit_1(lane_start, lane_end) {
+    lane_end
+    @goto_zero_right_lane
+    lane_start
+    +
+    lane_end
+    @prevword
+    @clear
+    @prevword
+    @goto_zero_left_lane
+    lane_start
     @nextwords(2)
-
-#define set_bit_0(lane_start, lane_end) lane_end \
-    @goto_zero_right_lane \
-    @prevword \
-    @clear \
-    @prevword \
-    @goto_zero_left_lane \
-    lane_start \
+}
+
+#define set_bit_0(lane_start, lane_end) {
+    lane_end
+    @goto_zero_right_lane
+    @prevword
+    @clear
+    @prevword
+    @goto_zero_left_lane
+    lane_start
     @nextwords(2)
+}
 
 #define sb0a @set_bit_0(@lane_sA, @lane_sA_end)
@@ -411,15 +472,20 @@
 #define set_and_nextword(v) @set(v) @nextword
 
-#define b2d_add_dec @lane_sB [- @lane_sB_end \
-  @set(1) \
-  @goto_zero_left_lane \
-  @lane_sA \
-  @inc(1) \
-  @lane_sA_end \
-  @nextword \
-  @goto_zero_right_lane \
-  @prevword  \
-  @lane_sB \
-] @lane_sB_end
+#define b2d_add_dec {
+  @lane_sB
+  [-
+    @lane_sB_end
+    @set(1)
+    @goto_zero_left_lane
+    @lane_sA
+    @inc(1)
+    @lane_sA_end
+    @nextword
+    @goto_zero_right_lane
+    @prevword
+    @lane_sB
+  ]
+  @lane_sB_end
+}
 
 #define b2d_skip_bit @lane_sB @clear @lane_sB_end
@@ -430,54 +496,64 @@
 
 // Result will be stored in scratch lane 16 cells starting from current_word + 9
-#define dec2bin(sl) @prefill_fastlane(24) \
-@scratch_lane(sl) \
-[ \
-  @nextwords(2) \
-  @set(2) \
-  @prevwords(2) \
-  @divmod \
-  @nextword @clear \
-  @nextword @clear \
-  @nextword \
-  + \
-  @switch(2, @default, @prevword, @nextword) \
-  @case(2, @set_next_bit(sl, 1), @prevword, @nextword) \
-  @case(1, @set_next_bit(sl, 0), @prevword, @nextword) \
-  @nextword \
-  @move_l_n(4) \
-] \
-@scratch_lane_end(sl) \
-@clear_fastlane(24)
-
-#define b2d_setup @prefill_fastlane(24) \
-  @nextwords(10) \
-  @scratch_lane(@sB) \
-  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))} \
-  @prevword \
+#define dec2bin(sl) {
+  @prefill_fastlane(24)
+  @scratch_lane(sl)
+  [
+  @nextwords(2)
+  @set(2)
+  @prevwords(2)
+  @divmod
+  @nextword @clear
+  @nextword @clear
+  @nextword
+  +
+  @switch(2, @default, @prevword, @nextword)
+  @case(2, @set_next_bit(sl, 1), @prevword, @nextword)
+  @case(1, @set_next_bit(sl, 0), @prevword, @nextword)
+  @nextword
+  @move_l_n(4)
+  ]
+  @scratch_lane_end(sl)
+  @clear_fastlane(24)
+}
+
+#define b2d_setup {
+  @prefill_fastlane(24)
+  @nextwords(10)
+  @scratch_lane(@sB)
+  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))}
+  @prevword
   @scratch_lane_end(@sB)
+}
 
 #define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)
 
 // bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
-#define bin2dec @b2d_setup \
-@scratch_lane(@sB) \
-@while \
-  @prev(1) \
-  @inc(1) \
-  @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
-  @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
-  @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA)) \
-  @prevword \
-  @next(1) \
-@endwhile \
-@scratch_lane_end(@sB) \
-@b2d_cleanup
-
-#define add @lane_sB_end @simple_register_op(@alu_add) >
-#define sub @lane_sB_end @simple_register_op(@alu_sub) >
-#define and @lane_sB_end @simple_register_op(@alu_and) >
+#define bin2dec {
+  @b2d_setup
+  @scratch_lane(@sB)
+  @while
+    @prev(1)
+    @inc(1)
+    @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA))
+      @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA))
+      @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA))
+    @prevword
+    @next(1)
+  @endwhile
+  @scratch_lane_end(@sB)
+  @b2d_cleanup
+}
+
+#define add @lane_sB_end @simple_register_op(@alu_add) @lane_sB
+#define sub @lane_sB_end @simple_register_op(@alu_sub) @lane_sB
+#define and @lane_sB_end @simple_register_op(@alu_and) @lane_sB
+#define or  @lane_sB_end @simple_register_op(@alu_or ) @lane_sB
+#define xor @lane_sB_end @simple_register_op(@alu_xor) @lane_sB
+#define sl  @lane_sB_end @simple_register_op(@alu_sl ) @lane_sB
+#define sr  @lane_sB_end @simple_register_op(@alu_sr ) @lane_sB
 
 // Set START marker
-@set(1)
+@set(@STATE_RUNNING)
 @lane_sA
 @nextword
@@ -503,12 +579,25 @@
 @fillword(@T_OP, @OP_NOP, 1)
 
-// AND R1, R2, R3 -- (37 & 172) — expecting 36 (0000 0000 0010 0100)
+@fillword(@T_OP, @OP_NOP, 1) // Required to have at least 8 nops
+@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_NOP, 1)
+
+@fillword(@T_VAL, @R2, 1) // rt
+@fillword(@T_VAL, @R1, 1) // rs
+@fillword(@T_VAL, @R1, 1) // rd
+@fillword(@T_OP, @OP_SUB, 1)
+
 @fillword(@T_VAL, @R3, 1) // rt
 @fillword(@T_VAL, @R2, 1) // rs
 @fillword(@T_VAL, @R1, 1) // rd
-@fillword(@T_OP, @OP_AND, 0)
+@fillword(@T_OP, @OP_XOR, 0)
 // ===== CMD END ===
 
-// Set IP
+// XOR R1, R2, R3
+// SUB R1, R1, R2
+// Result = 100 in R1
+
+// Set IPs
 @lane_ip
 @prevword
@@ -521,29 +610,35 @@
 // Main loop
 @while
+[->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
+  >
+  @switch(2, @default, >, <)
+  @case(@STATE_RUNNING, <<@execute>>, >, <)
+  @case(@STATE_HALT, @clear <<@clear>>, >, <)
+  <
+@endwhile
+
+#define execute {
   @nextword
+
   @goto_ip
   @lane_ip_end
 
-  // execute command
-  // decode command start
   @lane_value // Now we are at the opcode
-    //[] // If zero, we need to halt?
-
-    @copy_to_A
+  @copy_to_A
   @lane_value_end
-
   @lane_sA
+  @inc(1) // To properly work with switch statement
 
-  @switch(3, @default, >, <)
-  @case(3, @and, >, <)
-  @case(2, @sub, >, <)
-  @case(1, @add, >, <)
+  @switch(6, @default, >, <)
+  @case(6, @xor, >, <)
+  @case(5, @or, >, <)
+  @case(4, @and, >, <)
+  @case(3, @sub, >, <)
+  @case(2, @add, >, <)
+  @case(1, @lane_sB_end @prevword @goto_start @set(@STATE_HALT) @goto_ip @lane_ip_end @lane_sB, >, <)
 
-  @lane_ip
+  @lane_sA_end
   @move_ip_next_command
 
-  @lane_ip_end
   @goto_start
-$
-  @halt // MARK: One operation finished. Let's chill forever
-@endwhile
+}
````

### 16. Shift left

`git show 25bf3705:src/experiments/cpu.bfm`

Changes since 15 (`bf650706`):

````diff
@@ -1,3 +1,3 @@
-// ===== BASIC OPERATIONS =====
+// MARK: ------------- START -------------
 
 #define clear [-]
@@ -41,5 +41,5 @@
 #define halt @break
 
-// MARK: ====== Program defines ======
+// MARK: ----- Lane Constants
 
 #define STATE_RUNNING 2
@@ -60,7 +60,35 @@
 #define L_SCRATCH_A 5
 #define L_SCRATCH_B 6
-
 // FASTLANE is always the last lane
 
+// MARK: ----- Opcode Constants
+#define cmd_halt @halt
+
+#define T_OP 0
+#define T_VAL 1
+
+#define OP_HALT 0
+#define OP_NOP 0
+
+#define OP_ADD 1
+#define OP_SUB 2
+#define OP_AND 3
+#define OP_OR  4
+#define OP_XOR 5
+#define OP_SL  6 // Bit Shift Left
+#define OP_SR  7 // Bit Shift Right
+
+// MARK: ----- Register Constants
+#define R0 0
+#define R1 1
+#define R2 2
+#define R3 3
+#define R4 4
+#define R5 5
+#define R6 6
+#define R7 7
+
+// MARK: -- Lane Operations
+
 #define nextword @next(@LANES_COUNT)
 #define prevword @prev(@LANES_COUNT)
@@ -70,5 +98,4 @@
 #define prevwords(n) {repeat(n, @prevword)}
 
-// TODO: Would be cool to have macro generation
 #define lane_value @lane(@L_VALUE)
 #define lane_value_end {repeat(@L_VALUE, <)}
@@ -106,4 +133,6 @@
 #define goto_zero_right_lane @gtzrl(@LANES_COUNT)
 
+// MARK: -- Movement Helpers
+
 #define fillword(type, value, ftl) @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword
 
@@ -124,5 +153,5 @@
 #define goto_ip @goto_start @nextword @fastlane @goto_zero_right_lane @fastlane_end @lane_ip
 
-// ======= IP movement
+// MARK: -- IP movement
 #define move_ip_left @goto_ip @move_l @lane_ip_end
 // Perhaps bound checking via start marker? Think about this
@@ -145,15 +174,5 @@
 // create a macro jp
 
-// registers
-#define R0 0
-#define R1 1
-#define R2 2
-#define R3 3
-#define R4 4
-#define R5 5
-#define R6 6
-#define R7 7
-
-// registers movement
+// MARK: -- Registers Movement
 #define goto_R0 @goto_start @lane_reg
 #define goto_R1 @goto_start @lane_reg {repeat(1, @nextword)}
@@ -165,5 +184,5 @@
 #define goto_R7 @goto_start @lane_reg {repeat(7, @nextword)}
 
-// Scratch ops
+// MARK: -- Scratch ops
 #define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
 #define copy_to_B [->>+>+<<<] >> [-<<+>>] <<
@@ -173,6 +192,5 @@
 #define copy_value_to_A_via_next_B @lane_value @copy_to_A_via_next_B @lane_value_end
 
-// Registers fetch
-
+// MARK: -- Registers fetch
 #define mark_register(offs) {
   @lane_sA
@@ -290,7 +308,7 @@
 }
 
-// MARK: ops
+// MARK: -- simple_register_op
 
-#define simple_register_op(op) {
+#define two_registers_op(op) {
     @fetch_from_register(@prevword @prevword)
     @fetch_from_register(@prevword @prevword @prevword)
@@ -301,8 +319,15 @@
 }
 
-// MARK: ops end
+#define one_register_op(op) {
+    @fetch_from_register(@prevword @prevword)
+    op
+    @clear_and_mark_destination_register
+    @move_result_to_destination_register
+    @reset_register_mark
+}
+
 
-// MARK: ALU ops
-// MARK: Result is stored in sB of the IP word
+// MARK: ------------ ALU ops ------------
+// Result is stored in sB of the IP word
 
 #define alu_add {
@@ -363,9 +388,56 @@
 #define alu_xor @_alu_bin(@bit_xor)
 
-#define alu_sl @nop
-#define alu_sr @nop
+#define alu_sl {
+  @lane_sA
+  @prevwords(2)
+  @move_to(@nextwords(2),  @prevwords(2))
+  @lane_sA_end
+  @dec2bin(@sA)
+  @prevwords(3)
+  @lane_sA
+  @move_to(@nextwords(3), @prevwords(3))
+  @lane_sA_end
+
+  @lane_sA
+  [-
+    @lane_sA_end
+    @nextwords(9)
+    @prefill_fastlane(16) // Yes, 16 to capture the LSB
+
+    @nextword
+    [
+      -
+
+      @lane_sA
+      @move_l
+      @nextword
+      @lane_sA_end
+
+      @nextword
+    ]
+
+    @lane_ip
+    @goto_nonzero_left_lane
+    @lane_ip_end
+    @lane_sA
+  ]
+  @lane_sA_end
 
-// MARK: ALU ops end
+  @lane_sA
+  @nextwords(9)
+  @clear
+  @prevwords(9)
+  @lane_sA_end
+
+  @bin2dec
 
+  @lane_sA
+  [->+<]
+  @lane_sA_end
+}
+#define alu_sr @nop // TODO: Implement
+// MARK: ---------- ALU ops end ----------
+
+// MARK: -- Bin ops
 #define bit_and {
   @lane_sA
@@ -407,25 +479,7 @@
 }
 
-// MARK: commands
-#define cmd_halt @halt
-
-#define T_OP 0
-#define T_VAL 1
-
-#define OP_HALT 0
-#define OP_NOP 0
-
-#define OP_ADD 1
-#define OP_SUB 2
-#define OP_AND 3
-#define OP_OR  4
-#define OP_XOR 5
-#define OP_SL  6 // Bit Shift Left
-#define OP_SR  7 // Bit Shift Right
-
-// MARK: commands end
-
 #define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}
 
+// MARK: -- Helpers
 #define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
 #define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)
@@ -546,12 +600,15 @@
 }
 
-#define add @lane_sB_end @simple_register_op(@alu_add) @lane_sB
-#define sub @lane_sB_end @simple_register_op(@alu_sub) @lane_sB
-#define and @lane_sB_end @simple_register_op(@alu_and) @lane_sB
-#define or  @lane_sB_end @simple_register_op(@alu_or ) @lane_sB
-#define xor @lane_sB_end @simple_register_op(@alu_xor) @lane_sB
-#define sl  @lane_sB_end @simple_register_op(@alu_sl ) @lane_sB
-#define sr  @lane_sB_end @simple_register_op(@alu_sr ) @lane_sB
+// MARK: ------ Opcode Handlers ---------
 
+#define add @lane_sB_end @two_registers_op(@alu_add) @lane_sB
+#define sub @lane_sB_end @two_registers_op(@alu_sub) @lane_sB
+#define and @lane_sB_end @two_registers_op(@alu_and) @lane_sB
+#define or  @lane_sB_end @two_registers_op(@alu_or ) @lane_sB
+#define xor @lane_sB_end @two_registers_op(@alu_xor) @lane_sB
+#define sl  @lane_sB_end @two_registers_op(@alu_sl ) @lane_sB
+#define sr  @lane_sB_end @two_registers_op(@alu_sr ) @lane_sB
+
+// MARK: ------------ MAIN ---------------
 // Set START marker
 @set(@STATE_RUNNING)
@@ -562,15 +619,15 @@
 @prevword
 
-// Set registers
+// MARK: -- Set registers
 @nextword
 @goto_R2
-@set(37)  // binary 0000 0000 0010 0101
+@set(1)  // binary 0000 0000 0010 0101
 @nextword
-@set(172) // binary 0000 0000 1010 1100
+@set(65535) // binary 0000 0000 1010 1100
 @lane_reg_end
 
 @goto_start_slow
 
-// ===== CMD =======
+// MARK: -- Program code
 @fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
 @fillword(@T_OP, @OP_NOP, 1)
@@ -585,13 +642,18 @@
 
 @fillword(@T_VAL, @R2, 1) // rt
-@fillword(@T_VAL, @R1, 1) // rs
+@fillword(@T_VAL, @R3, 1) // rs
 @fillword(@T_VAL, @R1, 1) // rd
-@fillword(@T_OP, @OP_SUB, 1)
+@fillword(@T_OP, @OP_SL, 0)
 
-@fillword(@T_VAL, @R3, 1) // rt
-@fillword(@T_VAL, @R2, 1) // rs
-@fillword(@T_VAL, @R1, 1) // rd
-@fillword(@T_OP, @OP_XOR, 0)
-// ===== CMD END ===
+//@fillword(@T_VAL, @R2, 1) // rt
+//@fillword(@T_VAL, @R1, 1) // rs
+//@fillword(@T_VAL, @R1, 1) // rd
+//@fillword(@T_OP, @OP_SUB, 1)
+
+//@fillword(@T_VAL, @R3, 1) // rt
+//@fillword(@T_VAL, @R2, 1) // rs
+//@fillword(@T_VAL, @R1, 1) // rd
+//@fillword(@T_OP,  @OP_XOR, 0)
+// MARK: -- Program code end
 
 // XOR R1, R2, R3
@@ -608,5 +670,5 @@
 @goto_start
 
-// Main loop
+// MARK: -- Main loop
 @while
 [->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
@@ -618,4 +680,5 @@
 @endwhile
 
+// MARK: ---- Executor
 #define execute {
   @nextword
@@ -630,5 +693,8 @@
   @inc(1) // To properly work with switch statement
 
-  @switch(6, @default, >, <)
+  // MARK: ------- Opcode Switch
+  @switch(8, @default, >, <)
+  @case(8, @sr, >, <)
+  @case(7, @sl, >, <)
   @case(6, @xor, >, <)
   @case(5, @or, >, <)
````

### 17. Shift right, and comparing

`git show d51b38a3:src/experiments/cpu.bfm`

Changes since 16 (`25bf3705`):

````diff
@@ -71,11 +71,13 @@
 #define OP_NOP 0
 
-#define OP_ADD 1
-#define OP_SUB 2
-#define OP_AND 3
-#define OP_OR  4
-#define OP_XOR 5
-#define OP_SL  6 // Bit Shift Left
-#define OP_SR  7 // Bit Shift Right
+#define OP_ADD  1
+#define OP_SUB  2
+#define OP_AND  3
+#define OP_OR   4
+#define OP_XOR  5
+#define OP_SL   6 // Bit Shift Left
+#define OP_SR   7 // Bit Shift Right
+#define OP_SLT  8 // Set Less Than
+#define OP_SLTU 9
 
 // MARK: ----- Register Constants
@@ -388,5 +390,5 @@
 #define alu_xor @_alu_bin(@bit_xor)
 
-#define alu_sl {
+#define setup_alu_shift {
   @lane_sA
   @prevwords(2)
@@ -398,4 +400,8 @@
   @move_to(@nextwords(3), @prevwords(3))
   @lane_sA_end
+}
+
+#define alu_sl {
+  @setup_alu_shift
 
   @lane_sA
@@ -436,5 +442,152 @@
   @lane_sA_end
 }
-#define alu_sr @nop // TODO: Implement
+
+#define alu_sr {
+  @setup_alu_shift
+
+  @lane_sA
+  [-
+    @lane_sA_end
+    @nextwords(9)
+    @prefill_fastlane(16) // Yes, 16 to capture the LSB
+    @nextword
+    @goto_zero_right_lane
+
+    @prevword
+    [
+      -
+
+      @lane_sA
+      @move_r
+      @prevword
+      @lane_sA_end
+
+      @prevword
+    ]
+
+    @lane_ip
+    @goto_nonzero_left_lane
+    @lane_ip_end
+    @lane_sA
+  ]
+  @lane_sA_end
+
+  @lane_sA
+  @nextwords(26)
+  @clear
+  @prevwords(26)
+  @lane_sA_end
+
+  @bin2dec
+
+  @lane_sA
+  [->+<]
+  @lane_sA_end
+}
+
+#define _alu_slt_different_sign {
+  // If the sign is different, then we just move rs's sign to the result cell
+  @lane_sA
+  @prevword
+
+  @move_to(@prevwords(8) >, < @nextwords(8))
+  <
+  @nextwords(8)
+  @lane_sA_end
+}
+
+#define _alu_slt_same_sign {
+  @lane_sA
+  @nextwords(2)
+  // Clean the old binary representations
+  {repeat(16, @clear @nextword)}
+  >
+  {repeat(16, @clear @prevword)}
+  <
+  @prevwords(2)
+
+  @prevwords(10)
+
+  @move_r
+  @prevword >
+  @move_r <
+  @lane_sA_end
+
+  @_cmp_unsigned_lt
+
+  @lane_sA
+  [->+<]
+
+  @nextwords(8)
+  @lane_sA_end
+}
+
+#define alu_slt {
+
+  @prevwords(2)
+  @lane_sA
+
+  [-@nextword+@nextword+@prevwords(2)]@nextwords(2)
+
+  @prevwords(3)
+  [->+<]>
+  [-@nextwords(2)+@nextword+@prevwords(3)]@nextwords(3)
+  @lane_sB_end
+
+  @dec2bin(@sA)
+
+  @dec2bin(@sB)
+
+  @nextwords(10)
+  @lane_sA
+
+  [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
+  >
+  [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
+  <
+
+  @prevwords(1)
+
+  [->+<]
+  >+
+
+  @switch(3, @default, @lane_sB_end, @lane_sB)
+  @case(3, @_alu_slt_same_sign, @lane_sB_end, @lane_sB)
+  @case(2, @_alu_slt_different_sign, @lane_sB_end, @lane_sB) // When signs are different, the one with 0 is bigger. We can just copy the sign of the second operand
+  @case(1, @_alu_slt_same_sign, @lane_sB_end, @lane_sB)
+
+  @prevwords(8)
+  @lane_sB_end
+
+  // Cleanup
+  @prevword
+  @lane_sA
+  @clear > @clear <
+  @lane_sA_end
+  @nextword
+
+  @lane_sA
+  @nextwords(8)
+  {repeat(18, @clear >)}
+  >
+  {repeat(18, @clear <)}
+  <
+  @prevwords(8)
+  @lane_sA_end
+}
+
+#define alu_sltu {
+  @lane_sA
+  @prevwords(2)
+  @move_r_n(2)
+  @prevwords(3)
+  @move_to(@nextwords(3) >, < @prevwords(3)) <
+  @lane_sA_end
+  @_cmp_unsigned_lt
+  @lane_sA
+  [->+<]
+  @lane_sA_end
+}
+
 // MARK: ---------- ALU ops end ----------
 
@@ -600,13 +753,56 @@
 }
 
+// TODO: NEVER! NEVER CALL THIS ONE DIRECTLY WITHOUT
+// CHECKING THAT B IS 0!
+#define _cmp_unsigned_neq_lt {
+  <
+  @nextword
+  @move_r_n(4)
+  @prevwords(4)
+  >[-<+>]<
+
+  @move_r_n(3)
+  // Careful here — this will never run if b is 0.
+  [-[@nextword-[@prevword @prevword-@prevword]@prevword[-]@nextwords(2)+@nextword @prevwords(3)]@nextword @clear @nextwords(2)]
+  @prevword @move_l_n(5)
+
+  @prevword
+  >
+}
+
+#define _cmp_unsigned_lt {
+// Requires [0, 0, 0, b, a, 0, 0]
+  @lane_sA
+
+  // If one of them is zero, then the other one is zero too.
+  // So we can just gtfo.
+  // Let's copy b to scratch
+  >
+  [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_r_n(2)
+  <
+  @prevword
+
+  [->-<]+>[<->[-]]<
+  +
+  // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
+  @switch(2, @default, >, <)
+    @case(2, @nextword @clear < @clear > @prevword, >, <) // Both were 0, gtfo
+    @case(1, @_cmp_unsigned_neq_lt, >, <) // They were not, compare
+  @nextword
+
+  @lane_sA_end
+}
+
 // MARK: ------ Opcode Handlers ---------
 
-#define add @lane_sB_end @two_registers_op(@alu_add) @lane_sB
-#define sub @lane_sB_end @two_registers_op(@alu_sub) @lane_sB
-#define and @lane_sB_end @two_registers_op(@alu_and) @lane_sB
-#define or  @lane_sB_end @two_registers_op(@alu_or ) @lane_sB
-#define xor @lane_sB_end @two_registers_op(@alu_xor) @lane_sB
-#define sl  @lane_sB_end @two_registers_op(@alu_sl ) @lane_sB
-#define sr  @lane_sB_end @two_registers_op(@alu_sr ) @lane_sB
+#define add  @lane_sB_end @two_registers_op(@alu_add ) @lane_sB
+#define sub  @lane_sB_end @two_registers_op(@alu_sub ) @lane_sB
+#define and  @lane_sB_end @two_registers_op(@alu_and ) @lane_sB
+#define or   @lane_sB_end @two_registers_op(@alu_or  ) @lane_sB
+#define xor  @lane_sB_end @two_registers_op(@alu_xor ) @lane_sB
+#define sl   @lane_sB_end @two_registers_op(@alu_sl  ) @lane_sB
+#define sr   @lane_sB_end @two_registers_op(@alu_sr  ) @lane_sB
+#define slt  @lane_sB_end @two_registers_op(@alu_slt ) @lane_sB
+#define sltu @lane_sB_end @two_registers_op(@alu_sltu) @lane_sB
 
 // MARK: ------------ MAIN ---------------
@@ -622,7 +818,7 @@
 @nextword
 @goto_R2
-@set(1)  // binary 0000 0000 0010 0101
+--
 @nextword
-@set(65535) // binary 0000 0000 1010 1100
+++
 @lane_reg_end
 
@@ -639,10 +835,10 @@
 @fillword(@T_OP, @OP_NOP, 1)
 @fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_NOP, 1)
+@fillword(@T_OP, @OP_HALT, 1)
 
-@fillword(@T_VAL, @R2, 1) // rt
-@fillword(@T_VAL, @R3, 1) // rs
+@fillword(@T_VAL, @R3, 1) // rt
+@fillword(@T_VAL, @R2, 1) // rs
 @fillword(@T_VAL, @R1, 1) // rd
-@fillword(@T_OP, @OP_SL, 0)
+@fillword(@T_OP,  @OP_SLT, 0)
 
 //@fillword(@T_VAL, @R2, 1) // rt
@@ -657,8 +853,4 @@
 // MARK: -- Program code end
 
-// XOR R1, R2, R3
-// SUB R1, R1, R2
-// Result = 100 in R1
-
 // Set IPs
 @lane_ip
@@ -694,13 +886,15 @@
 
   // MARK: ------- Opcode Switch
-  @switch(8, @default, >, <)
-  @case(8, @sr, >, <)
-  @case(7, @sl, >, <)
-  @case(6, @xor, >, <)
-  @case(5, @or, >, <)
-  @case(4, @and, >, <)
-  @case(3, @sub, >, <)
-  @case(2, @add, >, <)
-  @case(1, @lane_sB_end @prevword @goto_start @set(@STATE_HALT) @goto_ip @lane_ip_end @lane_sB, >, <)
+  @switch(10, @default, >, <)
+    @case(10, @sltu, >, <)
+    @case(9,  @slt, >, <)
+    @case(8,  @sr, >, <)
+    @case(7,  @sl, >, <)
+    @case(6,  @xor, >, <)
+    @case(5,  @or, >, <)
+    @case(4,  @and, >, <)
+    @case(3,  @sub, >, <)
+    @case(2,  @add, >, <)
+    @case(1,  @lane_sB_end @prevword @goto_start @set(@STATE_HALT) @goto_ip @lane_ip_end @lane_sB, >, <)
 
   @lane_sA_end
````

### 18. “cpu alu done”

`git show e4f3caff:src/experiments/cpu.bfm`

Changes since 17 (`d51b38a3`):

````diff
@@ -1,4 +1,5 @@
 // MARK: ------------- START -------------
 
+
 #define clear [-]
 #define inc(n) {repeat(n, +)}
@@ -78,6 +79,23 @@
 #define OP_SL   6 // Bit Shift Left
 #define OP_SR   7 // Bit Shift Right
-#define OP_SLT  8 // Set Less Than
-#define OP_SLTU 9
+#define OP_SLT  8 // Set Less Than signed
+#define OP_SLTU 9 // Set Less Than unsigned
+
+#define OP_ADDI 10
+#define OP_ANDI 11
+#define OP_ORI  12
+#define OP_XORI 13
+#define OP_LI   14
+#define OP_SLI  15
+#define OP_SRI  16
+
+/*
+| **0x10** | ADDI rd,rs,imm | I | rd = rs + sign_ext(imm) |
+| **0x11** | ANDI rd,rs,imm | I | rd = rs & zero_ext(imm) |
+| **0x12** | ORI rd,rs,imm | I | rd = rs \| zero_ext(imm) |
+| **0x13** | LI rd,imm | I | rd = imm << 10 |
+| **0x14** | SLLI rd,rs,imm | I | rd = rs << imm |
+| **0x15** | SRLI rd,rs,imm | I | rd = rs >> imm |
+*/
 
 // MARK: ----- Register Constants
@@ -322,5 +340,9 @@
 
 #define one_register_op(op) {
-    @fetch_from_register(@prevword @prevword)
+    @fetch_from_register(@prevwords(2))
+    // Load immediate
+    @prevwords(3)
+    @copy_value_to_A
+    @nextwords(3)
     op
     @clear_and_mark_destination_register
@@ -329,4 +351,14 @@
 }
 
+#define no_register_op(op) {
+    // Load immediate
+    @prevwords(2)
+    @copy_value_to_A
+    @nextwords(2)
+    op
+    @clear_and_mark_destination_register
+    @move_result_to_destination_register
+    @reset_register_mark
+}
 
 // MARK: ------------ ALU ops ------------
@@ -444,4 +476,5 @@
 
 #define alu_sr {
+
   @setup_alu_shift
 
@@ -806,4 +839,12 @@
 #define sltu @lane_sB_end @two_registers_op(@alu_sltu) @lane_sB
 
+#define addi @lane_sB_end @one_register_op(@alu_add  ) @lane_sB
+#define andi @lane_sB_end @one_register_op(@alu_and  ) @lane_sB
+#define ori  @lane_sB_end @one_register_op(@alu_or   ) @lane_sB
+#define xori @lane_sB_end @one_register_op(@alu_xor  ) @lane_sB
+#define li   @lane_sB_end @no_register_op( @alu_or   ) @lane_sB
+#define sli  @lane_sB_end @one_register_op(@alu_sl   ) @lane_sB
+#define sri  @lane_sB_end @one_register_op(@alu_sr   ) @lane_sB
+
 // MARK: ------------ MAIN ---------------
 // Set START marker
@@ -818,7 +859,7 @@
 @nextword
 @goto_R2
---
++++++++++
 @nextword
-++
++
 @lane_reg_end
 
@@ -837,8 +878,8 @@
 @fillword(@T_OP, @OP_HALT, 1)
 
-@fillword(@T_VAL, @R3, 1) // rt
+@fillword(@T_VAL, 1, 1) // rt
 @fillword(@T_VAL, @R2, 1) // rs
 @fillword(@T_VAL, @R1, 1) // rd
-@fillword(@T_OP,  @OP_SLT, 0)
+@fillword(@T_OP,  @OP_SRI, 0)
 
 //@fillword(@T_VAL, @R2, 1) // rt
@@ -886,5 +927,13 @@
 
   // MARK: ------- Opcode Switch
-  @switch(10, @default, >, <)
+  @switch(17, @default, >, <)
+
+    @case(17, @sri, >, <)
+    @case(16, @sli, >, <)
+    @case(15, @li, >, <)
+    @case(14, @xori, >, <)
+    @case(13, @ori, >, <)
+    @case(12, @andi, >, <)
+    @case(11, @addi, >, <)
     @case(10, @sltu, >, <)
     @case(9,  @slt, >, <)
````

### 19. Only tidying

`git show 5a09424b:src/experiments/cpu.bfm`

Changes since 18 (`e4f3caff`):

````diff
@@ -1,5 +1,4 @@
 // MARK: ------------- START -------------
 
-
 #define clear [-]
 #define inc(n) {repeat(n, +)}
@@ -9,4 +8,5 @@
 #define nop +-
 
+
 // Aliases for readability
 #define right(n) @next(n)
@@ -90,13 +90,4 @@
 #define OP_SRI  16
 
-/*
-| **0x10** | ADDI rd,rs,imm | I | rd = rs + sign_ext(imm) |
-| **0x11** | ANDI rd,rs,imm | I | rd = rs & zero_ext(imm) |
-| **0x12** | ORI rd,rs,imm | I | rd = rs \| zero_ext(imm) |
-| **0x13** | LI rd,imm | I | rd = imm << 10 |
-| **0x14** | SLLI rd,rs,imm | I | rd = rs << imm |
-| **0x15** | SRLI rd,rs,imm | I | rd = rs >> imm |
-*/
-
 // MARK: ----- Register Constants
 #define R0 0
@@ -264,4 +255,5 @@
 }
 
+
 #define fetch_from_register(offs_from_ip) {
     offs_from_ip
@@ -919,5 +911,4 @@
   @goto_ip
   @lane_ip_end
-
   @lane_value // Now we are at the opcode
   @copy_to_A
````

### 20. The first jump

`git show 0b6204c8:src/experiments/cpu.bfm`

Changes since 19 (`5a09424b`):

````diff
@@ -8,5 +8,4 @@
 #define nop +-
 
-
 // Aliases for readability
 #define right(n) @next(n)
@@ -23,4 +22,7 @@
 #define endwhile ]
 
+#define times [-
+#define endtimes ]
+
 // Basic loop n times
 #define loop(n) @clear @inc(n)[@dec(1)
@@ -47,12 +49,14 @@
 #define STATE_HALT 1
 
+#define BANK_SIZE 128 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
+#define CMD_SIZE 4
+
 #define LANES_COUNT 8
 
 #define L_START 0
 
-// [R0-R7]
 #define L_REG 1
 
-#define L_IP 2
+#define L_POINTER 2
 
 #define L_VALUE 3
@@ -61,5 +65,6 @@
 #define L_SCRATCH_A 5
 #define L_SCRATCH_B 6
-// FASTLANE is always the last lane
+
+// FASTLANE is always the last lane, marking the range between start and instruction pointer
 
 // MARK: ----- Opcode Constants
@@ -90,13 +95,34 @@
 #define OP_SRI  16
 
+#define OP_LOAD 17
+#define OP_STOR 18
+
+#define OP_J    19
+#define OP_JAL  20
+
 // MARK: ----- Register Constants
-#define R0 0
-#define R1 1
-#define R2 2
-#define R3 3
-#define R4 4
-#define R5 5
-#define R6 6
-#define R7 7
+#define REG_ZONE 20
+
+#define R0   0
+
+#define PC   1
+#define PCB  2
+
+#define RA   3 // R1
+#define RAB  4 // R2
+
+#define R3   5
+#define R4   6
+#define R5   7
+#define R6   8
+#define R7   9
+#define R8   10
+#define R9   11
+#define R10  12
+#define R11  13
+#define R12  14
+#define R13  15
+#define R14  16
+#define R15  17
 
 // MARK: -- Lane Operations
@@ -115,10 +141,10 @@
 #define lane_type_end {repeat(@L_TYPE, <)}
 
-#define lane_ip @lane(@L_IP)
-#define lane_ip_end {repeat(@L_IP, <)}
-
 #define lane_reg @lane(@L_REG)
 #define lane_reg_end {repeat(@L_REG, <)}
 
+#define lane_ptr @lane(@L_POINTER)
+#define lane_ptr_end {repeat(@L_POINTER, <)}
+
 #define lane_sA @lane(@L_SCRATCH_A)
 #define lane_sA_end {repeat(@L_SCRATCH_A, <)}
@@ -144,7 +170,9 @@
 #define goto_zero_right_lane @gtzrl(@LANES_COUNT)
 
+#define clear_to_zero_left_lane [-@left(@LANES_COUNT)]
+
 // MARK: -- Movement Helpers
 
-#define fillword(type, value, ftl) @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword
+#define fillword(type, value, ftl) + @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword
 
 #define move_to(dest, source) [-dest+source]dest
@@ -160,38 +188,71 @@
 
 // To make sure it always works: go to start, and then go to IP from the left
-// Think about marking macros as non-returning to lane 0
-#define goto_ip_slow @goto_start @lane_ip @goto_nonzero_right_lane
-#define goto_ip @goto_start @nextword @fastlane @goto_zero_right_lane @fastlane_end @lane_ip
+#define goto_ip_word @goto_start @nextword @fastlane @goto_zero_right_lane @fastlane_end
+#define goto_ip_left @fastlane @goto_nonzero_left_lane @nextword @fastlane_end
 
 // MARK: -- IP movement
-#define move_ip_left @goto_ip @move_l @lane_ip_end
-// Perhaps bound checking via start marker? Think about this
-#define move_ip_left_n(n) @goto_ip {repeat(n, @move_l)} @lane_ip_end
 
 // Requires to be on IP
-#define find_next_command @lane_ip_end @prevword @lane_type @goto_zero_left_lane @lane_type_end
-#define find_prev_command @goto_ip @lane_ip_end @nextword @lane_type @goto_zero_right_lane @lane_type_end
+#define move_ip_next_command {
+  //@prevwords(@CMD_SIZE) @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end
+  @fastlane {repeat(@CMD_SIZE, +@nextword)} @fastlane_end @prevword
+}
+
+// so now the only thing we need to do to achieve relative IP jumps is to
+// create a macro jp
 
-#define move_ip_here_r @lane_ip @set(1) @nextword @goto_nonzero_right_lane @clear @goto_nonzero_left_lane
-#define move_ip_here_l @lane_ip @set(1) @prevword @goto_nonzero_left_lane @clear @goto_nonzero_right_lane
+// MARK: -- PTR ops
 
-#define move_ip_next_command @lane_ip @move_to(@prevwords(4), @nextwords(4)) @lane_ip_end @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end
-#define move_ip_prev_command @find_prev_command @move_ip_here_l
+#define ptr_end {
+  @lane_ptr
+    @goto_zero_right_lane
+  @lane_ptr_end
+}
 
-#define move_ip_n_next_commands(n) {repeat(n, @move_ip_next_command @lane_ip_end)} @lane_ip
-#define move_ip_n_prev_commands(n) {repeat(n, @move_ip_prev_command @lane_ip_end)} @lane_ip
+#define ptr_start {
+  @lane_ptr
+    @goto_zero_left_lane
+  @lane_ptr_end
+}
 
-// so now the only thing we need to do to achieve relative IP jumps is to
-// create a macro jp
+#define ptr_cleanup {
+  @lane_ptr
+    @goto_zero_right_lane
+    @prevword
+    [-@prevword]
+  @lane_ptr_end
+}
 
 // MARK: -- Registers Movement
 #define goto_R0 @goto_start @lane_reg
-#define goto_R1 @goto_start @lane_reg {repeat(1, @nextword)}
-#define goto_R2 @goto_start @lane_reg {repeat(2, @nextword)}
-#define goto_R3 @goto_start @lane_reg {repeat(3, @nextword)}
-#define goto_R4 @goto_start @lane_reg {repeat(4, @nextword)}
-#define goto_R5 @goto_start @lane_reg {repeat(5, @nextword)}
-#define goto_R6 @goto_start @lane_reg {repeat(6, @nextword)}
-#define goto_R7 @goto_start @lane_reg {repeat(7, @nextword)}
+#define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)}
+#define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)}
+#define goto_RA @goto_start @lane_reg {repeat(@RA, @nextword)}
+#define goto_RAB @goto_start @lane_reg {repeat(@RAB, @nextword)}
+#define goto_R3 @goto_start @lane_reg {repeat(@R3, @nextword)}
+#define goto_R4 @goto_start @lane_reg {repeat(@R4, @nextword)}
+#define goto_R5 @goto_start @lane_reg {repeat(@R5, @nextword)}
+#define goto_R6 @goto_start @lane_reg {repeat(@R6, @nextword)}
+#define goto_R7 @goto_start @lane_reg {repeat(@R7, @nextword)}
+
+#define copy_pc_ra {
+  @copy_reg_to_A_via_B
+
+  @nextwords(2)
+  @lane_reg @clear @lane_reg_end
+  @prevwords(2)
+
+  @lane_sA
+  @while -
+    @lane_sA_end
+    @nextwords(2)
+    @lane_reg
+    +
+    @lane_reg_end
+    @prevwords(2)
+    @lane_sA
+  @endwhile
+  @lane_sA_end
+}
 
 // MARK: -- Scratch ops
@@ -203,38 +264,38 @@
 #define copy_value_to_A_via_next_B @lane_value @copy_to_A_via_next_B @lane_value_end
 
+#define copy_reg_to_A_via_B @lane_reg [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<< @lane_reg_end
+
 // MARK: -- Registers fetch
 #define mark_register(offs) {
   @lane_sA
-    [-
-      @lane_sA_end
-      @goto_start
-      @lane_sA
-      @goto_nonzero_right_lane
-      @move_r
-      @lane_sA_end
+  [-
+    @lane_sA_end
+    @goto_start
 
-      @goto_start
-      @nextword
+    @nextword
 
-      @goto_ip
-      @lane_ip_end
-      offs
-      @lane_sA
-    ]
-    @lane_sA_end
-}
+    @lane_ptr
+    [@nextword]+
+    @lane_ptr_end
 
-#define goto_marked_register(action) {
     @goto_start
     @nextword
+
+    @goto_ip_word
+    offs
     @lane_sA
-    @goto_nonzero_right_lane
-    action
-    @lane_sA_end
+  ]
+  @lane_sA_end
+}
+
+#define goto_marked_register {
+    @goto_start
+    @nextword
+    @ptr_end
 }
 
 #define move_register_to_ip_sA(offs) {
     @lane_reg
-    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
+      [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
     @lane_reg_end
     @lane_sA
@@ -243,7 +304,7 @@
       @goto_start
       @nextword
-      @goto_ip
+      @goto_ip_word
 
-      offs @lane_ip_end
+      offs
       @lane_sA
       +
@@ -260,5 +321,5 @@
     @copy_value_to_A
     @mark_register(offs_from_ip)
-    @goto_marked_register(@clear)
+    @goto_marked_register
     @move_register_to_ip_sA(offs_from_ip)
     @fetch_register_cleanup
@@ -271,9 +332,7 @@
     @goto_start
     @nextword
-    @lane_sA
-    @set(1)
-    @lane_sA_end
-    @goto_ip
-    @lane_ip_end
+    @ptr_cleanup
+    @nextword
+    @goto_ip_word
 }
 
@@ -282,10 +341,9 @@
     @copy_value_to_A
     @mark_register(@prevword)
-    @goto_marked_register(@nop)
+    @goto_marked_register
     @lane_reg
     @clear
     @lane_reg_end
-    @goto_ip
-    @lane_ip_end
+    @goto_ip_word
 }
 
@@ -296,10 +354,9 @@
       @lane_sB_end
       @prevword
-      @goto_marked_register(@nop)
+      @goto_marked_register
       @lane_reg
       +
       @lane_reg_end
-      @goto_ip
-      @lane_ip_end
+      @goto_ip_word
       @lane_sB
     @endwhile
@@ -308,16 +365,15 @@
 
 #define reset_register_mark {
-    @move_result_to_destination_register
     @prevword
-    @goto_marked_register(@clear)
+
     @goto_start
     @nextword
-    @lane_sA
-    @set(1)
-    @lane_sA_end
-    @goto_ip
-    @lane_ip_end
+
+    @ptr_cleanup
+    @nextword
+    @goto_ip_word
 }
 
+
 // MARK: -- simple_register_op
 
@@ -331,4 +387,10 @@
 }
 
+#define two_registers_op_no_set(op) {
+    @fetch_from_register(@prevword @prevword)
+    @fetch_from_register(@prevword @prevword @prevword)
+    op
+}
+
 #define one_register_op(op) {
     @fetch_from_register(@prevwords(2))
@@ -360,6 +422,5 @@
     @prevword @prevword @prevword
     @lane_sA
-    @move_r
-    @move_r
+    @move_r_n(2)
     [->+<]
     >
@@ -447,7 +508,5 @@
     ]
 
-    @lane_ip
-    @goto_nonzero_left_lane
-    @lane_ip_end
+    @goto_ip_left
     @lane_sA
   ]
@@ -468,5 +527,4 @@
 
 #define alu_sr {
-
   @setup_alu_shift
 
@@ -491,7 +549,5 @@
     ]
 
-    @lane_ip
-    @goto_nonzero_left_lane
-    @lane_ip_end
+    @goto_ip_left
     @lane_sA
   ]
@@ -617,4 +673,171 @@
 // MARK: ---------- ALU ops end ----------
 
+// MARK: ---------- Instructions ---------
+
+#define ins_jal {
+  @prevword
+  @goto_PCB
+  @lane_reg_end
+
+  //@lane_sA
+  // pcb is two words after, move to it
+  // MARK: Copy PCB to RAB
+  @copy_pc_ra
+
+  @nextword
+
+  // MARK: Copy PC to RA
+  @copy_pc_ra
+
+  // So this works like two register op.
+  // ACTUALLY it needs to also fetch PC and PCB.
+  // These two should be initialized to bank 1 and pc 0
+  // THEN put PC and PCB into RA and RAB.
+  // Both can be just done in place by copy — we know where they are
+  // THEN put fetched register values into PC and PCB
+  @goto_ip_word
+  @prevwords(2)
+  @lane_sA // First op param is BANK
+  [->+@nextwords(2)+@prevwords(2)<]@nextwords(2)
+   // MARK: I feel I did something like this already, check
+  @lane_sA_end
+
+  // MARK: Candidate for "set pcb"
+  @prevword
+  @goto_start
+  @goto_PCB @clear
+  @lane_reg_end
+  @goto_ip_word
+  @lane_sB
+  [-
+    @lane_sB_end
+    @prevword
+    @goto_start
+    @goto_PCB
+    +
+    @lane_reg_end
+    @goto_ip_word
+    @lane_sB
+  ]
+  @lane_sB_end
+
+  @prevwords(3)
+  @lane_sA // Second op param is ADDR
+  [->+@nextwords(3)+@prevwords(3)<]@nextwords(3)
+  @lane_sA_end
+
+  // MARK: Candidate for "set pc"
+  @prevword
+  @goto_start
+  @nextword @goto_PC @clear
+  @lane_reg_end
+  @goto_ip_word
+  @lane_sB
+  [-
+    @lane_sB_end
+    @prevword
+    @goto_start
+    @nextword @goto_PC
+    +
+    @lane_reg_end
+    @goto_ip_word
+    @lane_sB
+  ]
+  @lane_sB_end
+  // THEN update fastlane
+
+  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
+  @prevword
+  @fastlane
+  [
+    @fastlane_end
+    @lane_ptr
+    +
+    @lane_ptr_end
+    @fastlane
+    @prevword
+  ]
+  @fastlane_end
+
+  @nextword
+  @ptr_end
+
+  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
+  @prevword
+  @fastlane
+  [-@prevword]
+  @fastlane_end
+
+  @fastlane
+  @prefill_fastlane(@REG_ZONE)
+  @fastlane_end
+
+  @nextword
+  @ptr_end
+
+  @prevword
+  @lane_sA
+    @set(@BANK_SIZE)
+  @lane_sA_end
+  @lane_sB
+    @set(@CMD_SIZE)
+  @lane_sB_end
+
+  @prevword
+  @lane_sB // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
+    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
+    @nextword @clear < @clear > @prevword // MARK: Now let's just clear the fuck out
+  @lane_sB_end
+
+  @prevword
+  @lane_sB
+  @nextwords(2)
+    @set(@CMD_SIZE)
+  @prevwords(2)
+
+  // So now, @CMD_SIZE * PC times we need to :
+  @nextwords(2)
+  @times // @CMD_SIZE times
+    // Copy PC to sA
+    @prevwords(2)
+    [-<+@nextword+@prevword>]
+     <@nextword
+    [->@prevword+@nextword<]
+    @prevword>
+
+    @times // PC times
+      @lane_sB_end
+      @ptr_start
+
+      @nextword @fastlane @goto_zero_right_lane + @goto_zero_left_lane @fastlane_end
+
+      @nextword
+      @ptr_end
+      @prevwords(3)
+      @lane_sB
+
+    @endtimes
+
+    <[->+<]>
+    @nextwords(2)
+  @endtimes
+
+  @prevwords(2)
+  @clear
+  @nextwords(2)
+
+  @lane_sB_end
+  @ptr_start
+  @nextword
+  @ptr_cleanup
+  @nextword
+  @goto_ip_word
+
+  @prevword
+  @fastlane @clear @fastlane_end // We need 0 in the last fastlane pos
+}
+
+// MARK: --------Instructions end --------
+
 // MARK: -- Bin ops
 #define bit_and {
@@ -808,5 +1031,5 @@
   @prevword
 
-  [->-<]+>[<->[-]]<
+  [->-<]+>[<->[-]]< // What the fuck is this sorcery?
   +
   // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
@@ -839,19 +1062,20 @@
 #define sri  @lane_sB_end @one_register_op(@alu_sr   ) @lane_sB
 
+#define load @lane_sB_end @one_register_op(@nop  ) @lane_sB
+#define stor @lane_sB_end @one_register_op(@nop   ) @lane_sB
+
+#define j    $ @lane_sB_end @one_register_op(@nop   ) @lane_sB
+#define jal  @lane_sB_end @two_registers_op_no_set(@ins_jal ) @lane_sB
+
 // MARK: ------------ MAIN ---------------
 // Set START marker
 @set(@STATE_RUNNING)
-@lane_sA
-@nextword
-@set(1) // Mark the R1 register
-@lane_sA_end
-@prevword
 
 // MARK: -- Set registers
 @nextword
-@goto_R2
-+++++++++
 @nextword
-+
+#define REG_VALUES {1,0,3,4,5,6,0,2,9,10}
+@lane_reg
+  {for(v in @REG_VALUES, @set(v) @nextword)}
 @lane_reg_end
 
@@ -860,38 +1084,38 @@
 // MARK: -- Program code
 @fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
-@fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_NOP, 1)
-
-@fillword(@T_OP, @OP_NOP, 1) // Required to have at least 8 nops
-@fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_NOP, 1)
-@fillword(@T_OP, @OP_HALT, 1)
-
-@fillword(@T_VAL, 1, 1) // rt
-@fillword(@T_VAL, @R2, 1) // rs
-@fillword(@T_VAL, @R1, 1) // rd
+
+// ALWAYS go past the registers.
+{repeat(@REG_ZONE, @fillword(@T_OP, @OP_NOP, 1))}
+
+@fillword(@T_VAL, @R6, 1) // rt
+@fillword(@T_VAL, @R5, 1) // rs
+@fillword(@T_VAL, @R0, 1) // rd
+@fillword(@T_OP,  @OP_JAL, 0)
+
+@fillword(@T_VAL, 1, 0) // rt
+@fillword(@T_VAL, @R6, 0) // rs
+@fillword(@T_VAL, @R5, 0) // rd
 @fillword(@T_OP,  @OP_SRI, 0)
 
-//@fillword(@T_VAL, @R2, 1) // rt
-//@fillword(@T_VAL, @R1, 1) // rs
-//@fillword(@T_VAL, @R1, 1) // rd
+@fillword(@T_OP, @OP_NOP, 0)
+@fillword(@T_OP, @OP_NOP, 0)
+@fillword(@T_OP, @OP_NOP, 0)
+@fillword(@T_OP, @OP_HALT, 0)
+
+//@fillword(@T_VAL, @R4, 1) // rt
+//@fillword(@T_VAL, @R3, 1) // rs
+//@fillword(@T_VAL, @R3, 1) // rd
 //@fillword(@T_OP, @OP_SUB, 1)
 
-//@fillword(@T_VAL, @R3, 1) // rt
-//@fillword(@T_VAL, @R2, 1) // rs
-//@fillword(@T_VAL, @R1, 1) // rd
+//@fillword(@T_VAL, @R4, 1) // rt
+//@fillword(@T_VAL, @R3, 1) // rs
+//@fillword(@T_VAL, @R3, 1) // rd
 //@fillword(@T_OP,  @OP_XOR, 0)
-// MARK: -- Program code end
 
-// Set IPs
-@lane_ip
-@prevword
-@set(1)
-@lane_ip_end
+// MARK: -- Program code end
 
 @prevword
-@goto_start
+@clear_to_zero_left_lane
+@nextword
 
 // MARK: -- Main loop
@@ -909,6 +1133,5 @@
   @nextword
 
-  @goto_ip
-  @lane_ip_end
+  @goto_ip_word
   @lane_value // Now we are at the opcode
   @copy_to_A
@@ -918,5 +1141,10 @@
 
   // MARK: ------- Opcode Switch
-  @switch(17, @default, >, <)
+  @switch(21, @default, >, <)
+    @case(21, @jal, >, <)
+    @case(20, @j, >, <)
+
+    @case(19, @stor, >, <)
+    @case(18, @load, >, <)
 
     @case(17, @sri, >, <)
@@ -936,5 +1164,5 @@
     @case(3,  @sub, >, <)
     @case(2,  @add, >, <)
-    @case(1,  @lane_sB_end @prevword @goto_start @set(@STATE_HALT) @goto_ip @lane_ip_end @lane_sB, >, <)
+    @case(1,  @lane_sB_end @prevword @goto_start @set(@STATE_HALT) @goto_ip_word @lane_sB, >, <)
 
   @lane_sA_end
````

### 21. Lanes become one macro

`git show 57f7891a:src/experiments/cpu.bfm`

Changes since 20 (`0b6204c8`):

````diff
@@ -8,4 +8,6 @@
 #define nop +-
 
+#define set_int_max @clear -
+
 // Aliases for readability
 #define right(n) @next(n)
@@ -60,10 +62,15 @@
 #define L_POINTER 2
 
-#define L_VALUE 3
-#define L_TYPE 4
+#define L_CODE 3
+#define L_RAM 4
 
 #define L_SCRATCH_A 5
 #define L_SCRATCH_B 6
 
+// Shorter aliases
+#define L_SA @L_SCRATCH_A
+#define L_SB @L_SCRATCH_B
+#define L_PTR @L_POINTER
+
 // FASTLANE is always the last lane, marking the range between start and instruction pointer
 
@@ -71,9 +78,9 @@
 #define cmd_halt @halt
 
-#define T_OP 0
+#define T_OP  0
 #define T_VAL 1
 
 #define OP_HALT 0
-#define OP_NOP 0
+#define OP_NOP  0
 
 #define OP_ADD  1
@@ -98,6 +105,6 @@
 #define OP_STOR 18
 
-#define OP_J    19
-#define OP_JAL  20
+#define OP_JAL   19
+#define OP_JALR  20
 
 // MARK: ----- Register Constants
@@ -130,31 +137,18 @@
 #define nextword @next(@LANES_COUNT)
 #define prevword @prev(@LANES_COUNT)
-#define lane(n) @next(n)
+#define lane_start(n) @next(n)
+#define lane_end(n) {repeat(n, <)}
 
 #define nextwords(n) {repeat(n, @nextword)}
 #define prevwords(n) {repeat(n, @prevword)}
 
-#define lane_value @lane(@L_VALUE)
-#define lane_value_end {repeat(@L_VALUE, <)}
-
-#define lane_type @lane(@L_TYPE)
-#define lane_type_end {repeat(@L_TYPE, <)}
-
-#define lane_reg @lane(@L_REG)
-#define lane_reg_end {repeat(@L_REG, <)}
+#define lane_reg @lane_start(@L_REG)
+#define lane_reg_end @lane_end(@L_REG)
 
-#define lane_ptr @lane(@L_POINTER)
-#define lane_ptr_end {repeat(@L_POINTER, <)}
-
-#define lane_sA @lane(@L_SCRATCH_A)
-#define lane_sA_end {repeat(@L_SCRATCH_A, <)}
-#define lane_sB @lane(@L_SCRATCH_B)
-#define lane_sB_end {repeat(@L_SCRATCH_B, <)}
+#define lane(lane, code) @lane_start(lane) code @lane_end(lane)
 
 #define fastlane @nextword <
 #define fastlane_end > @prevword
-
-#define goto_nonzero_left +[<[>-]>[-<+>]<]<
-#define goto_nonzero_right +[>[<-]<[->+<]>]>
+#define fl(code) @fastlane code @fastlane_end
 
 #define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
@@ -174,5 +168,9 @@
 // MARK: -- Movement Helpers
 
-#define fillword(type, value, ftl) + @lane_value @set(value) >@set(type)< @lane_value_end @fastlane @set(ftl) @fastlane_end @nextword
+#define set_lane(lane, v) @lane(lane, @set(v))
+
+#define instr(value, ftl) + @lane(@L_CODE, @set(value)) @fastlane @set(ftl) @fastlane_end @nextword
+#define instr1(value) @instr(value, 1)
+#define instr0(value) @instr(value, 0)
 
 #define move_to(dest, source) [-dest+source]dest
@@ -195,44 +193,24 @@
 // Requires to be on IP
 #define move_ip_next_command {
-  //@prevwords(@CMD_SIZE) @fastlane [-@nextword] @goto_nonzero_left_lane @fastlane_end
   @fastlane {repeat(@CMD_SIZE, +@nextword)} @fastlane_end @prevword
 }
 
-// so now the only thing we need to do to achieve relative IP jumps is to
-// create a macro jp
-
 // MARK: -- PTR ops
 
-#define ptr_end {
-  @lane_ptr
-    @goto_zero_right_lane
-  @lane_ptr_end
-}
-
-#define ptr_start {
-  @lane_ptr
-    @goto_zero_left_lane
-  @lane_ptr_end
-}
+#define goto_ptr_start @lane(@L_POINTER, @goto_zero_left_lane)
+#define goto_ptr_end @lane(@L_POINTER, @goto_zero_right_lane)
 
 #define ptr_cleanup {
-  @lane_ptr
+  @lane(@L_POINTER,
     @goto_zero_right_lane
     @prevword
     [-@prevword]
-  @lane_ptr_end
+  )
 }
 
 // MARK: -- Registers Movement
-#define goto_R0 @goto_start @lane_reg
+// TODO: Make these conform to "all goto ops go to word n lane L_START"
 #define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)}
 #define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)}
-#define goto_RA @goto_start @lane_reg {repeat(@RA, @nextword)}
-#define goto_RAB @goto_start @lane_reg {repeat(@RAB, @nextword)}
-#define goto_R3 @goto_start @lane_reg {repeat(@R3, @nextword)}
-#define goto_R4 @goto_start @lane_reg {repeat(@R4, @nextword)}
-#define goto_R5 @goto_start @lane_reg {repeat(@R5, @nextword)}
-#define goto_R6 @goto_start @lane_reg {repeat(@R6, @nextword)}
-#define goto_R7 @goto_start @lane_reg {repeat(@R7, @nextword)}
 
 #define copy_pc_ra {
@@ -240,18 +218,18 @@
 
   @nextwords(2)
-  @lane_reg @clear @lane_reg_end
+  @lane(@L_REG, @clear)
   @prevwords(2)
 
-  @lane_sA
-  @while -
-    @lane_sA_end
-    @nextwords(2)
-    @lane_reg
-    +
-    @lane_reg_end
-    @prevwords(2)
-    @lane_sA
-  @endwhile
-  @lane_sA_end
+  @lane(@L_SA,
+    @while -
+      @lane_end(@L_SA)
+      @nextwords(2)
+      @lane_reg
+      +
+      @lane_reg_end
+      @prevwords(2)
+      @lane_start(@L_SA)
+    @endwhile
+  )
 }
 
@@ -259,47 +237,44 @@
 #define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
 #define copy_to_B [->>+>+<<<] >> [-<<+>>] <<
-#define copy_to_A_via_next_B [->>+>@nextword+<<<@prevword] >>>@nextword [-<<<@prevword+>>>@nextword] <<<@prevword
 
-#define copy_value_to_A @lane_value @copy_to_A @lane_value_end
-#define copy_value_to_A_via_next_B @lane_value @copy_to_A_via_next_B @lane_value_end
+#define copy_value_to_A @lane(@L_CODE, @copy_to_A)
 
-#define copy_reg_to_A_via_B @lane_reg [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<< @lane_reg_end
+#define copy_reg_to_A_via_B @lane(@L_REG, [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<<)
 
 // MARK: -- Registers fetch
 #define mark_register(offs) {
-  @lane_sA
-  [-
-    @lane_sA_end
-    @goto_start
+  @lane(@L_SA, // MARK: do lane times
+    [-
+      @lane_end(@L_SA)
+      @goto_start
 
-    @nextword
+      @nextword
 
-    @lane_ptr
-    [@nextword]+
-    @lane_ptr_end
+      @lane(@L_PTR, [@nextword]+)
 
-    @goto_start
-    @nextword
+      @goto_start
+      @nextword
 
-    @goto_ip_word
-    offs
-    @lane_sA
-  ]
-  @lane_sA_end
+      @goto_ip_word
+      offs
+      @lane_start(@L_SA)
+    ]
+  )
 }
 
 #define goto_marked_register {
-    @goto_start
-    @nextword
-    @ptr_end
+  @goto_start
+  @nextword
+  @goto_ptr_end
 }
 
 #define move_register_to_ip_sA(offs) {
-    @lane_reg
-      [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
-    @lane_reg_end
-    @lane_sA
+  @lane(@L_REG,
+    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
+  )
+
+  @lane(@L_SA,
     [-
-      @lane_sA_end
+      @lane_end(@L_SA)
       @goto_start
       @nextword
@@ -307,11 +282,9 @@
 
       offs
-      @lane_sA
-      +
-      @lane_sA_end
-      @lane_sB
-      @goto_nonzero_left_lane <
+      @lane(@L_SA, +)
+      @lane(@L_SB, @goto_nonzero_left_lane)
+      @lane_start(@L_SA)
     ]
-    @lane_sA_end
+  )
 }
 
@@ -327,7 +300,5 @@
 
 #define fetch_register_cleanup {
-    @lane_sB
-    @clear
-    @lane_sB_end
+    @lane(@L_SB, @clear)
     @goto_start
     @nextword
@@ -342,24 +313,20 @@
     @mark_register(@prevword)
     @goto_marked_register
-    @lane_reg
-    @clear
-    @lane_reg_end
+    @lane(@L_REG, @clear)
     @goto_ip_word
 }
 
 #define move_result_to_destination_register {
-    @lane_sB
+  @lane(@L_SB,
     @while
       -
-      @lane_sB_end
+      @lane_end(@L_SB)
       @prevword
       @goto_marked_register
-      @lane_reg
-      +
-      @lane_reg_end
+      @lane(@L_REG, +)
       @goto_ip_word
-      @lane_sB
+      @lane_start(@L_SB)
     @endwhile
-    @lane_sB_end
+  )
 }
 
@@ -405,5 +372,5 @@
 }
 
-#define no_register_op(op) {
+#define no_register_imm1_op(op) {
     // Load immediate
     @prevwords(2)
@@ -416,10 +383,24 @@
 }
 
+#define no_register_imm2_op(op) {
+    // Load immediate
+    @prevwords(2)
+    @copy_value_to_A
+    @nextwords(2)
+    @prevwords(3)
+    @copy_value_to_A
+    @nextwords(3)
+    op
+    @clear_and_mark_destination_register
+    @move_result_to_destination_register
+    @reset_register_mark
+}
+
 // MARK: ------------ ALU ops ------------
 // Result is stored in sB of the IP word
 
 #define alu_add {
-    @prevword @prevword @prevword
-    @lane_sA
+  @prevword @prevword @prevword
+  @lane(@L_SA,
     @move_r_n(2)
     [->+<]
@@ -427,10 +408,10 @@
     @move_r
     <
-    @lane_sA_end
+  )
 }
 
 #define alu_sub {
-    @prevword @prevword @prevword
-    @lane_sA
+  @prevword @prevword @prevword
+  @lane(@L_SA,
     [@nextword-@prevword>+<-]
     >[<+>-]<
@@ -443,14 +424,14 @@
     @move_r
     [->+<]
-    @lane_sA_end
+  )
 }
 
 #define _alu_bin(binop) {
   @prevwords(3)
-  @lane_sA
-  @move_to(@nextwords(3), @prevwords(3))
-  @prevwords(2)
-  @move_to(@nextwords(2) >, < @prevwords(2)) <
-  @lane_sA_end
+  @lane(@L_SA,
+    @move_to(@nextwords(3), @prevwords(3))
+    @prevwords(2)
+    @move_to(@nextwords(2) >, < @prevwords(2)) <
+  )
   @dec2bin(@sA)
   @dec2bin(@sB)
@@ -461,12 +442,10 @@
   @set(1)
   [
-  binop
-  @prevword
+    binop
+    @prevword
   ]
   @prevwords(9)
   @bin2dec
-  @lane_sA
-  [->+<]
-  @lane_sA_end
+  @lane(@L_SA, [->+<])
 }
 
@@ -476,13 +455,13 @@
 
 #define setup_alu_shift {
-  @lane_sA
-  @prevwords(2)
-  @move_to(@nextwords(2),  @prevwords(2))
-  @lane_sA_end
+  @lane(@L_SA,
+    @prevwords(2)
+    @move_to(@nextwords(2),  @prevwords(2))
+  )
   @dec2bin(@sA)
   @prevwords(3)
-  @lane_sA
-  @move_to(@nextwords(3), @prevwords(3))
-  @lane_sA_end
+  @lane(@L_SA,
+    @move_to(@nextwords(3), @prevwords(3))
+  )
 }
 
@@ -490,38 +469,35 @@
   @setup_alu_shift
 
-  @lane_sA
-  [-
-    @lane_sA_end
-    @nextwords(9)
-    @prefill_fastlane(16) // Yes, 16 to capture the LSB
-
-    @nextword
-    [
-      -
+  @lane(@L_SA,
+    [-
+      @lane_end(@L_SA)
+      @nextwords(9)
+      @prefill_fastlane(16) // Yes, 16 to capture the LSB
 
-      @lane_sA
-      @move_l
       @nextword
-      @lane_sA_end
+      [-
 
-      @nextword
-    ]
+        @lane(@L_SA,
+          @move_l
+          @nextword
+        )
 
-    @goto_ip_left
-    @lane_sA
-  ]
-  @lane_sA_end
+        @nextword
+      ]
 
-  @lane_sA
-  @nextwords(9)
-  @clear
-  @prevwords(9)
-  @lane_sA_end
+      @goto_ip_left
+      @lane_start(@L_SA)
+    ]
+  )
+
+  @lane(@L_SA,
+    @nextwords(9)
+    @clear
+    @prevwords(9)
+  )
 
   @bin2dec
 
-  @lane_sA
-  [->+<]
-  @lane_sA_end
+  @lane(@L_SA, [->+<]) // MARK: Candidate for extract
 }
 
@@ -529,77 +505,73 @@
   @setup_alu_shift
 
-  @lane_sA
-  [-
-    @lane_sA_end
-    @nextwords(9)
-    @prefill_fastlane(16) // Yes, 16 to capture the LSB
-    @nextword
-    @goto_zero_right_lane
-
-    @prevword
-    [
-      -
+  @lane(@L_SA,
+    [-
+      @lane_end(@L_SA)
+      @nextwords(9)
+      @prefill_fastlane(16) // Yes, 16 to capture the LSB
+      @nextword
+      @goto_zero_right_lane
 
-      @lane_sA
-      @move_r
       @prevword
-      @lane_sA_end
+      [
+        -
 
-      @prevword
-    ]
+        @lane(@L_SA,
+          @move_r
+          @prevword
+        )
 
-    @goto_ip_left
-    @lane_sA
-  ]
-  @lane_sA_end
+        @prevword
+      ]
+
+      @goto_ip_left
+      @lane_start(@L_SA)
+    ]
+  )
 
-  @lane_sA
-  @nextwords(26)
-  @clear
-  @prevwords(26)
-  @lane_sA_end
+  @lane(@L_SA,
+    @nextwords(26)
+    @clear
+    @prevwords(26)
+  )
 
   @bin2dec
 
-  @lane_sA
-  [->+<]
-  @lane_sA_end
+  @lane(@L_SA, [->+<])
 }
 
 #define _alu_slt_different_sign {
   // If the sign is different, then we just move rs's sign to the result cell
-  @lane_sA
-  @prevword
+  @lane(@L_SA,
+    @prevword
 
-  @move_to(@prevwords(8) >, < @nextwords(8))
-  <
-  @nextwords(8)
-  @lane_sA_end
+    @move_to(@prevwords(8) >, < @nextwords(8))
+    <
+    @nextwords(8)
+  )
 }
 
 #define _alu_slt_same_sign {
-  @lane_sA
-  @nextwords(2)
-  // Clean the old binary representations
-  {repeat(16, @clear @nextword)}
-  >
-  {repeat(16, @clear @prevword)}
-  <
-  @prevwords(2)
+  @lane(@L_SA,
+    @nextwords(2)
+    // Clean the old binary representations
+    {repeat(16, @clear @nextword)}
+    >
+    {repeat(16, @clear @prevword)}
+    <
+    @prevwords(2)
 
-  @prevwords(10)
+    @prevwords(10)
 
-  @move_r
-  @prevword >
-  @move_r <
-  @lane_sA_end
+    @move_r
+    @prevword >
+    @move_r <
+  )
 
   @_cmp_unsigned_lt
 
-  @lane_sA
-  [->+<]
+  @lane(@L_SA, [->+<])
 
   @nextwords(8)
-  @lane_sA_end
 }
 
@@ -607,6 +579,5 @@
 
   @prevwords(2)
-  @lane_sA
-
+  @lane_start(@L_SA) // MARK: Bad Pavlo, starts at sA, ends at sB
   [-@nextword+@nextword+@prevwords(2)]@nextwords(2)
 
@@ -614,12 +585,11 @@
   [->+<]>
   [-@nextwords(2)+@nextword+@prevwords(3)]@nextwords(3)
-  @lane_sB_end
+  @lane_end(@L_SB)
 
   @dec2bin(@sA)
-
   @dec2bin(@sB)
 
   @nextwords(10)
-  @lane_sA
+  @lane_start(@L_SA)
 
   [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
@@ -633,40 +603,38 @@
   >+
 
-  @switch(3, @default, @lane_sB_end, @lane_sB)
-  @case(3, @_alu_slt_same_sign, @lane_sB_end, @lane_sB)
-  @case(2, @_alu_slt_different_sign, @lane_sB_end, @lane_sB) // When signs are different, the one with 0 is bigger. We can just copy the sign of the second operand
-  @case(1, @_alu_slt_same_sign, @lane_sB_end, @lane_sB)
+  @switch(3, @default, @lane_end(@L_SB), @lane_start(@L_SB))
+  @case(3, @_alu_slt_same_sign, @lane_end(@L_SB), @lane_start(@L_SB))
+  @case(2, @_alu_slt_different_sign, @lane_end(@L_SB), @lane_start(@L_SB)) // When signs are different, the one with 0 is bigger. We can just copy the sign of the second operand
+  @case(1, @_alu_slt_same_sign, @lane_end(@L_SB), @lane_start(@L_SB))
 
   @prevwords(8)
-  @lane_sB_end
+  @lane_end(@L_SB)
 
   // Cleanup
   @prevword
-  @lane_sA
-  @clear > @clear <
-  @lane_sA_end
+  @lane(@L_SA, @clear > @clear <)
   @nextword
 
-  @lane_sA
-  @nextwords(8)
-  {repeat(18, @clear >)}
-  >
-  {repeat(18, @clear <)}
-  <
-  @prevwords(8)
-  @lane_sA_end
+  @lane(@L_SA,
+    @nextwords(8)
+    {repeat(18, @clear >)}
+    >
+    {repeat(18, @clear <)}
+    <
+    @prevwords(8)
+  )
 }
 
 #define alu_sltu {
-  @lane_sA
-  @prevwords(2)
-  @move_r_n(2)
-  @prevwords(3)
-  @move_to(@nextwords(3) >, < @prevwords(3)) <
-  @lane_sA_end
+  @lane(@L_SA,
+    @prevwords(2)
+    @move_r_n(2)
+    @prevwords(3)
+    @move_to(@nextwords(3) >, < @prevwords(3)) <
+  )
+
   @_cmp_unsigned_lt
-  @lane_sA
-  [->+<]
-  @lane_sA_end
+
+  @lane(@L_SA, [->+<])
 }
 
@@ -698,8 +666,7 @@
   @goto_ip_word
   @prevwords(2)
-  @lane_sA // First op param is BANK
-  [->+@nextwords(2)+@prevwords(2)<]@nextwords(2)
-   // MARK: I feel I did something like this already, check
-  @lane_sA_end
+  @lane(@L_SA, // First op param is BANK
+    [->+@nextwords(2)+@prevwords(2)<]@nextwords(2)
+  )
 
   // MARK: Candidate for "set pcb"
@@ -709,40 +676,43 @@
   @lane_reg_end
   @goto_ip_word
-  @lane_sB
-  [-
-    @lane_sB_end
-    @prevword
-    @goto_start
-    @goto_PCB
-    +
-    @lane_reg_end
-    @goto_ip_word
-    @lane_sB
-  ]
-  @lane_sB_end
+  @lane(@L_SB,
+    [-
+      @lane_end(@L_SB)
+      @prevword
+      @goto_start
+      @goto_PCB
+      +
+      @lane_reg_end
+      @goto_ip_word
+      @lane_start(@L_SB)
+    ]
+  )
 
   @prevwords(3)
-  @lane_sA // Second op param is ADDR
-  [->+@nextwords(3)+@prevwords(3)<]@nextwords(3)
-  @lane_sA_end
+  @lane(@L_SA, // Second op param is ADDR
+    [->+@nextwords(3)+@prevwords(3)<]@nextwords(3)
+  )
 
   // MARK: Candidate for "set pc"
   @prevword
   @goto_start
-  @nextword @goto_PC @clear
+  @nextword
+
+  @goto_PC @clear
   @lane_reg_end
+
   @goto_ip_word
-  @lane_sB
-  [-
-    @lane_sB_end
-    @prevword
-    @goto_start
-    @nextword @goto_PC
-    +
-    @lane_reg_end
-    @goto_ip_word
-    @lane_sB
-  ]
-  @lane_sB_end
+  @lane(@L_SB,
+    [-
+      @lane_end(@L_SB)
+      @prevword
+      @goto_start
+      @nextword @goto_PC
+      +
+      @lane_reg_end
+      @goto_ip_word
+      @lane_start(@L_SB)
+    ]
+  )
   // THEN update fastlane
 
@@ -752,7 +722,5 @@
   [
     @fastlane_end
-    @lane_ptr
-    +
-    @lane_ptr_end
+    @lane(@L_PTR, +)
     @fastlane
     @prevword
@@ -761,5 +729,5 @@
 
   @nextword
-  @ptr_end
+  @goto_ptr_end
 
   // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
@@ -774,59 +742,57 @@
 
   @nextword
-  @ptr_end
+  @goto_ptr_end
 
   @prevword
-  @lane_sA
-    @set(@BANK_SIZE)
-  @lane_sA_end
-  @lane_sB
-    @set(@CMD_SIZE)
-  @lane_sB_end
+  @lane(@L_SA, @set(@BANK_SIZE))
+  @lane(@L_SB, @set(@CMD_SIZE))
 
   @prevword
-  @lane_sB // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
+  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
     @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
     @nextword @clear < @clear > @prevword // MARK: Now let's just clear the fuck out
-  @lane_sB_end
+  )
 
   @prevword
-  @lane_sB
-  @nextwords(2)
-    @set(@CMD_SIZE)
-  @prevwords(2)
 
-  // So now, @CMD_SIZE * PC times we need to :
-  @nextwords(2)
-  @times // @CMD_SIZE times
-    // Copy PC to sA
+  @lane(@L_SB,
+    @nextwords(2)
+      @set(@CMD_SIZE)
     @prevwords(2)
-    [-<+@nextword+@prevword>]
-     <@nextword
-    [->@prevword+@nextword<]
-    @prevword>
-
-    @times // PC times
-      @lane_sB_end
-      @ptr_start
-
-      @nextword @fastlane @goto_zero_right_lane + @goto_zero_left_lane @fastlane_end
-
-      @nextword
-      @ptr_end
-      @prevwords(3)
-      @lane_sB
 
+    // So now, @CMD_SIZE * PC times we need to :
+    @nextwords(2)
+    @times // @CMD_SIZE times
+      // Copy PC to sA
+      @prevwords(2)
+      [-<+@nextword+@prevword>]
+       <@nextword
+      [->@prevword+@nextword<]
+      @prevword>
+
+      @times // PC times
+        @lane_end(@L_SB)
+        @goto_ptr_start
+
+        @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
+
+        @nextword
+        @goto_ptr_end
+        @prevwords(3)
+        @lane_start(@L_SB)
+      @endtimes
+
+      <[->+<]>
+      @nextwords(2)
     @endtimes
 
-    <[->+<]>
+    @prevwords(2)
+    @clear
     @nextwords(2)
-  @endtimes
+  )
+
 
-  @prevwords(2)
-  @clear
-  @nextwords(2)
 
-  @lane_sB_end
-  @ptr_start
+  @goto_ptr_start
   @nextword
   @ptr_cleanup
@@ -835,5 +801,5 @@
 
   @prevword
-  @fastlane @clear @fastlane_end // We need 0 in the last fastlane pos
+  @fl(@clear) // We need 0 in the last fastlane pos
 }
 
@@ -842,40 +808,35 @@
 // MARK: -- Bin ops
 #define bit_and {
-  @lane_sA
-  [->+<]>+[-<+>]<
-  @switch(3, @default, @lane_sA_end, @lane_sA)
-  @case(3, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA)
-  @case(2, @clear, @lane_sA_end, @lane_sA)
-  @case(1, @clear, @lane_sA_end, @lane_sA)
-  @lane_sA_end
-  @lane_sB
-  [-<+>]<
-  @lane_sA_end
+  @lane(@L_SA,
+    [->+<]>+[-<+>]<
+    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(2, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
+  )
+  @lane(@L_SB, [-<+>]) // copy b to a
 }
 
 #define bit_or {
-  @lane_sA
-  [->+<]>+[-<+>]<
-  @switch(3, @default, @lane_sA_end, @lane_sA)
-  @case(3, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA)
-  @case(2, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA)
-  @case(1, @clear, @lane_sA_end, @lane_sA)
-  @lane_sA_end
-  @lane_sB
-  [-<+>]<
-  @lane_sA_end
+  @lane(@L_SA,
+    [->+<]>+[-<+>]<
+    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
+  )
+
+  @lane(@L_SB, [-<+>])
 }
 
 #define bit_xor {
-  @lane_sA
-  [->+<]>+[-<+>]<
-  @switch(3, @default, @lane_sA_end, @lane_sA)
-  @case(3, @clear, @lane_sA_end, @lane_sA)
-  @case(2, @lane_sB @set(1) @lane_sB_end, @lane_sA_end, @lane_sA)
-  @case(1, @clear, @lane_sA_end, @lane_sA)
-  @lane_sA_end
-  @lane_sB
-  [-<+>]<
-  @lane_sA_end
+  @lane(@L_SA,
+    [->+<]>+[-<+>]<
+    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(3, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
+    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
+  )
+  @lane(@L_SB, [-<+>])
 }
 
@@ -911,12 +872,13 @@
 }
 
-#define sb0a @set_bit_0(@lane_sA, @lane_sA_end)
-#define sb1a @set_bit_1(@lane_sA, @lane_sA_end)
+#define sb0a @set_bit_0(@lane_start(@L_SA), @lane_end(@L_SA))
+#define sb1a @set_bit_1(@lane_start(@L_SA), @lane_end(@L_SA))
 
-#define sb0b @set_bit_0(@lane_sB, @lane_sB_end)
-#define sb1b @set_bit_1(@lane_sB, @lane_sB_end)
+#define sb0b @set_bit_0(@lane_start(@L_SB), @lane_end(@L_SB))
+#define sb1b @set_bit_1(@lane_start(@L_SB), @lane_end(@L_SB))
 
-#define scratch_lane(n) {if(n, @lane_sA, @lane_sB)}
-#define scratch_lane_end(n) {if(n, @lane_sA_end, @lane_sB_end)}
+// TODO: Think if this is really necessary.
+#define scratch_lane(n) {if(n, @lane_start(@L_SA), @lane_start(@L_SB))}
+#define scratch_lane_end(n) {if(n, @lane_end(@L_SA), @lane_end(@L_SB))}
 
 #define sA 1
@@ -928,21 +890,19 @@
 
 #define b2d_add_dec {
-  @lane_sB
-  [-
-    @lane_sB_end
-    @set(1)
-    @goto_zero_left_lane
-    @lane_sA
-    @inc(1)
-    @lane_sA_end
-    @nextword
-    @goto_zero_right_lane
-    @prevword
-    @lane_sB
-  ]
-  @lane_sB_end
+  @lane(@L_SB,
+    [-
+      @lane_end(@L_SB)
+      @set(1)
+      @goto_zero_left_lane
+      @lane(@L_SA, @inc(1))
+      @nextword
+      @goto_zero_right_lane
+      @prevword
+      @lane_start(@L_SB)
+    ]
+  )
 }
 
-#define b2d_skip_bit @lane_sB @clear @lane_sB_end
+#define b2d_skip_bit @lane(@L_SB, @clear)
 
 // Division layout is n, 0, d, 0, 0, 0, 0
@@ -1021,50 +981,50 @@
 #define _cmp_unsigned_lt {
 // Requires [0, 0, 0, b, a, 0, 0]
-  @lane_sA
+  @lane(@L_SA,
 
-  // If one of them is zero, then the other one is zero too.
-  // So we can just gtfo.
-  // Let's copy b to scratch
-  >
-  [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_r_n(2)
-  <
-  @prevword
+    // If one of them is zero, then the other one is zero too.
+    // So we can just gtfo.
+    // Let's copy b to scratch
+    >
+    [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_r_n(2)
+    <
+    @prevword
 
-  [->-<]+>[<->[-]]< // What the fuck is this sorcery?
-  +
-  // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
-  @switch(2, @default, >, <)
-    @case(2, @nextword @clear < @clear > @prevword, >, <) // Both were 0, gtfo
-    @case(1, @_cmp_unsigned_neq_lt, >, <) // They were not, compare
-  @nextword
+    [->-<]+>[<->[-]]< // What the fuck is this sorcery?
+    +
+    // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
+    @switch(2, @default, >, <)
+      @case(2, @nextword @clear < @clear > @prevword, >, <) // Both were 0, gtfo
+      @case(1, @_cmp_unsigned_neq_lt, >, <) // They were not, compare
+    @nextword
 
-  @lane_sA_end
+  )
 }
 
 // MARK: ------ Opcode Handlers ---------
 
-#define add  @lane_sB_end @two_registers_op(@alu_add ) @lane_sB
-#define sub  @lane_sB_end @two_registers_op(@alu_sub ) @lane_sB
-#define and  @lane_sB_end @two_registers_op(@alu_and ) @lane_sB
-#define or   @lane_sB_end @two_registers_op(@alu_or  ) @lane_sB
-#define xor  @lane_sB_end @two_registers_op(@alu_xor ) @lane_sB
-#define sl   @lane_sB_end @two_registers_op(@alu_sl  ) @lane_sB
-#define sr   @lane_sB_end @two_registers_op(@alu_sr  ) @lane_sB
-#define slt  @lane_sB_end @two_registers_op(@alu_slt ) @lane_sB
-#define sltu @lane_sB_end @two_registers_op(@alu_sltu) @lane_sB
-
-#define addi @lane_sB_end @one_register_op(@alu_add  ) @lane_sB
-#define andi @lane_sB_end @one_register_op(@alu_and  ) @lane_sB
-#define ori  @lane_sB_end @one_register_op(@alu_or   ) @lane_sB
-#define xori @lane_sB_end @one_register_op(@alu_xor  ) @lane_sB
-#define li   @lane_sB_end @no_register_op( @alu_or   ) @lane_sB
-#define sli  @lane_sB_end @one_register_op(@alu_sl   ) @lane_sB
-#define sri  @lane_sB_end @one_register_op(@alu_sr   ) @lane_sB
-
-#define load @lane_sB_end @one_register_op(@nop  ) @lane_sB
-#define stor @lane_sB_end @one_register_op(@nop   ) @lane_sB
-
-#define j    $ @lane_sB_end @one_register_op(@nop   ) @lane_sB
-#define jal  @lane_sB_end @two_registers_op_no_set(@ins_jal ) @lane_sB
+#define add  @lane_end(@L_SB) @two_registers_op(@alu_add ) @lane_start(@L_SB)
+#define sub  @lane_end(@L_SB) @two_registers_op(@alu_sub ) @lane_start(@L_SB)
+#define and  @lane_end(@L_SB) @two_registers_op(@alu_and ) @lane_start(@L_SB)
+#define or   @lane_end(@L_SB) @two_registers_op(@alu_or  ) @lane_start(@L_SB)
+#define xor  @lane_end(@L_SB) @two_registers_op(@alu_xor ) @lane_start(@L_SB)
+#define sl   @lane_end(@L_SB) @two_registers_op(@alu_sl  ) @lane_start(@L_SB)
+#define sr   @lane_end(@L_SB) @two_registers_op(@alu_sr  ) @lane_start(@L_SB)
+#define slt  @lane_end(@L_SB) @two_registers_op(@alu_slt ) @lane_start(@L_SB)
+#define sltu @lane_end(@L_SB) @two_registers_op(@alu_sltu) @lane_start(@L_SB)
+
+#define addi @lane_end(@L_SB) @one_register_op(@alu_add  ) @lane_start(@L_SB)
+#define andi @lane_end(@L_SB) @one_register_op(@alu_and  ) @lane_start(@L_SB)
+#define ori  @lane_end(@L_SB) @one_register_op(@alu_or   ) @lane_start(@L_SB)
+#define xori @lane_end(@L_SB) @one_register_op(@alu_xor  ) @lane_start(@L_SB)
+#define li   @lane_end(@L_SB) @no_register_imm1_op( @alu_or   ) @lane_start(@L_SB)
+#define sli  @lane_end(@L_SB) @one_register_op(@alu_sl   ) @lane_start(@L_SB)
+#define sri  @lane_end(@L_SB) @one_register_op(@alu_sr   ) @lane_start(@L_SB)
+
+#define load @lane_end(@L_SB) @one_register_op(@nop  ) @lane_start(@L_SB)
+#define stor @lane_end(@L_SB) @one_register_op(@nop   ) @lane_start(@L_SB)
+
+#define jal   @lane_end(@L_SB) @no_register_imm2_op(@ins_jal   ) @lane_start(@L_SB)
+#define jalr  @lane_end(@L_SB) @two_registers_op_no_set(@ins_jal ) @lane_start(@L_SB)
 
 // MARK: ------------ MAIN ---------------
@@ -1076,40 +1036,30 @@
 @nextword
 #define REG_VALUES {1,0,3,4,5,6,0,2,9,10}
-@lane_reg
+@lane(@L_REG,
   {for(v in @REG_VALUES, @set(v) @nextword)}
-@lane_reg_end
+)
 
 @goto_start_slow
 
 // MARK: -- Program code
-@fillword(@T_OP, @OP_HALT, 0) // First op should always be halt
+@instr(@OP_HALT, 0) // First op should always be halt
 
 // ALWAYS go past the registers.
-{repeat(@REG_ZONE, @fillword(@T_OP, @OP_NOP, 1))}
+{repeat(@REG_ZONE, @instr1(@OP_NOP))}
 
-@fillword(@T_VAL, @R6, 1) // rt
-@fillword(@T_VAL, @R5, 1) // rs
-@fillword(@T_VAL, @R0, 1) // rd
-@fillword(@T_OP,  @OP_JAL, 0)
+@instr1(2) // rt
+@instr1(1) // rs
+@instr1(@R0) // rd
+@instr0(@OP_JAL)
 
-@fillword(@T_VAL, 1, 0) // rt
-@fillword(@T_VAL, @R6, 0) // rs
-@fillword(@T_VAL, @R5, 0) // rd
-@fillword(@T_OP,  @OP_SRI, 0)
+@instr0(1) // rt
+@instr0(@R6) // rs
+@instr0(@R5) // rd
+@instr0(@OP_SRI)
 
-@fillword(@T_OP, @OP_NOP, 0)
-@fillword(@T_OP, @OP_NOP, 0)
-@fillword(@T_OP, @OP_NOP, 0)
-@fillword(@T_OP, @OP_HALT, 0)
-
-//@fillword(@T_VAL, @R4, 1) // rt
-//@fillword(@T_VAL, @R3, 1) // rs
-//@fillword(@T_VAL, @R3, 1) // rd
-//@fillword(@T_OP, @OP_SUB, 1)
-
-//@fillword(@T_VAL, @R4, 1) // rt
-//@fillword(@T_VAL, @R3, 1) // rs
-//@fillword(@T_VAL, @R3, 1) // rd
-//@fillword(@T_OP,  @OP_XOR, 0)
+@instr0(@OP_NOP)
+@instr0(@OP_NOP)
+@instr0(@OP_NOP)
+@instr0(@OP_HALT)
 
 // MARK: -- Program code end
@@ -1134,37 +1084,35 @@
 
   @goto_ip_word
-  @lane_value // Now we are at the opcode
-  @copy_to_A
-  @lane_value_end
-  @lane_sA
-  @inc(1) // To properly work with switch statement
-
-  // MARK: ------- Opcode Switch
-  @switch(21, @default, >, <)
-    @case(21, @jal, >, <)
-    @case(20, @j, >, <)
-
-    @case(19, @stor, >, <)
-    @case(18, @load, >, <)
-
-    @case(17, @sri, >, <)
-    @case(16, @sli, >, <)
-    @case(15, @li, >, <)
-    @case(14, @xori, >, <)
-    @case(13, @ori, >, <)
-    @case(12, @andi, >, <)
-    @case(11, @addi, >, <)
-    @case(10, @sltu, >, <)
-    @case(9,  @slt, >, <)
-    @case(8,  @sr, >, <)
-    @case(7,  @sl, >, <)
-    @case(6,  @xor, >, <)
-    @case(5,  @or, >, <)
-    @case(4,  @and, >, <)
-    @case(3,  @sub, >, <)
-    @case(2,  @add, >, <)
-    @case(1,  @lane_sB_end @prevword @goto_start @set(@STATE_HALT) @goto_ip_word @lane_sB, >, <)
-
-  @lane_sA_end
+  @lane(@L_CODE, @copy_to_A)
+  @lane(@L_SA,
+    @inc(1) // To properly work with switch statement
+
+    // MARK: ------- Opcode Switch
+    @switch(21, @default, >, <)
+      @case(@OP_JALR,  @jalr, >, <)
+      @case(@OP_JAL,   @jal, >, <)
+
+      @case(@OP_STOR,  @stor, >, <)
+      @case(@OP_LOAD,  @load, >, <)
+
+      @case(@OP_SRI,   @sri, >, <)
+      @case(@OP_SLI,   @sli, >, <)
+      @case(@OP_LI,    @li, >, <)
+      @case(@OP_XORI,  @xori, >, <)
+      @case(@OP_ORI,   @ori, >, <)
+      @case(@OP_ANDI,  @andi, >, <)
+      @case(@OP_ADDI,  @addi, >, <)
+      @case(@OP_SLTU,  @sltu, >, <)
+      @case(@OP_SLT,   @slt, >, <)
+      @case(@OP_SR,    @sr, >, <)
+      @case(@OP_SL,    @sl, >, <)
+      @case(@OP_XOR,   @xor, >, <)
+      @case(@OP_OR,    @or, >, <)
+      @case(@OP_AND,   @and, >, <)
+      @case(@OP_SUB,   @sub, >, <)
+      @case(@OP_ADD,   @add, >, <)
+      @case(@OP_HALT,  @lane_end(@L_SB) @prevword @goto_start @set(@STATE_HALT) @goto_ip_word @lane_start(@L_SB), >, <)
+  )
+
   @move_ip_next_command
````

### 22. Branches and memory

`git show f6178866:src/experiments/cpu.bfm`

Changes since 21 (`57f7891a`):

````diff
@@ -1,4 +1,7 @@
 // MARK: ------------- START -------------
 
+#define FALSE 0
+#define TRUE  1
+
 #define clear [-]
 #define inc(n) {repeat(n, +)}
@@ -10,4 +13,5 @@
 #define set_int_max @clear -
 
+
 // Aliases for readability
 #define right(n) @next(n)
@@ -16,38 +20,29 @@
 #define set(n) @clear @inc(n)
 
-// If current cell is non-zero, execute then clear
-#define if [
-#define endif @clear]
+// If current cell is non-zero, clear then execute
+#define if [ @clear
+#define endif ]
 
 // While current cell is non-zero
-#define while [
-#define endwhile ]
-
-#define times [-
-#define endtimes ]
+#define while(code) [code]
+#define times(code) [- code]
 
 // Basic loop n times
-#define loop(n) @clear @inc(n)[@dec(1)
-#define endloop ]
 
 #define default [@clear]
-#define switch(n_branches, default, flag, x) flag [-]+ x {repeat(n_branches, [-)} default
+#define switch(n_branches, default, flag, x) flag @clear+ x {repeat(n_branches, [-)} default
 #define case(n, code, flag, x) flag [@clear code] x ]
 
-// ===== ADVANCED PATTERNS =====
-
-// Find next zero cell to the right
-#define find_zero [>]
-
 // ===== DEBUG HELPERS =====
 
 // Create a "breakpoint" (infinite loop)
-#define break @clear @inc(1) []
+#define break @clear @inc(1) [$]
 #define halt @break
 
 // MARK: ----- Lane Constants
 
+#define STATE_SETUP   3
 #define STATE_RUNNING 2
-#define STATE_HALT 1
+#define STATE_HALT    1
 
 #define BANK_SIZE 128 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
@@ -103,11 +98,18 @@
 
 #define OP_LOAD 17
+
 #define OP_STOR 18
 
-#define OP_JAL   19
-#define OP_JALR  20
+#define OP_JAL  19
+#define OP_JALR 20
+
+#define OP_BEQ  21
+#define OP_BNE  22
+#define OP_BLT  23
+#define OP_BGE  24
 
 // MARK: ----- Register Constants
-#define REG_ZONE 20
+#define REG_ZONE_W  20
+#define REG_ZONE_CW 5
 
 #define R0   0
@@ -150,4 +152,5 @@
 #define fastlane @nextword <
 #define fastlane_end > @prevword
+
 #define fl(code) @fastlane code @fastlane_end
 
@@ -170,7 +173,9 @@
 #define set_lane(lane, v) @lane(lane, @set(v))
 
-#define instr(value, ftl) + @lane(@L_CODE, @set(value)) @fastlane @set(ftl) @fastlane_end @nextword
-#define instr1(value) @instr(value, 1)
-#define instr0(value) @instr(value, 0)
+#define instr(instrs) @nextwords(3) instrs @nextwords(5)
+
+#define _instr(value, ftl) + @lane(@L_CODE, @set(value)) @fl(@set(ftl)) @prevword
+#define i1(value) @_instr(value, 1)
+#define i0(value) @_instr(value, 0)
 
 #define move_to(dest, source) [-dest+source]dest
@@ -183,9 +188,9 @@
 
 #define goto_start_slow @goto_nonzero_left_lane
-#define goto_start @fastlane @goto_zero_left_lane @fastlane_end
+#define goto_start @fl(@goto_zero_left_lane)
 
 // To make sure it always works: go to start, and then go to IP from the left
-#define goto_ip_word @goto_start @nextword @fastlane @goto_zero_right_lane @fastlane_end
-#define goto_ip_left @fastlane @goto_nonzero_left_lane @nextword @fastlane_end
+#define goto_ip_word @goto_start @nextword @fl(@goto_zero_right_lane)
+#define goto_ip_left @fl(@goto_nonzero_left_lane @nextword)
 
 // MARK: -- IP movement
@@ -193,5 +198,9 @@
 // Requires to be on IP
 #define move_ip_next_command {
-  @fastlane {repeat(@CMD_SIZE, +@nextword)} @fastlane_end @prevword
+  @fl( {repeat(@CMD_SIZE, +@nextword)} ) @prevword
+  @goto_PC @inc(1) @lane_end(@L_REG)
+  // TODO: IF INCREMENT WRAPPED PC, NEED TO INC PCB!!!
+  @goto_ip_word
+  @prevword
 }
 
@@ -211,8 +220,8 @@
 // MARK: -- Registers Movement
 // TODO: Make these conform to "all goto ops go to word n lane L_START"
-#define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)}
-#define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)}
+#define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)} @nextword
+#define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)} @nextword
 
-#define copy_pc_ra {
+#define _copy_pc_ra {
   @copy_reg_to_A_via_B
 
@@ -222,5 +231,5 @@
 
   @lane(@L_SA,
-    @while -
+    @times(
       @lane_end(@L_SA)
       @nextwords(2)
@@ -230,5 +239,5 @@
       @prevwords(2)
       @lane_start(@L_SA)
-    @endwhile
+    )
   )
 }
@@ -239,4 +248,5 @@
 
 #define copy_value_to_A @lane(@L_CODE, @copy_to_A)
+#define copy_value_to_B @lane(@L_CODE, @copy_to_B)
 
 #define copy_reg_to_A_via_B @lane(@L_REG, [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<<)
@@ -245,5 +255,5 @@
 #define mark_register(offs) {
   @lane(@L_SA, // MARK: do lane times
-    [-
+    @times(
       @lane_end(@L_SA)
       @goto_start
@@ -259,5 +269,5 @@
       offs
       @lane_start(@L_SA)
-    ]
+    )
   )
 }
@@ -275,5 +285,5 @@
 
   @lane(@L_SA,
-    [-
+    @times(
       @lane_end(@L_SA)
       @goto_start
@@ -285,5 +295,5 @@
       @lane(@L_SB, @goto_nonzero_left_lane)
       @lane_start(@L_SA)
-    ]
+    )
   )
 }
@@ -319,6 +329,5 @@
 #define move_result_to_destination_register {
   @lane(@L_SB,
-    @while
-      -
+    @times(
       @lane_end(@L_SB)
       @prevword
@@ -327,5 +336,5 @@
       @goto_ip_word
       @lane_start(@L_SB)
-    @endwhile
+    )
   )
 }
@@ -342,4 +351,29 @@
 }
 
+// MARK: -- math and logic
+
+#define eq(tox, toy) [-toy-tox]+toy[tox-toy[-]] tox
+#define not(totemp, tox) - [totemp-tox-] totemp[tox+totemp-] tox
+#define neq(tox, toy) @eq(tox, toy) @not(tox, toy)
+
+// Ok. This abomination works ONLY in sA, required layout words: [0, y, >x, [0, 1]]
+#define lt {
+  @nextword > + < @prevword
+  +@prevword+@nextword
+
+  [-@prevword-[@prevword]@nextword @nextword]
+
+  >[-
+       // BLOCK (a>=b)
+      < @prevword @set(0) @nextword >
+  ]
+
+  @nextword[-
+       // BLOCK(a<b)
+    < @prevwords(2) - @nextword @set(1) @nextwords(2) >
+  ]
+
+  < @prevword @prevword
+}
 
 // MARK: -- simple_register_op
@@ -360,4 +394,10 @@
 }
 
+#define two_registers_branch_op(op) {
+  @fetch_from_register(@prevword)
+  @fetch_from_register(@prevword @prevword)
+  op
+}
+
 #define one_register_op(op) {
     @fetch_from_register(@prevwords(2))
@@ -403,8 +443,7 @@
   @prevword @prevword @prevword
   @lane(@L_SA,
-    @move_r_n(2)
-    [->+<]
-    >
-    @move_r
+    [-@nextword+@prevword]
+    @nextword
+    @move_to(@nextword @nextword>, < @prevword @prevword)
     <
   )
@@ -470,5 +509,5 @@
 
   @lane(@L_SA,
-    [-
+    @times(
       @lane_end(@L_SA)
       @nextwords(9)
@@ -476,5 +515,5 @@
 
       @nextword
-      [-
+      @times(
 
         @lane(@L_SA,
@@ -484,9 +523,9 @@
 
         @nextword
-      ]
+      )
 
       @goto_ip_left
       @lane_start(@L_SA)
-    ]
+    )
   )
 
@@ -506,5 +545,5 @@
 
   @lane(@L_SA,
-    [-
+    @times(
       @lane_end(@L_SA)
       @nextwords(9)
@@ -514,7 +553,6 @@
 
       @prevword
-      [
-        -
 
+      @times(
         @lane(@L_SA,
           @move_r
@@ -523,9 +561,9 @@
 
         @prevword
-      ]
+      )
 
       @goto_ip_left
       @lane_start(@L_SA)
-    ]
+    )
   )
 
@@ -577,5 +615,4 @@
 
 #define alu_slt {
-
   @prevwords(2)
   @lane_start(@L_SA) // MARK: Bad Pavlo, starts at sA, ends at sB
@@ -643,4 +680,87 @@
 // MARK: ---------- Instructions ---------
 
+#define _jump_to_bank_addr {
+  // MARK: START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
+  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
+  @prevword
+  @fl(
+    [
+      @fastlane_end
+      @lane(@L_PTR, +)
+      @fastlane
+      @prevword
+    ]
+  )
+
+  @nextword
+  @goto_ptr_end
+
+  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
+  @prevword
+  @fl([-@prevword])
+
+  @fl(@prefill_fastlane(@REG_ZONE_W))
+
+  @nextword
+  @goto_ptr_end
+
+  @prevword
+  @lane(@L_SA, @set(@BANK_SIZE))
+  @lane(@L_SB, @set(@CMD_SIZE))
+
+  @prevword
+  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
+    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
+    @nextword @clear < @clear > @prevword // MARK: Now let's just clear the fuck out
+  )
+
+  @prevword
+
+  @lane(@L_SB,
+    @nextwords(2)
+      @set(@CMD_SIZE)
+    @prevwords(2)
+
+    // So now, @CMD_SIZE * PC times we need to :
+    @nextwords(2)
+    @times( // @CMD_SIZE times
+      // Copy PC to sA
+      @prevwords(2)
+      [-<+@nextword+@prevword>]
+       <@nextword
+      [->@prevword+@nextword<]
+      @prevword>
+
+      @times( // PC times
+        @lane_end(@L_SB)
+        @goto_ptr_start
+
+        @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
+
+        @nextword
+        @goto_ptr_end
+        @prevwords(3)
+        @lane_start(@L_SB)
+      )
+
+      <[->+<]>
+      @nextwords(2)
+    )
+
+    @prevwords(2)
+    @clear
+    @nextwords(2)
+  )
+
+  @goto_ptr_start
+  @nextword
+  @ptr_cleanup
+  @nextword
+  @goto_ip_word
+
+  @prevword
+  @fl(@clear) // We need 0 in the last fastlane pos
+}
+
 #define ins_jal {
   @prevword
@@ -648,20 +768,11 @@
   @lane_reg_end
 
-  //@lane_sA
-  // pcb is two words after, move to it
-  // MARK: Copy PCB to RAB
-  @copy_pc_ra
+  @_copy_pc_ra
 
   @nextword
 
-  // MARK: Copy PC to RA
-  @copy_pc_ra
+  // Copy PC to RA
+  @_copy_pc_ra
 
-  // So this works like two register op.
-  // ACTUALLY it needs to also fetch PC and PCB.
-  // These two should be initialized to bank 1 and pc 0
-  // THEN put PC and PCB into RA and RAB.
-  // Both can be just done in place by copy — we know where they are
-  // THEN put fetched register values into PC and PCB
   @goto_ip_word
   @prevwords(2)
@@ -677,5 +788,5 @@
   @goto_ip_word
   @lane(@L_SB,
-    [-
+    @times(
       @lane_end(@L_SB)
       @prevword
@@ -686,5 +797,5 @@
       @goto_ip_word
       @lane_start(@L_SB)
-    ]
+    )
   )
 
@@ -704,5 +815,5 @@
   @goto_ip_word
   @lane(@L_SB,
-    [-
+    @times(
       @lane_end(@L_SB)
       @prevword
@@ -713,93 +824,237 @@
       @goto_ip_word
       @lane_start(@L_SB)
-    ]
+    )
   )
-  // THEN update fastlane
 
-  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
-  @prevword
-  @fastlane
-  [
-    @fastlane_end
-    @lane(@L_PTR, +)
-    @fastlane
-    @prevword
-  ]
-  @fastlane_end
+  // Now bank and addr are in word[-2] and word[-3]
 
-  @nextword
-  @goto_ptr_end
+  @_jump_to_bank_addr
+}
 
-  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
+#define ins_beq(should_inverse) @ins_branch(@eq(@nextword, @prevword), should_inverse)
+#define ins_blt(should_inverse) @ins_branch(@lt, should_inverse)
+
+#define ins_branch(cmp, should_inverse) {
   @prevword
-  @fastlane
-  [-@prevword]
-  @fastlane_end
 
-  @fastlane
-  @prefill_fastlane(@REG_ZONE)
-  @fastlane_end
+  @lane(@L_SA,
+    cmp
+    {if(should_inverse, @not(>, <), @nop)}
+  )
+  @lane_start(@L_SA)
 
-  @nextword
-  @goto_ptr_end
+  // Early exit
+  // Copy comparison result to here[-2]
+  [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))
 
-  @prevword
-  @lane(@L_SA, @set(@BANK_SIZE))
-  @lane(@L_SB, @set(@CMD_SIZE))
+  @eq(<, >)  // if zero
+  @if
+    @lane_end(@L_SA)
+    @nextword
+  @endif
 
-  @prevword
-  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
-    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
-    @nextword @clear < @clear > @prevword // MARK: Now let's just clear the fuck out
-  )
+  @prevword [-@nextword+@prevword] @nextword
 
-  @prevword
+  @if
+    @lane_end(@L_SA)
+
+    // Copy from PCB to word[-1][sA], extract and reuse for other branch commands
+    @goto_PCB
+    @lane_reg_end
+    @copy_reg_to_A_via_B
+
+    @lane(@L_SA,
+      @times(
+        @lane_end(@L_SA)
+        @goto_ip_word
+        @prevword
+        @lane(@L_SA, +)
+        @goto_PCB
+        @lane_reg_end
+        @lane_start(@L_SA)
+      )
+    )
+    @goto_ip_word // word[-1][sA] LOADED from PCB
+
+    // move it to word[-2]
+    @prevword
+
+    @lane(@L_SA,
+      @move_to(@prevword >, < @nextword) <
+    )
 
-  @lane(@L_SB,
     @nextwords(2)
-      @set(@CMD_SIZE)
-    @prevwords(2)
 
-    // So now, @CMD_SIZE * PC times we need to :
+    @prevword
+    @goto_PC
+    @lane_reg_end
+    @copy_reg_to_A_via_B
+
+    @lane(@L_SA,
+      @times(
+        @lane_end(@L_SA)
+        @goto_ip_word
+        @prevword
+        @lane(@L_SA, +)
+        @goto_PC
+        @lane_reg_end
+        @lane_start(@L_SA)
+      )
+    )
+    @goto_ip_word
+
+    @prevwords(3)
+    @copy_value_to_B
+
     @nextwords(2)
-    @times // @CMD_SIZE times
-      // Copy PC to sA
-      @prevwords(2)
-      [-<+@nextword+@prevword>]
-       <@nextword
-      [->@prevword+@nextword<]
-      @prevword>
+    @lane(@L_SA,
+      @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
+    )
 
-      @times // PC times
+    // Now we need to copy new calculated addr to PC
+    @lane(@L_SB,
+      [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))
+    )
+
+    @goto_PC @clear @lane_reg_end
+    @goto_ip_word
+    @prevwords(4)
+
+    @lane(@L_SB,
+      @times(
         @lane_end(@L_SB)
-        @goto_ptr_start
+        @goto_PC + @lane_reg_end
+        @goto_ip_word
+        @prevwords(4)
+        @lane_start(@L_SB)
+      )
+    )
+    @nextwords(4)
+    // Copied. Safe to jump!
 
-        @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
+    @_jump_to_bank_addr
 
-        @nextword
-        @goto_ptr_end
-        @prevwords(3)
+  @endif
+}
+
+#define mem_ptr_fill_banks(offs_from_ip) {
+  @lane(@L_SB,
+    @set_int_max
+  )
+  @lane(@L_SA,
+    @times(
+      >
+      @times(
+        @lane_end(@L_SB)
+        @goto_start
+        @lane(@L_PTR, @goto_zero_right_lane @inc(1))
+
+        @goto_ptr_start @nextword
+        @nextword @goto_ip_word
+        offs_from_ip
         @lane_start(@L_SB)
-      @endtimes
+      )
+      <
+    )
+  )
+  @lane(@L_SB, @clear)
+}
 
-      <[->+<]>
-      @nextwords(2)
-    @endtimes
+#define mem_ptr_fill(offs_from_ip) {
+  @lane(@L_SA,
+    @times(
+      @lane_end(@L_SA)
+      @goto_start
 
-    @prevwords(2)
-    @clear
-    @nextwords(2)
+      @lane(@L_PTR, @goto_zero_right_lane @inc(1))
+
+      @nextword @goto_ip_word
+      offs_from_ip
+      @lane_start(@L_SA)
+    )
   )
+}
+
+#define ins_stor {
+  @fetch_from_register(@prevword)
 
+  @prevwords(2)
 
+  @mem_ptr_fill_banks(@prevwords(2))
 
-  @goto_ptr_start
+  // Filling ptr lane up to the needed cell
+  @prevword
+  @mem_ptr_fill(@prevwords(3))
+  @nextwords(3)
+
+  // clear mem
+  @prevword
+  @goto_start
+  @goto_ptr_end
+  @prevword
+    @lane(@L_RAM, @clear)
+  @goto_start
   @nextword
+  @goto_ip_word
+
+  // memset
+  @prevword
+  @lane(@L_SA,
+    @times(
+      @lane_end(@L_SA)
+
+      @goto_start
+      @goto_ptr_end
+        @lane(@L_RAM, @inc(1))
+      @goto_start
+      @nextword
+      @goto_ip_word
+
+      @prevword
+      @lane_start(@L_SA)
+    )
+  )
+
+  @goto_start
   @ptr_cleanup
   @nextword
   @goto_ip_word
+}
 
+#define ins_load {
+  @prevwords(2)
+  @mem_ptr_fill_banks(@prevwords(2))
+
+  // Filling ptr lane up to the needed cell
   @prevword
-  @fl(@clear) // We need 0 in the last fastlane pos
+  @mem_ptr_fill(@prevwords(3))
+  @nextwords(3)
+
+  // memget
+  @prevword
+  @goto_start
+  @goto_ptr_end
+
+  @lane(@L_RAM,
+    @times(
+      @lane_end(@L_RAM)
+
+      @prevword @goto_ptr_start
+
+      @nextword @nextword
+      @goto_ip_word
+      @lane(@L_SB, @inc(1))
+      @prevword
+      @goto_start
+
+      @goto_ptr_end
+      @lane_start(@L_RAM)
+    )
+  )
+
+  @goto_start
+  @ptr_cleanup
+  @nextword
+  @goto_ip_word
 }
 
@@ -891,5 +1146,5 @@
 #define b2d_add_dec {
   @lane(@L_SB,
-    [-
+    @times(
       @lane_end(@L_SB)
       @set(1)
@@ -900,5 +1155,5 @@
       @prevword
       @lane_start(@L_SB)
-    ]
+    )
   )
 }
@@ -948,5 +1203,5 @@
   @b2d_setup
   @scratch_lane(@sB)
-  @while
+  @while(
     @prev(1)
     @inc(1)
@@ -956,5 +1211,5 @@
     @prevword
     @next(1)
-  @endwhile
+  )
   @scratch_lane_end(@sB)
   @b2d_cleanup
@@ -1004,36 +1259,61 @@
 // MARK: ------ Opcode Handlers ---------
 
-#define add  @lane_end(@L_SB) @two_registers_op(@alu_add ) @lane_start(@L_SB)
-#define sub  @lane_end(@L_SB) @two_registers_op(@alu_sub ) @lane_start(@L_SB)
-#define and  @lane_end(@L_SB) @two_registers_op(@alu_and ) @lane_start(@L_SB)
-#define or   @lane_end(@L_SB) @two_registers_op(@alu_or  ) @lane_start(@L_SB)
-#define xor  @lane_end(@L_SB) @two_registers_op(@alu_xor ) @lane_start(@L_SB)
-#define sl   @lane_end(@L_SB) @two_registers_op(@alu_sl  ) @lane_start(@L_SB)
-#define sr   @lane_end(@L_SB) @two_registers_op(@alu_sr  ) @lane_start(@L_SB)
-#define slt  @lane_end(@L_SB) @two_registers_op(@alu_slt ) @lane_start(@L_SB)
-#define sltu @lane_end(@L_SB) @two_registers_op(@alu_sltu) @lane_start(@L_SB)
-
-#define addi @lane_end(@L_SB) @one_register_op(@alu_add  ) @lane_start(@L_SB)
-#define andi @lane_end(@L_SB) @one_register_op(@alu_and  ) @lane_start(@L_SB)
-#define ori  @lane_end(@L_SB) @one_register_op(@alu_or   ) @lane_start(@L_SB)
-#define xori @lane_end(@L_SB) @one_register_op(@alu_xor  ) @lane_start(@L_SB)
-#define li   @lane_end(@L_SB) @no_register_imm1_op( @alu_or   ) @lane_start(@L_SB)
-#define sli  @lane_end(@L_SB) @one_register_op(@alu_sl   ) @lane_start(@L_SB)
-#define sri  @lane_end(@L_SB) @one_register_op(@alu_sr   ) @lane_start(@L_SB)
-
-#define load @lane_end(@L_SB) @one_register_op(@nop  ) @lane_start(@L_SB)
-#define stor @lane_end(@L_SB) @one_register_op(@nop   ) @lane_start(@L_SB)
-
-#define jal   @lane_end(@L_SB) @no_register_imm2_op(@ins_jal   ) @lane_start(@L_SB)
-#define jalr  @lane_end(@L_SB) @two_registers_op_no_set(@ins_jal ) @lane_start(@L_SB)
+#define ophandler(handler) @lane_end(@L_SB) handler @lane_start(@L_SB)
+
+#define add  @ophandler(@two_registers_op(@alu_add))
+#define sub  @ophandler(@two_registers_op(@alu_sub))
+#define and  @ophandler(@two_registers_op(@alu_and))
+#define or   @ophandler(@two_registers_op(@alu_or))
+#define xor  @ophandler(@two_registers_op(@alu_xor))
+#define sl   @ophandler(@two_registers_op(@alu_sl))
+#define sr   @ophandler(@two_registers_op(@alu_sr))
+#define slt  @ophandler(@two_registers_op(@alu_slt))
+#define sltu @ophandler(@two_registers_op(@alu_sltu))
+
+#define addi @ophandler(@one_register_op(@alu_add))
+#define andi @ophandler(@one_register_op(@alu_and))
+#define ori  @ophandler(@one_register_op(@alu_or))
+#define xori @ophandler(@one_register_op(@alu_xor))
+#define li   @ophandler(@no_register_imm1_op(@alu_or))
+#define sli  @ophandler(@one_register_op(@alu_sl))
+#define sri  @ophandler(@one_register_op(@alu_sr))
+
+#define load @ophandler(@two_registers_op(@ins_load))
+#define stor @ophandler(@two_registers_op_no_set(@ins_stor))
+
+#define jal   @ophandler(@no_register_imm2_op(@ins_jal))
+#define jalr  @ophandler(@two_registers_op_no_set(@ins_jal))
+
+#define beq  @ophandler(@two_registers_branch_op(@ins_beq(@FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
+#define bne  @ophandler(@two_registers_branch_op(@ins_beq(@TRUE)))
+#define blt  @ophandler(@two_registers_branch_op(@ins_blt(@FALSE)))
+#define bge  @ophandler(@two_registers_branch_op(@ins_blt(@TRUE)))
+
+#define opcase(op, han) @case(op,  han, >, <)
+
+#define program_start(w1, w2, w3, w4) {
+  {repeat(@REG_ZONE_CW,
+    @instr(@i1(@OP_NOP) @i1(0) @i1(0) @i1(0)) // should use only @i1
+  )}
+
+  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
+}
+
+#define cmd(w1, w2, w3, w4) {
+  @instr(@i0(w1) @i0(w2) @i0(w3) @i0(w4))
+}
+
+#define program_end {
+  @cmd(  @OP_HALT, @OP_NOP, @OP_NOP, @OP_NOP)
+}
 
 // MARK: ------------ MAIN ---------------
 // Set START marker
-@set(@STATE_RUNNING)
+@set(@STATE_SETUP)
 
 // MARK: -- Set registers
 @nextword
 @nextword
-#define REG_VALUES {1,0,3,4,5,6,0,2,9,10}
+#define REG_VALUES {0,1,3,4,5,6,7,8,9,10}
 @lane(@L_REG,
   {for(v in @REG_VALUES, @set(v) @nextword)}
@@ -1041,25 +1321,15 @@
 
 @goto_start_slow
+@nextword
 
 // MARK: -- Program code
-@instr(@OP_HALT, 0) // First op should always be halt
-
-// ALWAYS go past the registers.
-{repeat(@REG_ZONE, @instr1(@OP_NOP))}
-
-@instr1(2) // rt
-@instr1(1) // rs
-@instr1(@R0) // rd
-@instr0(@OP_JAL)
 
-@instr0(1) // rt
-@instr0(@R6) // rs
-@instr0(@R5) // rd
-@instr0(@OP_SRI)
-
-@instr0(@OP_NOP)
-@instr0(@OP_NOP)
-@instr0(@OP_NOP)
-@instr0(@OP_HALT)
+@program_start(@OP_STOR, @R5,  @R0,  @R7 ) //  stor r5, r0, 7
+@cmd(          @OP_LOAD, @R3,  @R0,  @R7 ) //  load r5, r0, r4
+// @cmd(          @OP_SRI,  @R5,  @R6,  1   )
+// @cmd(          @OP_SRI,  @R5,  @R6,  1   )
+// @cmd(          @OP_SRI,  @R5,  @R6,  1   )
+// @cmd(          @OP_SRI,  @R5,  @R6,  1   )
+@program_end
 
 // MARK: -- Program code end
@@ -1068,8 +1338,9 @@
 @clear_to_zero_left_lane
 @nextword
+@set(@STATE_RUNNING)
 
 // MARK: -- Main loop
-@while
-[->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
+@while(
+  [->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
   >
   @switch(2, @default, >, <)
@@ -1077,5 +1348,5 @@
   @case(@STATE_HALT, @clear <<@clear>>, >, <)
   <
-@endwhile
+)
 
 // MARK: ---- Executor
@@ -1089,28 +1360,34 @@
 
     // MARK: ------- Opcode Switch
-    @switch(21, @default, >, <)
-      @case(@OP_JALR,  @jalr, >, <)
-      @case(@OP_JAL,   @jal, >, <)
-
-      @case(@OP_STOR,  @stor, >, <)
-      @case(@OP_LOAD,  @load, >, <)
-
-      @case(@OP_SRI,   @sri, >, <)
-      @case(@OP_SLI,   @sli, >, <)
-      @case(@OP_LI,    @li, >, <)
-      @case(@OP_XORI,  @xori, >, <)
-      @case(@OP_ORI,   @ori, >, <)
-      @case(@OP_ANDI,  @andi, >, <)
-      @case(@OP_ADDI,  @addi, >, <)
-      @case(@OP_SLTU,  @sltu, >, <)
-      @case(@OP_SLT,   @slt, >, <)
-      @case(@OP_SR,    @sr, >, <)
-      @case(@OP_SL,    @sl, >, <)
-      @case(@OP_XOR,   @xor, >, <)
-      @case(@OP_OR,    @or, >, <)
-      @case(@OP_AND,   @and, >, <)
-      @case(@OP_SUB,   @sub, >, <)
-      @case(@OP_ADD,   @add, >, <)
-      @case(@OP_HALT,  @lane_end(@L_SB) @prevword @goto_start @set(@STATE_HALT) @goto_ip_word @lane_start(@L_SB), >, <)
+    @switch(25, @default, >, <)
+
+      @opcase(@OP_BGE,   @bge)
+      @opcase(@OP_BLT,   @blt)
+      @opcase(@OP_BNE,   @bne)
+      @opcase(@OP_BEQ,   @beq)
+
+      @opcase(@OP_JALR,  @jalr)
+      @opcase(@OP_JAL,   @jal)
+
+      @opcase(@OP_STOR,  @stor)
+      @opcase(@OP_LOAD,  @load)
+
+      @opcase(@OP_SRI,   @sri)
+      @opcase(@OP_SLI,   @sli)
+      @opcase(@OP_LI,    @li)
+      @opcase(@OP_XORI,  @xori)
+      @opcase(@OP_ORI,   @ori)
+      @opcase(@OP_ANDI,  @andi)
+      @opcase(@OP_ADDI,  @addi)
+      @opcase(@OP_SLTU,  @sltu)
+      @opcase(@OP_SLT,   @slt)
+      @opcase(@OP_SR,    @sr)
+      @opcase(@OP_SL,    @sl)
+      @opcase(@OP_XOR,   @xor)
+      @opcase(@OP_OR,    @or)
+      @opcase(@OP_AND,   @and)
+      @opcase(@OP_SUB,   @sub)
+      @opcase(@OP_ADD,   @add)
+      @opcase(@OP_HALT,  @lane_end(@L_SB) @prevword @goto_start @set(@STATE_HALT) @goto_ip_word @lane_start(@L_SB))
   )
````

### 23. Turing-complete, by one letter

`git show 8f7f9214:src/experiments/cpu.bfm`

Changes since 22 (`f6178866`):

````diff
@@ -46,5 +46,5 @@
 #define STATE_HALT    1
 
-#define BANK_SIZE 128 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
+#define BANK_SIZE 16384 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
 #define CMD_SIZE 4
 
@@ -445,5 +445,5 @@
     [-@nextword+@prevword]
     @nextword
-    @move_to(@nextword @nextword>, < @prevword @prevword)
+    @move_to(@nextword @nextword >, < @prevword @prevword)
     <
   )
@@ -765,5 +765,5 @@
 #define ins_jal {
   @prevword
-  @goto_PCB
+  @goto_PC
   @lane_reg_end
 
@@ -940,5 +940,5 @@
 #define mem_ptr_fill_banks(offs_from_ip) {
   @lane(@L_SB,
-    @set_int_max
+    @set(@BANK_SIZE)
   )
   @lane(@L_SA,
@@ -994,5 +994,5 @@
   @prevword
     @lane(@L_RAM, @clear)
-  @goto_start
+  @goto_ptr_start
   @nextword
   @goto_ip_word
@@ -1007,5 +1007,6 @@
       @goto_ptr_end
         @lane(@L_RAM, @inc(1))
-      @goto_start
+        @prevword
+      @goto_ptr_start
       @nextword
       @goto_ip_word
@@ -1037,6 +1038,10 @@
 
   @lane(@L_RAM,
+    [->+>+<<] >> [-<<+>>] << // Copy ram value to sA via sB
+  )
+
+  @lane(@L_SA,
     @times(
-      @lane_end(@L_RAM)
+      @lane_end(@L_SA)
 
       @prevword @goto_ptr_start
@@ -1049,5 +1054,5 @@
 
       @goto_ptr_end
-      @lane_start(@L_RAM)
+      @lane_start(@L_SA)
     )
   )
@@ -1234,5 +1239,5 @@
 }
 
-#define _cmp_unsigned_lt {
+#define _cmp_unsigned_lt { // TODO: Replace with @lt
 // Requires [0, 0, 0, b, a, 0, 0]
   @lane(@L_SA,
@@ -1279,9 +1284,9 @@
 #define sri  @ophandler(@one_register_op(@alu_sr))
 
-#define load @ophandler(@two_registers_op(@ins_load))
+#define load @ophandler(@two_registers_op(@ins_load)) // MARK: TODO: SHOULD FUCKING COPY THE VALUE
 #define stor @ophandler(@two_registers_op_no_set(@ins_stor))
 
-#define jal   @ophandler(@no_register_imm2_op(@ins_jal))
-#define jalr  @ophandler(@two_registers_op_no_set(@ins_jal))
+#define jal  @ophandler(@no_register_imm2_op(@ins_jal))
+#define jalr @ophandler(@two_registers_op_no_set(@ins_jal))
 
 #define beq  @ophandler(@two_registers_branch_op(@ins_beq(@FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
@@ -1294,5 +1299,5 @@
 #define program_start(w1, w2, w3, w4) {
   {repeat(@REG_ZONE_CW,
-    @instr(@i1(@OP_NOP) @i1(0) @i1(0) @i1(0)) // should use only @i1
+    @instr(@i1(@OP_NOP) @i1(0) @i1(0) @i1(0))
   )}
 
@@ -1315,5 +1320,5 @@
 @nextword
 @nextword
-#define REG_VALUES {0,1,3,4,5,6,7,8,9,10}
+#define REG_VALUES {0,0}
 @lane(@L_REG,
   {for(v in @REG_VALUES, @set(v) @nextword)}
@@ -1325,12 +1330,32 @@
 // MARK: -- Program code
 
-@program_start(@OP_STOR, @R5,  @R0,  @R7 ) //  stor r5, r0, 7
-@cmd(          @OP_LOAD, @R3,  @R0,  @R7 ) //  load r5, r0, r4
-// @cmd(          @OP_SRI,  @R5,  @R6,  1   )
-// @cmd(          @OP_SRI,  @R5,  @R6,  1   )
-// @cmd(          @OP_SRI,  @R5,  @R6,  1   )
-// @cmd(          @OP_SRI,  @R5,  @R6,  1   )
-@program_end
+// @program_start(@OP_LI,      @R3, 5,   0)       // R3 ← 5
+// @cmd(          @OP_LI,      @R4, 5,   0)       // R4 ← 5
+// @cmd(          @OP_BEQ,     @R3, @R4, 2)       // jump +1 if equal → skip HALT
+// @cmd(          @OP_HALT,    0,   0,   0)
+// @cmd(          @OP_LI,      @R5, 42,  0)       // should be executed
+// @program_end
 
+// MARK: -- Program code
+
+@program_start(@OP_LI,     @R3, 5,   0)
+@cmd(          @OP_LI,     @R4, 3,   0)
+@cmd(          @OP_STOR,   @R3, @R0, @R4)
+@cmd(          @OP_LOAD,   @R7, @R0, @R4)
+
+// @program_start(@OP_LI,     @R3, 5,   0)
+// @cmd(          @OP_LI,     @R4, 3,   0)
+// @cmd(          @OP_JALR,   @R4, 0,   @R4)     // call loop
+
+// -------- LOOP BODY START (addr 3) --------
+// @cmd(          @OP_LI,     @R6, 1,   0)       // R4 ← 1
+// @cmd(          @OP_SUB,    @R3, @R3, @R6)     // R1 -= 1
+// @cmd(          @OP_ADD,    @R8, @R8, @R6)     // R1 -= 1
+// @cmd(          @OP_BNE,    @R3, @R0, 1)       // If R1 ≠ 0, jump over next line
+// @cmd(          @OP_HALT,   0,   0,   0)       // If equal, HALT
+// @cmd(          @OP_JALR,   @RA, 0,   @R4)     // call loop again
+// @cmd(          @OP_LI,     @R6, 42,  0)       // Should never be executed
+@program_end
+@nop
 // MARK: -- Program code end
````

Complete:

````brainfuck
// MARK: ------------- START -------------

#define FALSE 0
#define TRUE  1

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}
#define nop +-

#define set_int_max @clear -


// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, clear then execute
#define if [ @clear
#define endif ]

// While current cell is non-zero
#define while(code) [code]
#define times(code) [- code]

// Basic loop n times

#define default [@clear]
#define switch(n_branches, default, flag, x) flag @clear+ x {repeat(n_branches, [-)} default
#define case(n, code, flag, x) flag [@clear code] x ]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) [$]
#define halt @break

// MARK: ----- Lane Constants

#define STATE_SETUP   3
#define STATE_RUNNING 2
#define STATE_HALT    1

#define BANK_SIZE 16384 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
#define CMD_SIZE 4

#define LANES_COUNT 8

#define L_START 0

#define L_REG 1

#define L_POINTER 2

#define L_CODE 3
#define L_RAM 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// Shorter aliases
#define L_SA @L_SCRATCH_A
#define L_SB @L_SCRATCH_B
#define L_PTR @L_POINTER

// FASTLANE is always the last lane, marking the range between start and instruction pointer

// MARK: ----- Opcode Constants
#define cmd_halt @halt

#define T_OP  0
#define T_VAL 1

#define OP_HALT 0
#define OP_NOP  0

#define OP_ADD  1
#define OP_SUB  2
#define OP_AND  3
#define OP_OR   4
#define OP_XOR  5
#define OP_SL   6 // Bit Shift Left
#define OP_SR   7 // Bit Shift Right
#define OP_SLT  8 // Set Less Than signed
#define OP_SLTU 9 // Set Less Than unsigned

#define OP_ADDI 10
#define OP_ANDI 11
#define OP_ORI  12
#define OP_XORI 13
#define OP_LI   14
#define OP_SLI  15
#define OP_SRI  16

#define OP_LOAD 17

#define OP_STOR 18

#define OP_JAL  19
#define OP_JALR 20

#define OP_BEQ  21
#define OP_BNE  22
#define OP_BLT  23
#define OP_BGE  24

// MARK: ----- Register Constants
#define REG_ZONE_W  20
#define REG_ZONE_CW 5

#define R0   0

#define PC   1
#define PCB  2

#define RA   3 // R1
#define RAB  4 // R2

#define R3   5
#define R4   6
#define R5   7
#define R6   8
#define R7   9
#define R8   10
#define R9   11
#define R10  12
#define R11  13
#define R12  14
#define R13  15
#define R14  16
#define R15  17

// MARK: -- Lane Operations

#define nextword @next(@LANES_COUNT)
#define prevword @prev(@LANES_COUNT)
#define lane_start(n) @next(n)
#define lane_end(n) {repeat(n, <)}

#define nextwords(n) {repeat(n, @nextword)}
#define prevwords(n) {repeat(n, @prevword)}

#define lane_reg @lane_start(@L_REG)
#define lane_reg_end @lane_end(@L_REG)

#define lane(lane, code) @lane_start(lane) code @lane_end(lane)

#define fastlane @nextword <
#define fastlane_end > @prevword

#define fl(code) @fastlane code @fastlane_end

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define clear_to_zero_left_lane [-@left(@LANES_COUNT)]

// MARK: -- Movement Helpers

#define set_lane(lane, v) @lane(lane, @set(v))

#define instr(instrs) @nextwords(3) instrs @nextwords(5)

#define _instr(value, ftl) + @lane(@L_CODE, @set(value)) @fl(@set(ftl)) @prevword
#define i1(value) @_instr(value, 1)
#define i0(value) @_instr(value, 0)

#define move_to(dest, source) [-dest+source]dest

#define move_l @move_to(@prevword, @nextword)
#define move_r @move_to(@nextword, @prevword)

#define move_l_n(n) @move_to(@prevwords(n), @nextwords(n))
#define move_r_n(n) @move_to(@nextwords(n), @prevwords(n))

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fl(@goto_zero_left_lane)

// To make sure it always works: go to start, and then go to IP from the left
#define goto_ip_word @goto_start @nextword @fl(@goto_zero_right_lane)
#define goto_ip_left @fl(@goto_nonzero_left_lane @nextword)

// MARK: -- IP movement

// Requires to be on IP
#define move_ip_next_command {
  @fl( {repeat(@CMD_SIZE, +@nextword)} ) @prevword
  @goto_PC @inc(1) @lane_end(@L_REG)
  // TODO: IF INCREMENT WRAPPED PC, NEED TO INC PCB!!!
  @goto_ip_word
  @prevword
}

// MARK: -- PTR ops

#define goto_ptr_start @lane(@L_POINTER, @goto_zero_left_lane)
#define goto_ptr_end @lane(@L_POINTER, @goto_zero_right_lane)

#define ptr_cleanup {
  @lane(@L_POINTER,
    @goto_zero_right_lane
    @prevword
    [-@prevword]
  )
}

// MARK: -- Registers Movement
// TODO: Make these conform to "all goto ops go to word n lane L_START"
#define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)} @nextword
#define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)} @nextword

#define _copy_pc_ra {
  @copy_reg_to_A_via_B

  @nextwords(2)
  @lane(@L_REG, @clear)
  @prevwords(2)

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(2)
      @lane_reg
      +
      @lane_reg_end
      @prevwords(2)
      @lane_start(@L_SA)
    )
  )
}

// MARK: -- Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<

#define copy_value_to_A @lane(@L_CODE, @copy_to_A)
#define copy_value_to_B @lane(@L_CODE, @copy_to_B)

#define copy_reg_to_A_via_B @lane(@L_REG, [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<<)

// MARK: -- Registers fetch
#define mark_register(offs) {
  @lane(@L_SA, // MARK: do lane times
    @times(
      @lane_end(@L_SA)
      @goto_start

      @nextword

      @lane(@L_PTR, [@nextword]+)

      @goto_start
      @nextword

      @goto_ip_word
      offs
      @lane_start(@L_SA)
    )
  )
}

#define goto_marked_register {
  @goto_start
  @nextword
  @goto_ptr_end
}

#define move_register_to_ip_sA(offs) {
  @lane(@L_REG,
    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
  )

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start
      @nextword
      @goto_ip_word

      offs
      @lane(@L_SA, +)
      @lane(@L_SB, @goto_nonzero_left_lane)
      @lane_start(@L_SA)
    )
  )
}


#define fetch_from_register(offs_from_ip) {
    offs_from_ip
    @copy_value_to_A
    @mark_register(offs_from_ip)
    @goto_marked_register
    @move_register_to_ip_sA(offs_from_ip)
    @fetch_register_cleanup
}

#define fetch_register_cleanup {
    @lane(@L_SB, @clear)
    @goto_start
    @nextword
    @ptr_cleanup
    @nextword
    @goto_ip_word
}

#define clear_and_mark_destination_register {
    @prevword
    @copy_value_to_A
    @mark_register(@prevword)
    @goto_marked_register
    @lane(@L_REG, @clear)
    @goto_ip_word
}

#define move_result_to_destination_register {
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_marked_register
      @lane(@L_REG, +)
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )
}

#define reset_register_mark {
    @prevword

    @goto_start
    @nextword

    @ptr_cleanup
    @nextword
    @goto_ip_word
}

// MARK: -- math and logic

#define eq(tox, toy) [-toy-tox]+toy[tox-toy[-]] tox
#define not(totemp, tox) - [totemp-tox-] totemp[tox+totemp-] tox
#define neq(tox, toy) @eq(tox, toy) @not(tox, toy)

// Ok. This abomination works ONLY in sA, required layout words: [0, y, >x, [0, 1]]
#define lt {
  @nextword > + < @prevword
  +@prevword+@nextword

  [-@prevword-[@prevword]@nextword @nextword]

  >[-
       // BLOCK (a>=b)
      < @prevword @set(0) @nextword >
  ]

  @nextword[-
       // BLOCK(a<b)
    < @prevwords(2) - @nextword @set(1) @nextwords(2) >
  ]

  < @prevword @prevword
}

// MARK: -- simple_register_op

#define two_registers_op(op) {
    @fetch_from_register(@prevword @prevword)
    @fetch_from_register(@prevword @prevword @prevword)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define two_registers_op_no_set(op) {
    @fetch_from_register(@prevword @prevword)
    @fetch_from_register(@prevword @prevword @prevword)
    op
}

#define two_registers_branch_op(op) {
  @fetch_from_register(@prevword)
  @fetch_from_register(@prevword @prevword)
  op
}

#define one_register_op(op) {
    @fetch_from_register(@prevwords(2))
    // Load immediate
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define no_register_imm1_op(op) {
    // Load immediate
    @prevwords(2)
    @copy_value_to_A
    @nextwords(2)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define no_register_imm2_op(op) {
    // Load immediate
    @prevwords(2)
    @copy_value_to_A
    @nextwords(2)
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

// MARK: ------------ ALU ops ------------
// Result is stored in sB of the IP word

#define alu_add {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [-@nextword+@prevword]
    @nextword
    @move_to(@nextword @nextword >, < @prevword @prevword)
    <
  )
}

#define alu_sub {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [@nextword-@prevword>+<-]
    >[<+>-]<
    @clear
    @nextword
    @move_r
    @nextword
    @clear
    @prevword
    @move_r
    [->+<]
  )
}

#define _alu_bin(binop) {
  @prevwords(3)
  @lane(@L_SA,
    @move_to(@nextwords(3), @prevwords(3))
    @prevwords(2)
    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )
  @dec2bin(@sA)
  @dec2bin(@sB)
  @nextwords(9)
  @prefill_fastlane(15)
  @nextword
  @goto_zero_right_lane
  @set(1)
  [
    binop
    @prevword
  ]
  @prevwords(9)
  @bin2dec
  @lane(@L_SA, [->+<])
}

#define alu_and @_alu_bin(@bit_and)
#define alu_or @_alu_bin(@bit_or)
#define alu_xor @_alu_bin(@bit_xor)

#define setup_alu_shift {
  @lane(@L_SA,
    @prevwords(2)
    @move_to(@nextwords(2),  @prevwords(2))
  )
  @dec2bin(@sA)
  @prevwords(3)
  @lane(@L_SA,
    @move_to(@nextwords(3), @prevwords(3))
  )
}

#define alu_sl {
  @setup_alu_shift

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(9)
      @prefill_fastlane(16) // Yes, 16 to capture the LSB

      @nextword
      @times(

        @lane(@L_SA,
          @move_l
          @nextword
        )

        @nextword
      )

      @goto_ip_left
      @lane_start(@L_SA)
    )
  )

  @lane(@L_SA,
    @nextwords(9)
    @clear
    @prevwords(9)
  )

  @bin2dec

  @lane(@L_SA, [->+<]) // MARK: Candidate for extract
}

#define alu_sr {
  @setup_alu_shift

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(9)
      @prefill_fastlane(16) // Yes, 16 to capture the LSB
      @nextword
      @goto_zero_right_lane

      @prevword

      @times(
        @lane(@L_SA,
          @move_r
          @prevword
        )

        @prevword
      )

      @goto_ip_left
      @lane_start(@L_SA)
    )
  )

  @lane(@L_SA,
    @nextwords(26)
    @clear
    @prevwords(26)
  )

  @bin2dec

  @lane(@L_SA, [->+<])
}

#define _alu_slt_different_sign {
  // If the sign is different, then we just move rs's sign to the result cell
  @lane(@L_SA,
    @prevword

    @move_to(@prevwords(8) >, < @nextwords(8))
    <
    @nextwords(8)
  )
}

#define _alu_slt_same_sign {
  @lane(@L_SA,
    @nextwords(2)
    // Clean the old binary representations
    {repeat(16, @clear @nextword)}
    >
    {repeat(16, @clear @prevword)}
    <
    @prevwords(2)

    @prevwords(10)

    @move_r
    @prevword >
    @move_r <
  )

  @_cmp_unsigned_lt

  @lane(@L_SA, [->+<])

  @nextwords(8)
}

#define alu_slt {
  @prevwords(2)
  @lane_start(@L_SA) // MARK: Bad Pavlo, starts at sA, ends at sB
  [-@nextword+@nextword+@prevwords(2)]@nextwords(2)

  @prevwords(3)
  [->+<]>
  [-@nextwords(2)+@nextword+@prevwords(3)]@nextwords(3)
  @lane_end(@L_SB)

  @dec2bin(@sA)
  @dec2bin(@sB)

  @nextwords(10)
  @lane_start(@L_SA)

  [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
  >
  [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
  <

  @prevwords(1)

  [->+<]
  >+

  @switch(3, @default, @lane_end(@L_SB), @lane_start(@L_SB))
  @case(3, @_alu_slt_same_sign, @lane_end(@L_SB), @lane_start(@L_SB))
  @case(2, @_alu_slt_different_sign, @lane_end(@L_SB), @lane_start(@L_SB)) // When signs are different, the one with 0 is bigger. We can just copy the sign of the second operand
  @case(1, @_alu_slt_same_sign, @lane_end(@L_SB), @lane_start(@L_SB))

  @prevwords(8)
  @lane_end(@L_SB)

  // Cleanup
  @prevword
  @lane(@L_SA, @clear > @clear <)
  @nextword

  @lane(@L_SA,
    @nextwords(8)
    {repeat(18, @clear >)}
    >
    {repeat(18, @clear <)}
    <
    @prevwords(8)
  )
}

#define alu_sltu {
  @lane(@L_SA,
    @prevwords(2)
    @move_r_n(2)
    @prevwords(3)
    @move_to(@nextwords(3) >, < @prevwords(3)) <
  )

  @_cmp_unsigned_lt

  @lane(@L_SA, [->+<])
}

// MARK: ---------- ALU ops end ----------

// MARK: ---------- Instructions ---------

#define _jump_to_bank_addr {
  // MARK: START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
  @prevword
  @fl(
    [
      @fastlane_end
      @lane(@L_PTR, +)
      @fastlane
      @prevword
    ]
  )

  @nextword
  @goto_ptr_end

  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
  @prevword
  @fl([-@prevword])

  @fl(@prefill_fastlane(@REG_ZONE_W))

  @nextword
  @goto_ptr_end

  @prevword
  @lane(@L_SA, @set(@BANK_SIZE))
  @lane(@L_SB, @set(@CMD_SIZE))

  @prevword
  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
    @nextword @clear < @clear > @prevword // MARK: Now let's just clear the fuck out
  )

  @prevword

  @lane(@L_SB,
    @nextwords(2)
      @set(@CMD_SIZE)
    @prevwords(2)

    // So now, @CMD_SIZE * PC times we need to :
    @nextwords(2)
    @times( // @CMD_SIZE times
      // Copy PC to sA
      @prevwords(2)
      [-<+@nextword+@prevword>]
       <@nextword
      [->@prevword+@nextword<]
      @prevword>

      @times( // PC times
        @lane_end(@L_SB)
        @goto_ptr_start

        @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)

        @nextword
        @goto_ptr_end
        @prevwords(3)
        @lane_start(@L_SB)
      )

      <[->+<]>
      @nextwords(2)
    )

    @prevwords(2)
    @clear
    @nextwords(2)
  )

  @goto_ptr_start
  @nextword
  @ptr_cleanup
  @nextword
  @goto_ip_word

  @prevword
  @fl(@clear) // We need 0 in the last fastlane pos
}

#define ins_jal {
  @prevword
  @goto_PC
  @lane_reg_end

  @_copy_pc_ra

  @nextword

  // Copy PC to RA
  @_copy_pc_ra

  @goto_ip_word
  @prevwords(2)
  @lane(@L_SA, // First op param is BANK
    [->+@nextwords(2)+@prevwords(2)<]@nextwords(2)
  )

  // MARK: Candidate for "set pcb"
  @prevword
  @goto_start
  @goto_PCB @clear
  @lane_reg_end
  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @goto_PCB
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  @prevwords(3)
  @lane(@L_SA, // Second op param is ADDR
    [->+@nextwords(3)+@prevwords(3)<]@nextwords(3)
  )

  // MARK: Candidate for "set pc"
  @prevword
  @goto_start
  @nextword

  @goto_PC @clear
  @lane_reg_end

  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @nextword @goto_PC
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  // Now bank and addr are in word[-2] and word[-3]

  @_jump_to_bank_addr
}

#define ins_beq(should_inverse) @ins_branch(@eq(@nextword, @prevword), should_inverse)
#define ins_blt(should_inverse) @ins_branch(@lt, should_inverse)

#define ins_branch(cmp, should_inverse) {
  @prevword

  @lane(@L_SA,
    cmp
    {if(should_inverse, @not(>, <), @nop)}
  )
  @lane_start(@L_SA)

  // Early exit
  // Copy comparison result to here[-2]
  [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))

  @eq(<, >)  // if zero
  @if
    @lane_end(@L_SA)
    @nextword
  @endif

  @prevword [-@nextword+@prevword] @nextword

  @if
    @lane_end(@L_SA)

    // Copy from PCB to word[-1][sA], extract and reuse for other branch commands
    @goto_PCB
    @lane_reg_end
    @copy_reg_to_A_via_B

    @lane(@L_SA,
      @times(
        @lane_end(@L_SA)
        @goto_ip_word
        @prevword
        @lane(@L_SA, +)
        @goto_PCB
        @lane_reg_end
        @lane_start(@L_SA)
      )
    )
    @goto_ip_word // word[-1][sA] LOADED from PCB

    // move it to word[-2]
    @prevword

    @lane(@L_SA,
      @move_to(@prevword >, < @nextword) <
    )

    @nextwords(2)

    @prevword
    @goto_PC
    @lane_reg_end
    @copy_reg_to_A_via_B

    @lane(@L_SA,
      @times(
        @lane_end(@L_SA)
        @goto_ip_word
        @prevword
        @lane(@L_SA, +)
        @goto_PC
        @lane_reg_end
        @lane_start(@L_SA)
      )
    )
    @goto_ip_word

    @prevwords(3)
    @copy_value_to_B

    @nextwords(2)
    @lane(@L_SA,
      @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
    )

    // Now we need to copy new calculated addr to PC
    @lane(@L_SB,
      [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))
    )

    @goto_PC @clear @lane_reg_end
    @goto_ip_word
    @prevwords(4)

    @lane(@L_SB,
      @times(
        @lane_end(@L_SB)
        @goto_PC + @lane_reg_end
        @goto_ip_word
        @prevwords(4)
        @lane_start(@L_SB)
      )
    )
    @nextwords(4)
    // Copied. Safe to jump!

    @_jump_to_bank_addr

  @endif
}

#define mem_ptr_fill_banks(offs_from_ip) {
  @lane(@L_SB,
    @set(@BANK_SIZE)
  )
  @lane(@L_SA,
    @times(
      >
      @times(
        @lane_end(@L_SB)
        @goto_start
        @lane(@L_PTR, @goto_zero_right_lane @inc(1))

        @goto_ptr_start @nextword
        @nextword @goto_ip_word
        offs_from_ip
        @lane_start(@L_SB)
      )
      <
    )
  )
  @lane(@L_SB, @clear)
}

#define mem_ptr_fill(offs_from_ip) {
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start

      @lane(@L_PTR, @goto_zero_right_lane @inc(1))

      @nextword @goto_ip_word
      offs_from_ip
      @lane_start(@L_SA)
    )
  )
}

#define ins_stor {
  @fetch_from_register(@prevword)

  @prevwords(2)

  @mem_ptr_fill_banks(@prevwords(2))

  // Filling ptr lane up to the needed cell
  @prevword
  @mem_ptr_fill(@prevwords(3))
  @nextwords(3)

  // clear mem
  @prevword
  @goto_start
  @goto_ptr_end
  @prevword
    @lane(@L_RAM, @clear)
  @goto_ptr_start
  @nextword
  @goto_ip_word

  // memset
  @prevword
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)

      @goto_start
      @goto_ptr_end
        @lane(@L_RAM, @inc(1))
        @prevword
      @goto_ptr_start
      @nextword
      @goto_ip_word

      @prevword
      @lane_start(@L_SA)
    )
  )

  @goto_start
  @ptr_cleanup
  @nextword
  @goto_ip_word
}

#define ins_load {
  @prevwords(2)
  @mem_ptr_fill_banks(@prevwords(2))

  // Filling ptr lane up to the needed cell
  @prevword
  @mem_ptr_fill(@prevwords(3))
  @nextwords(3)

  // memget
  @prevword
  @goto_start
  @goto_ptr_end

  @lane(@L_RAM,
    [->+>+<<] >> [-<<+>>] << // Copy ram value to sA via sB
  )

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)

      @prevword @goto_ptr_start

      @nextword @nextword
      @goto_ip_word
      @lane(@L_SB, @inc(1))
      @prevword
      @goto_start

      @goto_ptr_end
      @lane_start(@L_SA)
    )
  )

  @goto_start
  @ptr_cleanup
  @nextword
  @goto_ip_word
}

// MARK: --------Instructions end --------

// MARK: -- Bin ops
#define bit_and {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )
  @lane(@L_SB, [-<+>]) // copy b to a
}

#define bit_or {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )

  @lane(@L_SB, [-<+>])
}

#define bit_xor {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )
  @lane(@L_SB, [-<+>])
}

#define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}

// MARK: -- Helpers
#define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
#define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)

#define set_bit_1(lane_start, lane_end) {
    lane_end
    @goto_zero_right_lane
    lane_start
    +
    lane_end
    @prevword
    @clear
    @prevword
    @goto_zero_left_lane
    lane_start
    @nextwords(2)
}

#define set_bit_0(lane_start, lane_end) {
    lane_end
    @goto_zero_right_lane
    @prevword
    @clear
    @prevword
    @goto_zero_left_lane
    lane_start
    @nextwords(2)
}

#define sb0a @set_bit_0(@lane_start(@L_SA), @lane_end(@L_SA))
#define sb1a @set_bit_1(@lane_start(@L_SA), @lane_end(@L_SA))

#define sb0b @set_bit_0(@lane_start(@L_SB), @lane_end(@L_SB))
#define sb1b @set_bit_1(@lane_start(@L_SB), @lane_end(@L_SB))

// TODO: Think if this is really necessary.
#define scratch_lane(n) {if(n, @lane_start(@L_SA), @lane_start(@L_SB))}
#define scratch_lane_end(n) {if(n, @lane_end(@L_SA), @lane_end(@L_SB))}

#define sA 1
#define sB 0

#define set_next_bit(lane, bit) {if(lane, {if(bit, @sb1a, @sb0a)}, {if(bit, @sb1b, @sb0b)})}

#define set_and_nextword(v) @set(v) @nextword

#define b2d_add_dec {
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @set(1)
      @goto_zero_left_lane
      @lane(@L_SA, @inc(1))
      @nextword
      @goto_zero_right_lane
      @prevword
      @lane_start(@L_SB)
    )
  )
}

#define b2d_skip_bit @lane(@L_SB, @clear)

// Division layout is n, 0, d, 0, 0, 0, 0
// Result layout is >0, n, d-n%d, n%d, n/d
#define divmod [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)]

// Result will be stored in scratch lane 16 cells starting from current_word + 9
#define dec2bin(sl) {
  @prefill_fastlane(24)
  @scratch_lane(sl)
  [
  @nextwords(2)
  @set(2)
  @prevwords(2)
  @divmod
  @nextword @clear
  @nextword @clear
  @nextword
  +
  @switch(2, @default, @prevword, @nextword)
  @case(2, @set_next_bit(sl, 1), @prevword, @nextword)
  @case(1, @set_next_bit(sl, 0), @prevword, @nextword)
  @nextword
  @move_l_n(4)
  ]
  @scratch_lane_end(sl)
  @clear_fastlane(24)
}

#define b2d_setup {
  @prefill_fastlane(24)
  @nextwords(10)
  @scratch_lane(@sB)
  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))}
  @prevword
  @scratch_lane_end(@sB)
}

#define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)

// bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
#define bin2dec {
  @b2d_setup
  @scratch_lane(@sB)
  @while(
    @prev(1)
    @inc(1)
    @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA))
      @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA))
      @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA))
    @prevword
    @next(1)
  )
  @scratch_lane_end(@sB)
  @b2d_cleanup
}

// TODO: NEVER! NEVER CALL THIS ONE DIRECTLY WITHOUT
// CHECKING THAT B IS 0!
#define _cmp_unsigned_neq_lt {
  <
  @nextword
  @move_r_n(4)
  @prevwords(4)
  >[-<+>]<

  @move_r_n(3)
  // Careful here — this will never run if b is 0.
  [-[@nextword-[@prevword @prevword-@prevword]@prevword[-]@nextwords(2)+@nextword @prevwords(3)]@nextword @clear @nextwords(2)]
  @prevword @move_l_n(5)

  @prevword
  >
}

#define _cmp_unsigned_lt { // TODO: Replace with @lt
// Requires [0, 0, 0, b, a, 0, 0]
  @lane(@L_SA,

    // If one of them is zero, then the other one is zero too.
    // So we can just gtfo.
    // Let's copy b to scratch
    >
    [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_r_n(2)
    <
    @prevword

    [->-<]+>[<->[-]]< // What the fuck is this sorcery?
    +
    // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
    @switch(2, @default, >, <)
      @case(2, @nextword @clear < @clear > @prevword, >, <) // Both were 0, gtfo
      @case(1, @_cmp_unsigned_neq_lt, >, <) // They were not, compare
    @nextword

  )
}

// MARK: ------ Opcode Handlers ---------

#define ophandler(handler) @lane_end(@L_SB) handler @lane_start(@L_SB)

#define add  @ophandler(@two_registers_op(@alu_add))
#define sub  @ophandler(@two_registers_op(@alu_sub))
#define and  @ophandler(@two_registers_op(@alu_and))
#define or   @ophandler(@two_registers_op(@alu_or))
#define xor  @ophandler(@two_registers_op(@alu_xor))
#define sl   @ophandler(@two_registers_op(@alu_sl))
#define sr   @ophandler(@two_registers_op(@alu_sr))
#define slt  @ophandler(@two_registers_op(@alu_slt))
#define sltu @ophandler(@two_registers_op(@alu_sltu))

#define addi @ophandler(@one_register_op(@alu_add))
#define andi @ophandler(@one_register_op(@alu_and))
#define ori  @ophandler(@one_register_op(@alu_or))
#define xori @ophandler(@one_register_op(@alu_xor))
#define li   @ophandler(@no_register_imm1_op(@alu_or))
#define sli  @ophandler(@one_register_op(@alu_sl))
#define sri  @ophandler(@one_register_op(@alu_sr))

#define load @ophandler(@two_registers_op(@ins_load)) // MARK: TODO: SHOULD FUCKING COPY THE VALUE
#define stor @ophandler(@two_registers_op_no_set(@ins_stor))

#define jal  @ophandler(@no_register_imm2_op(@ins_jal))
#define jalr @ophandler(@two_registers_op_no_set(@ins_jal))

#define beq  @ophandler(@two_registers_branch_op(@ins_beq(@FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
#define bne  @ophandler(@two_registers_branch_op(@ins_beq(@TRUE)))
#define blt  @ophandler(@two_registers_branch_op(@ins_blt(@FALSE)))
#define bge  @ophandler(@two_registers_branch_op(@ins_blt(@TRUE)))

#define opcase(op, han) @case(op,  han, >, <)

#define program_start(w1, w2, w3, w4) {
  {repeat(@REG_ZONE_CW,
    @instr(@i1(@OP_NOP) @i1(0) @i1(0) @i1(0))
  )}

  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
}

#define cmd(w1, w2, w3, w4) {
  @instr(@i0(w1) @i0(w2) @i0(w3) @i0(w4))
}

#define program_end {
  @cmd(  @OP_HALT, @OP_NOP, @OP_NOP, @OP_NOP)
}

// MARK: ------------ MAIN ---------------
// Set START marker
@set(@STATE_SETUP)

// MARK: -- Set registers
@nextword
@nextword
#define REG_VALUES {0,0}
@lane(@L_REG,
  {for(v in @REG_VALUES, @set(v) @nextword)}
)

@goto_start_slow
@nextword

// MARK: -- Program code

// @program_start(@OP_LI,      @R3, 5,   0)       // R3 ← 5
// @cmd(          @OP_LI,      @R4, 5,   0)       // R4 ← 5
// @cmd(          @OP_BEQ,     @R3, @R4, 2)       // jump +1 if equal → skip HALT
// @cmd(          @OP_HALT,    0,   0,   0)
// @cmd(          @OP_LI,      @R5, 42,  0)       // should be executed
// @program_end

// MARK: -- Program code

@program_start(@OP_LI,     @R3, 5,   0)
@cmd(          @OP_LI,     @R4, 3,   0)
@cmd(          @OP_STOR,   @R3, @R0, @R4)
@cmd(          @OP_LOAD,   @R7, @R0, @R4)

// @program_start(@OP_LI,     @R3, 5,   0)
// @cmd(          @OP_LI,     @R4, 3,   0)
// @cmd(          @OP_JALR,   @R4, 0,   @R4)     // call loop

// -------- LOOP BODY START (addr 3) --------
// @cmd(          @OP_LI,     @R6, 1,   0)       // R4 ← 1
// @cmd(          @OP_SUB,    @R3, @R3, @R6)     // R1 -= 1
// @cmd(          @OP_ADD,    @R8, @R8, @R6)     // R1 -= 1
// @cmd(          @OP_BNE,    @R3, @R0, 1)       // If R1 ≠ 0, jump over next line
// @cmd(          @OP_HALT,   0,   0,   0)       // If equal, HALT
// @cmd(          @OP_JALR,   @RA, 0,   @R4)     // call loop again
// @cmd(          @OP_LI,     @R6, 42,  0)       // Should never be executed
@program_end
@nop
// MARK: -- Program code end

@prevword
@clear_to_zero_left_lane
@nextword
@set(@STATE_RUNNING)

// MARK: -- Main loop
@while(
  [->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
  >
  @switch(2, @default, >, <)
  @case(@STATE_RUNNING, <<@execute>>, >, <)
  @case(@STATE_HALT, @clear <<@clear>>, >, <)
  <
)

// MARK: ---- Executor
#define execute {
  @nextword

  @goto_ip_word
  @lane(@L_CODE, @copy_to_A)
  @lane(@L_SA,
    @inc(1) // To properly work with switch statement

    // MARK: ------- Opcode Switch
    @switch(25, @default, >, <)

      @opcase(@OP_BGE,   @bge)
      @opcase(@OP_BLT,   @blt)
      @opcase(@OP_BNE,   @bne)
      @opcase(@OP_BEQ,   @beq)

      @opcase(@OP_JALR,  @jalr)
      @opcase(@OP_JAL,   @jal)

      @opcase(@OP_STOR,  @stor)
      @opcase(@OP_LOAD,  @load)

      @opcase(@OP_SRI,   @sri)
      @opcase(@OP_SLI,   @sli)
      @opcase(@OP_LI,    @li)
      @opcase(@OP_XORI,  @xori)
      @opcase(@OP_ORI,   @ori)
      @opcase(@OP_ANDI,  @andi)
      @opcase(@OP_ADDI,  @addi)
      @opcase(@OP_SLTU,  @sltu)
      @opcase(@OP_SLT,   @slt)
      @opcase(@OP_SR,    @sr)
      @opcase(@OP_SL,    @sl)
      @opcase(@OP_XOR,   @xor)
      @opcase(@OP_OR,    @or)
      @opcase(@OP_AND,   @and)
      @opcase(@OP_SUB,   @sub)
      @opcase(@OP_ADD,   @add)
      @opcase(@OP_HALT,  @lane_end(@L_SB) @prevword @goto_start @set(@STATE_HALT) @goto_ip_word @lane_start(@L_SB))
  )

  @move_ip_next_command

  @goto_start
}
````

### 24. Hello, Ripple

`git show 14f6047d:src/experiments/cpu.bfm`

Changes since 23 (`8f7f9214`):

````diff
@@ -10,4 +10,5 @@
 #define prev(n) {repeat(n, <)}
 #define nop +-
+#define print .
 
 #define set_int_max @clear -
@@ -46,5 +47,5 @@
 #define STATE_HALT    1
 
-#define BANK_SIZE 16384 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
+#define BANK_SIZE 16 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
 #define CMD_SIZE 4
 
@@ -67,4 +68,5 @@
 #define L_SB @L_SCRATCH_B
 #define L_PTR @L_POINTER
+#define L_MEM @L_RAM
 
 // FASTLANE is always the last lane, marking the range between start and instruction pointer
@@ -79,33 +81,33 @@
 #define OP_NOP  0
 
-#define OP_ADD  1
-#define OP_SUB  2
-#define OP_AND  3
-#define OP_OR   4
-#define OP_XOR  5
-#define OP_SL   6 // Bit Shift Left
-#define OP_SR   7 // Bit Shift Right
-#define OP_SLT  8 // Set Less Than signed
-#define OP_SLTU 9 // Set Less Than unsigned
+#define OP_ADD  0x1
+#define OP_SUB  0x2
+#define OP_AND  0x3
+#define OP_OR   0x4
+#define OP_XOR  0x5
+#define OP_SL   0x6 // Bit Shift Left
+#define OP_SR   0x7 // Bit Shift Right
+#define OP_SLT  0x8 // Set Less Than signed
+#define OP_SLTU 0x9 // Set Less Than unsigned
 
-#define OP_ADDI 10
-#define OP_ANDI 11
-#define OP_ORI  12
-#define OP_XORI 13
-#define OP_LI   14
-#define OP_SLI  15
-#define OP_SRI  16
+#define OP_ADDI 0xA
+#define OP_ANDI 0xB
+#define OP_ORI  0xC
+#define OP_XORI 0xD
+#define OP_LI   0xE
+#define OP_SLI  0xF
+#define OP_SRI  0x10
 
-#define OP_LOAD 17
+#define OP_LOAD 0x11
 
-#define OP_STOR 18
+#define OP_STOR 0x12
 
-#define OP_JAL  19
-#define OP_JALR 20
+#define OP_JAL  0x13
+#define OP_JALR 0x14
 
-#define OP_BEQ  21
-#define OP_BNE  22
-#define OP_BLT  23
-#define OP_BGE  24
+#define OP_BEQ  0x15
+#define OP_BNE  0x16
+#define OP_BLT  0x17
+#define OP_BGE  0x18
 
 // MARK: ----- Register Constants
@@ -135,4 +137,8 @@
 #define R15  17
 
+// MARK: -- Memory mapping
+#define OUT      0
+#define OUT_FLAG 1
+
 // MARK: -- Lane Operations
 
@@ -981,4 +987,33 @@
   @prevwords(2)
 
+  // Before all this shit we want to possibly mo mmapped shit
+  // If we are writing to @OUT, then we want to twinkle twinkle
+
+  @lane(@L_SA,
+    // copy via sB prevword
+    [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
+  )
+
+  // if @L_SB is not zero, then poop
+  // if zero, then check addr
+
+  // memory mapped io subroutine
+  @prevword
+    @lane(@L_SA,
+      [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
+    )
+
+    @lane(@L_SB,
+      @eq(@nextword, @prevword)
+      [-@prevword+@prevword+@nextword @nextword] @prevword @prevword [-@nextword @nextword+ @prevword @prevword] @nextword @nextword
+
+      @if
+        @nextwords(2) <
+          @print
+        > @prevwords(2)
+      @endif
+    )
+  @nextword
+
   @mem_ptr_fill_banks(@prevwords(2))
 
@@ -992,5 +1027,4 @@
   @goto_start
   @goto_ptr_end
-  @prevword
     @lane(@L_RAM, @clear)
   @goto_ptr_start
@@ -1017,4 +1051,19 @@
   )
 
+
+  @prevwords(3)
+  @lane(@L_SB,
+    @if
+      @lane_end(@L_SB)
+      @goto_start
+        @lane(@L_RAM, @nextword @clear @inc(1) @prevword)
+      @nextword
+      @goto_ip_word
+      @prevwords(3)
+      @lane_start(@L_SB)
+    @endif
+  )
+  @nextwords(2)
+
   @goto_start
   @ptr_cleanup
@@ -1150,14 +1199,14 @@
 
 #define b2d_add_dec {
-  @lane(@L_SB,
+  @lane(#L_SB,
     @times(
-      @lane_end(@L_SB)
+      @lane_end(#L_SB)
       @set(1)
       @goto_zero_left_lane
-      @lane(@L_SA, @inc(1))
+      @lane(#L_SA, @inc(1))
       @nextword
       @goto_zero_right_lane
       @prevword
-      @lane_start(@L_SB)
+      @lane_start(#L_SB)
     )
   )
@@ -1241,5 +1290,5 @@
 #define _cmp_unsigned_lt { // TODO: Replace with @lt
 // Requires [0, 0, 0, b, a, 0, 0]
-  @lane(@L_SA,
+  @lane(#L_SA,
 
     // If one of them is zero, then the other one is zero too.
@@ -1264,5 +1313,5 @@
 // MARK: ------ Opcode Handlers ---------
 
-#define ophandler(handler) @lane_end(@L_SB) handler @lane_start(@L_SB)
+#define ophandler(handler) @lane_end(#L_SB) handler @lane_start(#L_SB)
 
 #define add  @ophandler(@two_registers_op(@alu_add))
@@ -1290,8 +1339,8 @@
 #define jalr @ophandler(@two_registers_op_no_set(@ins_jal))
 
-#define beq  @ophandler(@two_registers_branch_op(@ins_beq(@FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
-#define bne  @ophandler(@two_registers_branch_op(@ins_beq(@TRUE)))
-#define blt  @ophandler(@two_registers_branch_op(@ins_blt(@FALSE)))
-#define bge  @ophandler(@two_registers_branch_op(@ins_blt(@TRUE)))
+#define beq  @ophandler(@two_registers_branch_op(@ins_beq(#FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
+#define bne  @ophandler(@two_registers_branch_op(@ins_beq(#TRUE)))
+#define blt  @ophandler(@two_registers_branch_op(@ins_blt(#FALSE)))
+#define bge  @ophandler(@two_registers_branch_op(@ins_blt(#TRUE)))
 
 #define opcase(op, han) @case(op,  han, >, <)
@@ -1299,5 +1348,5 @@
 #define program_start(w1, w2, w3, w4) {
   {repeat(@REG_ZONE_CW,
-    @instr(@i1(@OP_NOP) @i1(0) @i1(0) @i1(0))
+    @instr(@i1(#OP_NOP) @i1(0) @i1(0) @i1(0))
   )}
 
@@ -1310,10 +1359,10 @@
 
 #define program_end {
-  @cmd(  @OP_HALT, @OP_NOP, @OP_NOP, @OP_NOP)
+  @cmd(  #OP_HALT, #OP_NOP, #OP_NOP, #OP_NOP)
 }
 
 // MARK: ------------ MAIN ---------------
 // Set START marker
-@set(@STATE_SETUP)
+@set(#STATE_SETUP)
 
 // MARK: -- Set registers
@@ -1321,6 +1370,6 @@
 @nextword
 #define REG_VALUES {0,0}
-@lane(@L_REG,
-  {for(v in @REG_VALUES, @set(v) @nextword)}
+@lane(#L_REG,
+  {for(v in #REG_VALUES, @set(v) @nextword)}
 )
 
@@ -1339,8 +1388,33 @@
 // MARK: -- Program code
 
-@program_start(@OP_LI,     @R3, 5,   0)
-@cmd(          @OP_LI,     @R4, 3,   0)
-@cmd(          @OP_STOR,   @R3, @R0, @R4)
-@cmd(          @OP_LOAD,   @R7, @R0, @R4)
+#define HELLO {'H', 'e', 'l', 'l', 'o', ',', ' ', 'R', 'i', 'p', 'p', 'l', 'e'}
+
+@nextword
+@lane(#L_MEM,
+  {for(s in #HELLO, @set(s) @nextword)}
+)
+
+@goto_start_slow
+@nextword
+
+@program_start(@OP_LI,     #R3, 0,   0)     // R3 is loader
+@cmd(          @OP_LI,     #R4, 4,   0)     // jump address, stable
+@cmd(          @OP_LI,     #R5, 2,   0)     // memory pointer
+
+@cmd(          @OP_JALR,   #R4, 0,   #R4)   // unnecessary, but let it be
+
+@cmd(          @OP_LOAD,   #R3, 0,   #R5)   // load letter
+@cmd(          @OP_BNE,    #R3, 0,   1)     // if 0 - halt
+
+@cmd(          @OP_HALT,   0,   0,   0)
+
+@cmd(          @OP_ADDI,   #R5, #R5, 1)     // inc r5
+
+@cmd(          @OP_STOR,   #R3, 0,   0)     // send letter to i/o output
+
+@cmd(          @OP_JALR,   #R4, 0, #R4)     // loop
+
+
+
 
 // @program_start(@OP_LI,     @R3, 5,   0)
@@ -1363,5 +1437,5 @@
 @clear_to_zero_left_lane
 @nextword
-@set(@STATE_RUNNING)
+@set(#STATE_RUNNING)
 
 // MARK: -- Main loop
@@ -1370,6 +1444,6 @@
   >
   @switch(2, @default, >, <)
-  @case(@STATE_RUNNING, <<@execute>>, >, <)
-  @case(@STATE_HALT, @clear <<@clear>>, >, <)
+  @case(#STATE_RUNNING, <<@execute>>, >, <)
+  @case(#STATE_HALT, @clear <<@clear>>, >, <)
   <
 )
@@ -1387,32 +1461,32 @@
     @switch(25, @default, >, <)
 
-      @opcase(@OP_BGE,   @bge)
-      @opcase(@OP_BLT,   @blt)
-      @opcase(@OP_BNE,   @bne)
-      @opcase(@OP_BEQ,   @beq)
-
-      @opcase(@OP_JALR,  @jalr)
-      @opcase(@OP_JAL,   @jal)
-
-      @opcase(@OP_STOR,  @stor)
-      @opcase(@OP_LOAD,  @load)
-
-      @opcase(@OP_SRI,   @sri)
-      @opcase(@OP_SLI,   @sli)
-      @opcase(@OP_LI,    @li)
-      @opcase(@OP_XORI,  @xori)
-      @opcase(@OP_ORI,   @ori)
-      @opcase(@OP_ANDI,  @andi)
-      @opcase(@OP_ADDI,  @addi)
-      @opcase(@OP_SLTU,  @sltu)
-      @opcase(@OP_SLT,   @slt)
-      @opcase(@OP_SR,    @sr)
-      @opcase(@OP_SL,    @sl)
-      @opcase(@OP_XOR,   @xor)
-      @opcase(@OP_OR,    @or)
-      @opcase(@OP_AND,   @and)
-      @opcase(@OP_SUB,   @sub)
-      @opcase(@OP_ADD,   @add)
-      @opcase(@OP_HALT,  @lane_end(@L_SB) @prevword @goto_start @set(@STATE_HALT) @goto_ip_word @lane_start(@L_SB))
+      @opcase(#OP_BGE,   @bge)
+      @opcase(#OP_BLT,   @blt)
+      @opcase(#OP_BNE,   @bne)
+      @opcase(#OP_BEQ,   @beq)
+
+      @opcase(#OP_JALR,  @jalr)
+      @opcase(#OP_JAL,   @jal)
+
+      @opcase(#OP_STOR,  @stor)
+      @opcase(#OP_LOAD,  @load)
+
+      @opcase(#OP_SRI,   @sri)
+      @opcase(#OP_SLI,   @sli)
+      @opcase(#OP_LI,    @li)
+      @opcase(#OP_XORI,  @xori)
+      @opcase(#OP_ORI,   @ori)
+      @opcase(#OP_ANDI,  @andi)
+      @opcase(#OP_ADDI,  @addi)
+      @opcase(#OP_SLTU,  @sltu)
+      @opcase(#OP_SLT,   @slt)
+      @opcase(#OP_SR,    @sr)
+      @opcase(#OP_SL,    @sl)
+      @opcase(#OP_XOR,   @xor)
+      @opcase(#OP_OR,    @or)
+      @opcase(#OP_AND,   @and)
+      @opcase(#OP_SUB,   @sub)
+      @opcase(#OP_ADD,   @add)
+      @opcase(#OP_HALT,  @lane_end(#L_SB) @prevword @goto_start @set(#STATE_HALT) @goto_ip_word @lane_start(#L_SB))
   )
````

### 25. And a new line

`git show f592815c:src/experiments/cpu.bfm`

Changes since 24 (`14f6047d`):

````diff
@@ -4,4 +4,6 @@
 #define TRUE  1
 
+#define ENDL 0xA
+
 #define clear [-]
 #define inc(n) {repeat(n, +)}
@@ -138,11 +140,11 @@
 
 // MARK: -- Memory mapping
-#define OUT      0
-#define OUT_FLAG 1
+#define OUT      0x00
+#define OUT_FLAG 0x01
 
 // MARK: -- Lane Operations
 
-#define nextword @next(@LANES_COUNT)
-#define prevword @prev(@LANES_COUNT)
+#define nextword @next(#LANES_COUNT)
+#define prevword @prev(#LANES_COUNT)
 #define lane_start(n) @next(n)
 #define lane_end(n) {repeat(n, <)}
@@ -1388,5 +1390,5 @@
 // MARK: -- Program code
 
-#define HELLO {'H', 'e', 'l', 'l', 'o', ',', ' ', 'R', 'i', 'p', 'p', 'l', 'e'}
+#define HELLO {'H', 'e', 'l', 'l', 'o', ',', ' ', 'R', 'i', 'p', 'p', 'l', 'e', #ENDL}
 
 @nextword
````

### 26. The program moves to the top

`git show 903126fe:src/experiments/cpu.bfm`

Changes since 25 (`f592815c`):

````diff
@@ -1,4 +1,39 @@
 // MARK: ------------- START -------------
 
+#define PROGRAM {
+@prg(
+  // Memory
+  @lane(#L_MEM,
+    {for(s in {0,0,'H','e','l','l','o',',',' ','R','i','p','p','l','e','!',10,0}, @set(s) @nextword)}
+  ),
+
+  // Program
+  @program_start(@OP_LI    , @R3 , 0   , 0) // probably should always nop?
+  @cmd(@OP_LI    , @R4 , 3   , 0)
+  @cmd(@OP_LI    , @R5 , 2   , 0)
+  @cmd(@OP_LOAD  , @R3 , @R0 , @R5)
+  @cmd(@OP_BNE   , @R3 , @R0 , 2)
+  @cmd(@OP_HALT  , 0   , 0   , 0)
+  @cmd(@OP_ADDI  , @R5 , @R5 , 1)
+  @cmd(@OP_STOR  , @R3 , @R0 , 0)
+  @cmd(@OP_JALR  , @R0 , @R0 , @R4)
+  @program_end
+)
+}
+
+// MARK: ----------- CODE END ----------
+
+
+
+
+
+
+
+
+
+
+
+
+
 #define FALSE 0
 #define TRUE  1
@@ -204,6 +239,40 @@
 // MARK: -- IP movement
 
+#define set_noinc_pc_flag {
+  @prevword
+  @goto_start
+  @lane(@L_SA, @set(1))
+  @nextword
+  @goto_ip_word
+}
+
 // Requires to be on IP
 #define move_ip_next_command {
+
+  @prevword
+  @goto_start
+  @lane(@L_SA,
+    @if
+      @lane_end(@L_SA)
+      @lane(@L_REG,
+          @nextwords(2) @dec(1) @prevwords(2) // PC
+      )
+
+      @nextword
+      @goto_ip_word
+      @fl(@prevword
+        - @prevword
+        - @prevword
+        - @prevword
+        - @prevword
+      )
+      @goto_start
+      @lane_start(@L_SA)
+    @endif
+  )
+
+  @nextword
+  @goto_ip_word
+
   @fl( {repeat(@CMD_SIZE, +@nextword)} ) @prevword
   @goto_PC @inc(1) @lane_end(@L_REG)
@@ -730,5 +799,5 @@
     @prevwords(2)
 
-    // So now, @CMD_SIZE * PC times we need to :
+    // So now, @CMD_SIZE * PC + 1 times we need to :
     @nextwords(2)
     @times( // @CMD_SIZE times
@@ -767,4 +836,5 @@
   @goto_ip_word
 
+  @fl({repeat(4, @set(1) @nextword)})
   @prevword
   @fl(@clear) // We need 0 in the last fastlane pos
@@ -837,4 +907,6 @@
   // Now bank and addr are in word[-2] and word[-3]
 
+  @set_noinc_pc_flag
+
   @_jump_to_bank_addr
 }
@@ -916,4 +988,6 @@
 
     @nextwords(2)
+
+
     @lane(@L_SA,
       @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
@@ -941,5 +1015,8 @@
     // Copied. Safe to jump!
 
-    @_jump_to_bank_addr
+    // MARK: HERE!!!
+    @set_noinc_pc_flag
+
+    @_jump_to_bank_addr // ?
 
   @endif
@@ -1377,62 +1454,7 @@
 
 @goto_start_slow
-@nextword
-
-// MARK: -- Program code
-
-// @program_start(@OP_LI,      @R3, 5,   0)       // R3 ← 5
-// @cmd(          @OP_LI,      @R4, 5,   0)       // R4 ← 5
-// @cmd(          @OP_BEQ,     @R3, @R4, 2)       // jump +1 if equal → skip HALT
-// @cmd(          @OP_HALT,    0,   0,   0)
-// @cmd(          @OP_LI,      @R5, 42,  0)       // should be executed
-// @program_end
-
-// MARK: -- Program code
-
-#define HELLO {'H', 'e', 'l', 'l', 'o', ',', ' ', 'R', 'i', 'p', 'p', 'l', 'e', #ENDL}
-
-@nextword
-@lane(#L_MEM,
-  {for(s in #HELLO, @set(s) @nextword)}
-)
-
-@goto_start_slow
-@nextword
-
-@program_start(@OP_LI,     #R3, 0,   0)     // R3 is loader
-@cmd(          @OP_LI,     #R4, 4,   0)     // jump address, stable
-@cmd(          @OP_LI,     #R5, 2,   0)     // memory pointer
-
-@cmd(          @OP_JALR,   #R4, 0,   #R4)   // unnecessary, but let it be
-
-@cmd(          @OP_LOAD,   #R3, 0,   #R5)   // load letter
-@cmd(          @OP_BNE,    #R3, 0,   1)     // if 0 - halt
-
-@cmd(          @OP_HALT,   0,   0,   0)
-
-@cmd(          @OP_ADDI,   #R5, #R5, 1)     // inc r5
-
-@cmd(          @OP_STOR,   #R3, 0,   0)     // send letter to i/o output
-
-@cmd(          @OP_JALR,   #R4, 0, #R4)     // loop
-
-
-
-
-// @program_start(@OP_LI,     @R3, 5,   0)
-// @cmd(          @OP_LI,     @R4, 3,   0)
-// @cmd(          @OP_JALR,   @R4, 0,   @R4)     // call loop
 
-// -------- LOOP BODY START (addr 3) --------
-// @cmd(          @OP_LI,     @R6, 1,   0)       // R4 ← 1
-// @cmd(          @OP_SUB,    @R3, @R3, @R6)     // R1 -= 1
-// @cmd(          @OP_ADD,    @R8, @R8, @R6)     // R1 -= 1
-// @cmd(          @OP_BNE,    @R3, @R0, 1)       // If R1 ≠ 0, jump over next line
-// @cmd(          @OP_HALT,   0,   0,   0)       // If equal, HALT
-// @cmd(          @OP_JALR,   @RA, 0,   @R4)     // call loop again
-// @cmd(          @OP_LI,     @R6, 42,  0)       // Should never be executed
-@program_end
-@nop
-// MARK: -- Program code end
+#define prg(data, code) data @goto_start_slow @nextword code
+@PROGRAM
 
 @prevword
````

### 27. JAL in the loop

`git show 1f42bd68:src/experiments/cpu.bfm`

Changes since 26 (`903126fe`):

````diff
@@ -2,12 +2,13 @@
 
 #define PROGRAM {
+
 @prg(
   // Memory
   @lane(#L_MEM,
-    {for(s in {0,0,'H','e','l','l','o',',',' ','R','i','p','p','l','e','!',10,0}, @set(s) @nextword)}
+    {for(s in {'H','e','l','l','o',',',' ','R','i','p','p','l','e','!',10,0}, @set(s) @nextword)}
   ),
 
   // Program
-  @program_start(@OP_LI    , @R3 , 0   , 0) // probably should always nop?
+  @program_start(@OP_LI    , @R3 , 0   , 0)
   @cmd(@OP_LI    , @R4 , 3   , 0)
   @cmd(@OP_LI    , @R5 , 2   , 0)
@@ -17,7 +18,8 @@
   @cmd(@OP_ADDI  , @R5 , @R5 , 1)
   @cmd(@OP_STOR  , @R3 , @R0 , 0)
-  @cmd(@OP_JALR  , @R0 , @R0 , @R4)
+  @cmd(@OP_JAL   , 0   , 0   , 3)
   @program_end
 )
+
 }
 
@@ -237,5 +239,7 @@
 #define goto_ip_left @fl(@goto_nonzero_left_lane @nextword)
 
-// MARK: -- IP movement
+// MARK: -- IP movement and prg flow
+
+#define skip_mmapped @lane(#L_MEM, @nextwords(2))
 
 #define set_noinc_pc_flag {
@@ -1455,4 +1459,6 @@
 @goto_start_slow
 
+@skip_mmapped
+
 #define prg(data, code) data @goto_start_slow @nextword code
 @PROGRAM
````

### 28. FizzBuzz

`git show f7edb480:src/experiments/cpu.bfm`

Changes since 27 (`1f42bd68`):

````diff
@@ -1,25 +1,95 @@
 // MARK: ------------- START -------------
 
-#define PROGRAM {
+#define DEBUG 0
+
+#define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}
 
+#define PROGRAM {
 @prg(
   // Memory
   @lane(#L_MEM,
-    {for(s in {'H','e','l','l','o',',',' ','R','i','p','p','l','e','!',10,0}, @set(s) @nextword)}
+    {for(s in {'F','i','z','z',0,'B','u','z','z',0,'F','i','z','z','B','u','z','z',0,10,0,' ',0}, @set(s) @nextword)}
   ),
 
   // Program
-  @program_start(@OP_LI    , @R3 , 0   , 0)
-  @cmd(@OP_LI    , @R4 , 3   , 0)
-  @cmd(@OP_LI    , @R5 , 2   , 0)
-  @cmd(@OP_LOAD  , @R3 , @R0 , @R5)
-  @cmd(@OP_BNE   , @R3 , @R0 , 2)
+  @program_start(@OP_LI    , @R3 , 1   , 0)
+  @cmd(@OP_LI    , @R4 , 101 , 0)
+  @cmd(@OP_BEQ   , @R3 , @R4 , 35)
+  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
+  @cmd(@OP_LI    , @R6 , 15  , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 38)
+  @cmd(@OP_BEQ   , @R7 , @R0 , 11)
+  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
+  @cmd(@OP_LI    , @R6 , 3   , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 38)
+  @cmd(@OP_BEQ   , @R7 , @R0 , 10)
+  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
+  @cmd(@OP_LI    , @R6 , 5   , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 38)
+  @cmd(@OP_BEQ   , @R7 , @R0 , 9)
+  @cmd(@OP_JAL   , 0   , 0   , 51)
+  @cmd(@OP_JAL   , 0   , 0   , 26)
+  @cmd(@OP_LI    , @R8 , 12  , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 44)
+  @cmd(@OP_JAL   , 0   , 0   , 26)
+  @cmd(@OP_LI    , @R8 , 2   , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 44)
+  @cmd(@OP_JAL   , 0   , 0   , 26)
+  @cmd(@OP_LI    , @R8 , 7   , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 44)
+  @cmd(@OP_JAL   , 0   , 0   , 26)
+  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
+  @cmd(@OP_LI    , @R6 , 10  , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 38)
+  @cmd(@OP_BEQ   , @R7 , @R0 , 4)
+  @cmd(@OP_LI    , @R8 , 23  , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 44)
+  @cmd(@OP_JAL   , 0   , 0   , 35)
+  @cmd(@OP_LI    , @R8 , 21  , 0)
+  @cmd(@OP_JAL   , 0   , 0   , 44)
+  @cmd(@OP_ADDI  , @R3 , @R3 , 1)
+  @cmd(@OP_JAL   , 0   , 0   , 1)
   @cmd(@OP_HALT  , 0   , 0   , 0)
-  @cmd(@OP_ADDI  , @R5 , @R5 , 1)
-  @cmd(@OP_STOR  , @R3 , @R0 , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 3)
+  @cmd(@OP_ADD   , @R9 , @RA , @R0)
+  @cmd(@OP_ADD   , @R7 , @R5 , @R0)
+  @cmd(@OP_BLT   , @R7 , @R6 , 3)
+  @cmd(@OP_SUB   , @R7 , @R7 , @R6)
+  @cmd(@OP_JAL   , 0   , 0   , 40)
+  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
+  @cmd(@OP_ADD   , @R9 , @RA , @R0)
+  @cmd(@OP_LOAD  , @R10, @R0 , @R8)
+  @cmd(@OP_BEQ   , @R10, @R0 , 4)
+  @cmd(@OP_STOR  , @R10, @R0 , 0)
+  @cmd(@OP_ADDI  , @R8 , @R8 , 1)
+  @cmd(@OP_JAL   , 0   , 0   , 45)
+  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
+  @cmd(@OP_ADD   , @R9 , @RA , @R0)
+  @cmd(@OP_LI    , @R10, 100 , 0)
+  @cmd(@OP_BNE   , @R3 , @R10, 7)
+  @cmd(@OP_LI    , @R10, 49  , 0)
+  @cmd(@OP_STOR  , @R10, @R0 , 0)
+  @cmd(@OP_LI    , @R10, 48  , 0)
+  @cmd(@OP_STOR  , @R10, @R0 , 0)
+  @cmd(@OP_STOR  , @R10, @R0 , 0)
+  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
+  @cmd(@OP_LI    , @R10, 10  , 0)
+  @cmd(@OP_BLT   , @R3 , @R10, 13)
+  @cmd(@OP_ADD   , @R12, @R3 , @R0)
+  @cmd(@OP_LI    , @R13, 0   , 0)
+  @cmd(@OP_SLT   , @R11, @R12, @R10)
+  @cmd(@OP_BNE   , @R11, @R0 , 4)
+  @cmd(@OP_SUB   , @R12, @R12, @R10)
+  @cmd(@OP_ADDI  , @R13, @R13, 1)
+  @cmd(@OP_JAL   , 0   , 0   , 64)
+  @cmd(@OP_ADDI  , @R13, @R13, 48)
+  @cmd(@OP_STOR  , @R13, @R0 , 0)
+  @cmd(@OP_ADDI  , @R12, @R12, 48)
+  @cmd(@OP_STOR  , @R12, @R0 , 0)
+  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
+  @cmd(@OP_ADDI  , @R10, @R3 , 48)
+  @cmd(@OP_STOR  , @R10, @R0 , 0)
+  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
   @program_end
 )
-
 }
 
@@ -118,5 +188,5 @@
 
 #define OP_HALT 0
-#define OP_NOP  0
+#define OP_NOP  0 // TODO: Make some real code
 
 #define OP_ADD  0x1
@@ -150,4 +220,6 @@
 #define OP_BGE  0x18
 
+#define OP_BRK  0x19
+
 // MARK: ----- Register Constants
 #define REG_ZONE_W  20
@@ -253,5 +325,4 @@
 // Requires to be on IP
 #define move_ip_next_command {
-
   @prevword
   @goto_start
@@ -284,4 +355,5 @@
   @goto_ip_word
   @prevword
+
 }
 
@@ -304,4 +376,10 @@
 #define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)} @nextword
 
+#define _inc_and_copy_pc_ra {
+   >+<
+   @_copy_pc_ra
+   >-<
+}
+
 #define _copy_pc_ra {
   @copy_reg_to_A_via_B
@@ -513,7 +591,4 @@
     @nextwords(3)
     op
-    @clear_and_mark_destination_register
-    @move_result_to_destination_register
-    @reset_register_mark
 }
 
@@ -736,10 +811,12 @@
   @lane(@L_SA,
     @nextwords(8)
-    {repeat(18, @clear >)}
+    {repeat(18, @clear @nextword)}
     >
-    {repeat(18, @clear <)}
+    {repeat(18, @clear @prevword)}
     <
     @prevwords(8)
   )
+
+
 }
 
@@ -850,9 +927,11 @@
   @lane_reg_end
 
-  @_copy_pc_ra
+  // Copy PC to RA // Here is the bug! We need to put +1 here!
+
+  @_inc_and_copy_pc_ra
+
 
   @nextword
 
-  // Copy PC to RA
   @_copy_pc_ra
 
@@ -914,4 +993,6 @@
 
   @_jump_to_bank_addr
+
+
 }
 
@@ -1483,5 +1564,5 @@
   @nextword
 
-  @goto_ip_word
+  @goto_ip_word #BRK_IF_DEBUG
   @lane(@L_CODE, @copy_to_A)
   @lane(@L_SA,
@@ -1489,5 +1570,7 @@
 
     // MARK: ------- Opcode Switch
-    @switch(25, @default, >, <)
+    @switch(26, @default, >, <)
+
+      @opcase(#OP_BRK,   $ )
 
       @opcase(#OP_BGE,   @bge)
````

Complete:

````brainfuck
// MARK: ------------- START -------------

#define DEBUG 0

#define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}

#define PROGRAM {
@prg(
  // Memory
  @lane(#L_MEM,
    {for(s in {'F','i','z','z',0,'B','u','z','z',0,'F','i','z','z','B','u','z','z',0,10,0,' ',0}, @set(s) @nextword)}
  ),

  // Program
  @program_start(@OP_LI    , @R3 , 1   , 0)
  @cmd(@OP_LI    , @R4 , 101 , 0)
  @cmd(@OP_BEQ   , @R3 , @R4 , 35)
  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
  @cmd(@OP_LI    , @R6 , 15  , 0)
  @cmd(@OP_JAL   , 0   , 0   , 38)
  @cmd(@OP_BEQ   , @R7 , @R0 , 11)
  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
  @cmd(@OP_LI    , @R6 , 3   , 0)
  @cmd(@OP_JAL   , 0   , 0   , 38)
  @cmd(@OP_BEQ   , @R7 , @R0 , 10)
  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
  @cmd(@OP_LI    , @R6 , 5   , 0)
  @cmd(@OP_JAL   , 0   , 0   , 38)
  @cmd(@OP_BEQ   , @R7 , @R0 , 9)
  @cmd(@OP_JAL   , 0   , 0   , 51)
  @cmd(@OP_JAL   , 0   , 0   , 26)
  @cmd(@OP_LI    , @R8 , 12  , 0)
  @cmd(@OP_JAL   , 0   , 0   , 44)
  @cmd(@OP_JAL   , 0   , 0   , 26)
  @cmd(@OP_LI    , @R8 , 2   , 0)
  @cmd(@OP_JAL   , 0   , 0   , 44)
  @cmd(@OP_JAL   , 0   , 0   , 26)
  @cmd(@OP_LI    , @R8 , 7   , 0)
  @cmd(@OP_JAL   , 0   , 0   , 44)
  @cmd(@OP_JAL   , 0   , 0   , 26)
  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
  @cmd(@OP_LI    , @R6 , 10  , 0)
  @cmd(@OP_JAL   , 0   , 0   , 38)
  @cmd(@OP_BEQ   , @R7 , @R0 , 4)
  @cmd(@OP_LI    , @R8 , 23  , 0)
  @cmd(@OP_JAL   , 0   , 0   , 44)
  @cmd(@OP_JAL   , 0   , 0   , 35)
  @cmd(@OP_LI    , @R8 , 21  , 0)
  @cmd(@OP_JAL   , 0   , 0   , 44)
  @cmd(@OP_ADDI  , @R3 , @R3 , 1)
  @cmd(@OP_JAL   , 0   , 0   , 1)
  @cmd(@OP_HALT  , 0   , 0   , 0)
  @cmd(@OP_ADD   , @R9 , @RA , @R0)
  @cmd(@OP_ADD   , @R7 , @R5 , @R0)
  @cmd(@OP_BLT   , @R7 , @R6 , 3)
  @cmd(@OP_SUB   , @R7 , @R7 , @R6)
  @cmd(@OP_JAL   , 0   , 0   , 40)
  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
  @cmd(@OP_ADD   , @R9 , @RA , @R0)
  @cmd(@OP_LOAD  , @R10, @R0 , @R8)
  @cmd(@OP_BEQ   , @R10, @R0 , 4)
  @cmd(@OP_STOR  , @R10, @R0 , 0)
  @cmd(@OP_ADDI  , @R8 , @R8 , 1)
  @cmd(@OP_JAL   , 0   , 0   , 45)
  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
  @cmd(@OP_ADD   , @R9 , @RA , @R0)
  @cmd(@OP_LI    , @R10, 100 , 0)
  @cmd(@OP_BNE   , @R3 , @R10, 7)
  @cmd(@OP_LI    , @R10, 49  , 0)
  @cmd(@OP_STOR  , @R10, @R0 , 0)
  @cmd(@OP_LI    , @R10, 48  , 0)
  @cmd(@OP_STOR  , @R10, @R0 , 0)
  @cmd(@OP_STOR  , @R10, @R0 , 0)
  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
  @cmd(@OP_LI    , @R10, 10  , 0)
  @cmd(@OP_BLT   , @R3 , @R10, 13)
  @cmd(@OP_ADD   , @R12, @R3 , @R0)
  @cmd(@OP_LI    , @R13, 0   , 0)
  @cmd(@OP_SLT   , @R11, @R12, @R10)
  @cmd(@OP_BNE   , @R11, @R0 , 4)
  @cmd(@OP_SUB   , @R12, @R12, @R10)
  @cmd(@OP_ADDI  , @R13, @R13, 1)
  @cmd(@OP_JAL   , 0   , 0   , 64)
  @cmd(@OP_ADDI  , @R13, @R13, 48)
  @cmd(@OP_STOR  , @R13, @R0 , 0)
  @cmd(@OP_ADDI  , @R12, @R12, 48)
  @cmd(@OP_STOR  , @R12, @R0 , 0)
  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
  @cmd(@OP_ADDI  , @R10, @R3 , 48)
  @cmd(@OP_STOR  , @R10, @R0 , 0)
  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
  @program_end
)
}

// MARK: ----------- CODE END ----------













#define FALSE 0
#define TRUE  1

#define ENDL 0xA

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}
#define nop +-
#define print .

#define set_int_max @clear -


// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, clear then execute
#define if [ @clear
#define endif ]

// While current cell is non-zero
#define while(code) [code]
#define times(code) [- code]

// Basic loop n times

#define default [@clear]
#define switch(n_branches, default, flag, x) flag @clear+ x {repeat(n_branches, [-)} default
#define case(n, code, flag, x) flag [@clear code] x ]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) [$]
#define halt @break

// MARK: ----- Lane Constants

#define STATE_SETUP   3
#define STATE_RUNNING 2
#define STATE_HALT    1

#define BANK_SIZE 16 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
#define CMD_SIZE 4

#define LANES_COUNT 8

#define L_START 0

#define L_REG 1

#define L_POINTER 2

#define L_CODE 3
#define L_RAM 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// Shorter aliases
#define L_SA @L_SCRATCH_A
#define L_SB @L_SCRATCH_B
#define L_PTR @L_POINTER
#define L_MEM @L_RAM

// FASTLANE is always the last lane, marking the range between start and instruction pointer

// MARK: ----- Opcode Constants
#define cmd_halt @halt

#define T_OP  0
#define T_VAL 1

#define OP_HALT 0
#define OP_NOP  0 // TODO: Make some real code

#define OP_ADD  0x1
#define OP_SUB  0x2
#define OP_AND  0x3
#define OP_OR   0x4
#define OP_XOR  0x5
#define OP_SL   0x6 // Bit Shift Left
#define OP_SR   0x7 // Bit Shift Right
#define OP_SLT  0x8 // Set Less Than signed
#define OP_SLTU 0x9 // Set Less Than unsigned

#define OP_ADDI 0xA
#define OP_ANDI 0xB
#define OP_ORI  0xC
#define OP_XORI 0xD
#define OP_LI   0xE
#define OP_SLI  0xF
#define OP_SRI  0x10

#define OP_LOAD 0x11

#define OP_STOR 0x12

#define OP_JAL  0x13
#define OP_JALR 0x14

#define OP_BEQ  0x15
#define OP_BNE  0x16
#define OP_BLT  0x17
#define OP_BGE  0x18

#define OP_BRK  0x19

// MARK: ----- Register Constants
#define REG_ZONE_W  20
#define REG_ZONE_CW 5

#define R0   0

#define PC   1
#define PCB  2

#define RA   3 // R1
#define RAB  4 // R2

#define R3   5
#define R4   6
#define R5   7
#define R6   8
#define R7   9
#define R8   10
#define R9   11
#define R10  12
#define R11  13
#define R12  14
#define R13  15
#define R14  16
#define R15  17

// MARK: -- Memory mapping
#define OUT      0x00
#define OUT_FLAG 0x01

// MARK: -- Lane Operations

#define nextword @next(#LANES_COUNT)
#define prevword @prev(#LANES_COUNT)
#define lane_start(n) @next(n)
#define lane_end(n) {repeat(n, <)}

#define nextwords(n) {repeat(n, @nextword)}
#define prevwords(n) {repeat(n, @prevword)}

#define lane_reg @lane_start(@L_REG)
#define lane_reg_end @lane_end(@L_REG)

#define lane(lane, code) @lane_start(lane) code @lane_end(lane)

#define fastlane @nextword <
#define fastlane_end > @prevword

#define fl(code) @fastlane code @fastlane_end

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define clear_to_zero_left_lane [-@left(@LANES_COUNT)]

// MARK: -- Movement Helpers

#define set_lane(lane, v) @lane(lane, @set(v))

#define instr(instrs) @nextwords(3) instrs @nextwords(5)

#define _instr(value, ftl) + @lane(@L_CODE, @set(value)) @fl(@set(ftl)) @prevword
#define i1(value) @_instr(value, 1)
#define i0(value) @_instr(value, 0)

#define move_to(dest, source) [-dest+source]dest

#define move_l @move_to(@prevword, @nextword)
#define move_r @move_to(@nextword, @prevword)

#define move_l_n(n) @move_to(@prevwords(n), @nextwords(n))
#define move_r_n(n) @move_to(@nextwords(n), @prevwords(n))

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fl(@goto_zero_left_lane)

// To make sure it always works: go to start, and then go to IP from the left
#define goto_ip_word @goto_start @nextword @fl(@goto_zero_right_lane)
#define goto_ip_left @fl(@goto_nonzero_left_lane @nextword)

// MARK: -- IP movement and prg flow

#define skip_mmapped @lane(#L_MEM, @nextwords(2))

#define set_noinc_pc_flag {
  @prevword
  @goto_start
  @lane(@L_SA, @set(1))
  @nextword
  @goto_ip_word
}

// Requires to be on IP
#define move_ip_next_command {
  @prevword
  @goto_start
  @lane(@L_SA,
    @if
      @lane_end(@L_SA)
      @lane(@L_REG,
          @nextwords(2) @dec(1) @prevwords(2) // PC
      )

      @nextword
      @goto_ip_word
      @fl(@prevword
        - @prevword
        - @prevword
        - @prevword
        - @prevword
      )
      @goto_start
      @lane_start(@L_SA)
    @endif
  )

  @nextword
  @goto_ip_word

  @fl( {repeat(@CMD_SIZE, +@nextword)} ) @prevword
  @goto_PC @inc(1) @lane_end(@L_REG)
  // TODO: IF INCREMENT WRAPPED PC, NEED TO INC PCB!!!
  @goto_ip_word
  @prevword

}

// MARK: -- PTR ops

#define goto_ptr_start @lane(@L_POINTER, @goto_zero_left_lane)
#define goto_ptr_end @lane(@L_POINTER, @goto_zero_right_lane)

#define ptr_cleanup {
  @lane(@L_POINTER,
    @goto_zero_right_lane
    @prevword
    [-@prevword]
  )
}

// MARK: -- Registers Movement
// TODO: Make these conform to "all goto ops go to word n lane L_START"
#define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)} @nextword
#define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)} @nextword

#define _inc_and_copy_pc_ra {
   >+<
   @_copy_pc_ra
   >-<
}

#define _copy_pc_ra {
  @copy_reg_to_A_via_B

  @nextwords(2)
  @lane(@L_REG, @clear)
  @prevwords(2)

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(2)
      @lane_reg
      +
      @lane_reg_end
      @prevwords(2)
      @lane_start(@L_SA)
    )
  )
}

// MARK: -- Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<

#define copy_value_to_A @lane(@L_CODE, @copy_to_A)
#define copy_value_to_B @lane(@L_CODE, @copy_to_B)

#define copy_reg_to_A_via_B @lane(@L_REG, [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<<)

// MARK: -- Registers fetch
#define mark_register(offs) {
  @lane(@L_SA, // MARK: do lane times
    @times(
      @lane_end(@L_SA)
      @goto_start

      @nextword

      @lane(@L_PTR, [@nextword]+)

      @goto_start
      @nextword

      @goto_ip_word
      offs
      @lane_start(@L_SA)
    )
  )
}

#define goto_marked_register {
  @goto_start
  @nextword
  @goto_ptr_end
}

#define move_register_to_ip_sA(offs) {
  @lane(@L_REG,
    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
  )

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start
      @nextword
      @goto_ip_word

      offs
      @lane(@L_SA, +)
      @lane(@L_SB, @goto_nonzero_left_lane)
      @lane_start(@L_SA)
    )
  )
}


#define fetch_from_register(offs_from_ip) {
    offs_from_ip
    @copy_value_to_A
    @mark_register(offs_from_ip)
    @goto_marked_register
    @move_register_to_ip_sA(offs_from_ip)
    @fetch_register_cleanup
}

#define fetch_register_cleanup {
    @lane(@L_SB, @clear)
    @goto_start
    @nextword
    @ptr_cleanup
    @nextword
    @goto_ip_word
}

#define clear_and_mark_destination_register {
    @prevword
    @copy_value_to_A
    @mark_register(@prevword)
    @goto_marked_register
    @lane(@L_REG, @clear)
    @goto_ip_word
}

#define move_result_to_destination_register {
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_marked_register
      @lane(@L_REG, +)
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )
}

#define reset_register_mark {
    @prevword

    @goto_start
    @nextword

    @ptr_cleanup
    @nextword
    @goto_ip_word
}

// MARK: -- math and logic

#define eq(tox, toy) [-toy-tox]+toy[tox-toy[-]] tox
#define not(totemp, tox) - [totemp-tox-] totemp[tox+totemp-] tox
#define neq(tox, toy) @eq(tox, toy) @not(tox, toy)

// Ok. This abomination works ONLY in sA, required layout words: [0, y, >x, [0, 1]]
#define lt {
  @nextword > + < @prevword
  +@prevword+@nextword

  [-@prevword-[@prevword]@nextword @nextword]

  >[-
       // BLOCK (a>=b)
      < @prevword @set(0) @nextword >
  ]

  @nextword[-
       // BLOCK(a<b)
    < @prevwords(2) - @nextword @set(1) @nextwords(2) >
  ]

  < @prevword @prevword
}

// MARK: -- simple_register_op

#define two_registers_op(op) {
    @fetch_from_register(@prevword @prevword)
    @fetch_from_register(@prevword @prevword @prevword)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define two_registers_op_no_set(op) {
    @fetch_from_register(@prevword @prevword)
    @fetch_from_register(@prevword @prevword @prevword)
    op
}

#define two_registers_branch_op(op) {
  @fetch_from_register(@prevword)
  @fetch_from_register(@prevword @prevword)
  op
}

#define one_register_op(op) {
    @fetch_from_register(@prevwords(2))
    // Load immediate
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define no_register_imm1_op(op) {
    // Load immediate
    @prevwords(2)
    @copy_value_to_A
    @nextwords(2)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define no_register_imm2_op(op) {
    // Load immediate
    @prevwords(2)
    @copy_value_to_A
    @nextwords(2)
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
}

// MARK: ------------ ALU ops ------------
// Result is stored in sB of the IP word

#define alu_add {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [-@nextword+@prevword]
    @nextword
    @move_to(@nextword @nextword >, < @prevword @prevword)
    <
  )
}

#define alu_sub {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [@nextword-@prevword>+<-]
    >[<+>-]<
    @clear
    @nextword
    @move_r
    @nextword
    @clear
    @prevword
    @move_r
    [->+<]
  )
}

#define _alu_bin(binop) {
  @prevwords(3)
  @lane(@L_SA,
    @move_to(@nextwords(3), @prevwords(3))
    @prevwords(2)
    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )
  @dec2bin(@sA)
  @dec2bin(@sB)
  @nextwords(9)
  @prefill_fastlane(15)
  @nextword
  @goto_zero_right_lane
  @set(1)
  [
    binop
    @prevword
  ]
  @prevwords(9)
  @bin2dec
  @lane(@L_SA, [->+<])
}

#define alu_and @_alu_bin(@bit_and)
#define alu_or @_alu_bin(@bit_or)
#define alu_xor @_alu_bin(@bit_xor)

#define setup_alu_shift {
  @lane(@L_SA,
    @prevwords(2)
    @move_to(@nextwords(2),  @prevwords(2))
  )
  @dec2bin(@sA)
  @prevwords(3)
  @lane(@L_SA,
    @move_to(@nextwords(3), @prevwords(3))
  )
}

#define alu_sl {
  @setup_alu_shift

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(9)
      @prefill_fastlane(16) // Yes, 16 to capture the LSB

      @nextword
      @times(

        @lane(@L_SA,
          @move_l
          @nextword
        )

        @nextword
      )

      @goto_ip_left
      @lane_start(@L_SA)
    )
  )

  @lane(@L_SA,
    @nextwords(9)
    @clear
    @prevwords(9)
  )

  @bin2dec

  @lane(@L_SA, [->+<]) // MARK: Candidate for extract
}

#define alu_sr {
  @setup_alu_shift

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(9)
      @prefill_fastlane(16) // Yes, 16 to capture the LSB
      @nextword
      @goto_zero_right_lane

      @prevword

      @times(
        @lane(@L_SA,
          @move_r
          @prevword
        )

        @prevword
      )

      @goto_ip_left
      @lane_start(@L_SA)
    )
  )

  @lane(@L_SA,
    @nextwords(26)
    @clear
    @prevwords(26)
  )

  @bin2dec

  @lane(@L_SA, [->+<])
}

#define _alu_slt_different_sign {
  // If the sign is different, then we just move rs's sign to the result cell
  @lane(@L_SA,
    @prevword

    @move_to(@prevwords(8) >, < @nextwords(8))
    <
    @nextwords(8)
  )
}

#define _alu_slt_same_sign {
  @lane(@L_SA,
    @nextwords(2)
    // Clean the old binary representations
    {repeat(16, @clear @nextword)}
    >
    {repeat(16, @clear @prevword)}
    <
    @prevwords(2)

    @prevwords(10)

    @move_r
    @prevword >
    @move_r <
  )

  @_cmp_unsigned_lt

  @lane(@L_SA, [->+<])

  @nextwords(8)
}

#define alu_slt {
  @prevwords(2)
  @lane_start(@L_SA) // MARK: Bad Pavlo, starts at sA, ends at sB
  [-@nextword+@nextword+@prevwords(2)]@nextwords(2)

  @prevwords(3)
  [->+<]>
  [-@nextwords(2)+@nextword+@prevwords(3)]@nextwords(3)
  @lane_end(@L_SB)

  @dec2bin(@sA)
  @dec2bin(@sB)

  @nextwords(10)
  @lane_start(@L_SA)

  [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
  >
  [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
  <

  @prevwords(1)

  [->+<]
  >+

  @switch(3, @default, @lane_end(@L_SB), @lane_start(@L_SB))
  @case(3, @_alu_slt_same_sign, @lane_end(@L_SB), @lane_start(@L_SB))
  @case(2, @_alu_slt_different_sign, @lane_end(@L_SB), @lane_start(@L_SB)) // When signs are different, the one with 0 is bigger. We can just copy the sign of the second operand
  @case(1, @_alu_slt_same_sign, @lane_end(@L_SB), @lane_start(@L_SB))

  @prevwords(8)
  @lane_end(@L_SB)

  // Cleanup
  @prevword
  @lane(@L_SA, @clear > @clear <)
  @nextword

  @lane(@L_SA,
    @nextwords(8)
    {repeat(18, @clear @nextword)}
    >
    {repeat(18, @clear @prevword)}
    <
    @prevwords(8)
  )


}

#define alu_sltu {
  @lane(@L_SA,
    @prevwords(2)
    @move_r_n(2)
    @prevwords(3)
    @move_to(@nextwords(3) >, < @prevwords(3)) <
  )

  @_cmp_unsigned_lt

  @lane(@L_SA, [->+<])
}

// MARK: ---------- ALU ops end ----------

// MARK: ---------- Instructions ---------

#define _jump_to_bank_addr {
  // MARK: START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
  @prevword
  @fl(
    [
      @fastlane_end
      @lane(@L_PTR, +)
      @fastlane
      @prevword
    ]
  )

  @nextword
  @goto_ptr_end

  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
  @prevword
  @fl([-@prevword])

  @fl(@prefill_fastlane(@REG_ZONE_W))

  @nextword
  @goto_ptr_end

  @prevword
  @lane(@L_SA, @set(@BANK_SIZE))
  @lane(@L_SB, @set(@CMD_SIZE))

  @prevword
  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
    @nextword @clear < @clear > @prevword // MARK: Now let's just clear the fuck out
  )

  @prevword

  @lane(@L_SB,
    @nextwords(2)
      @set(@CMD_SIZE)
    @prevwords(2)

    // So now, @CMD_SIZE * PC + 1 times we need to :
    @nextwords(2)
    @times( // @CMD_SIZE times
      // Copy PC to sA
      @prevwords(2)
      [-<+@nextword+@prevword>]
       <@nextword
      [->@prevword+@nextword<]
      @prevword>

      @times( // PC times
        @lane_end(@L_SB)
        @goto_ptr_start

        @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)

        @nextword
        @goto_ptr_end
        @prevwords(3)
        @lane_start(@L_SB)
      )

      <[->+<]>
      @nextwords(2)
    )

    @prevwords(2)
    @clear
    @nextwords(2)
  )

  @goto_ptr_start
  @nextword
  @ptr_cleanup
  @nextword
  @goto_ip_word

  @fl({repeat(4, @set(1) @nextword)})
  @prevword
  @fl(@clear) // We need 0 in the last fastlane pos
}

#define ins_jal {
  @prevword
  @goto_PC
  @lane_reg_end

  // Copy PC to RA // Here is the bug! We need to put +1 here!

  @_inc_and_copy_pc_ra


  @nextword

  @_copy_pc_ra

  @goto_ip_word
  @prevwords(2)
  @lane(@L_SA, // First op param is BANK
    [->+@nextwords(2)+@prevwords(2)<]@nextwords(2)
  )

  // MARK: Candidate for "set pcb"
  @prevword
  @goto_start
  @goto_PCB @clear
  @lane_reg_end
  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @goto_PCB
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  @prevwords(3)
  @lane(@L_SA, // Second op param is ADDR
    [->+@nextwords(3)+@prevwords(3)<]@nextwords(3)
  )

  // MARK: Candidate for "set pc"
  @prevword
  @goto_start
  @nextword

  @goto_PC @clear
  @lane_reg_end

  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @nextword @goto_PC
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  // Now bank and addr are in word[-2] and word[-3]

  @set_noinc_pc_flag

  @_jump_to_bank_addr


}

#define ins_beq(should_inverse) @ins_branch(@eq(@nextword, @prevword), should_inverse)
#define ins_blt(should_inverse) @ins_branch(@lt, should_inverse)

#define ins_branch(cmp, should_inverse) {
  @prevword

  @lane(@L_SA,
    cmp
    {if(should_inverse, @not(>, <), @nop)}
  )
  @lane_start(@L_SA)

  // Early exit
  // Copy comparison result to here[-2]
  [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))

  @eq(<, >)  // if zero
  @if
    @lane_end(@L_SA)
    @nextword
  @endif

  @prevword [-@nextword+@prevword] @nextword

  @if
    @lane_end(@L_SA)

    // Copy from PCB to word[-1][sA], extract and reuse for other branch commands
    @goto_PCB
    @lane_reg_end
    @copy_reg_to_A_via_B

    @lane(@L_SA,
      @times(
        @lane_end(@L_SA)
        @goto_ip_word
        @prevword
        @lane(@L_SA, +)
        @goto_PCB
        @lane_reg_end
        @lane_start(@L_SA)
      )
    )
    @goto_ip_word // word[-1][sA] LOADED from PCB

    // move it to word[-2]
    @prevword

    @lane(@L_SA,
      @move_to(@prevword >, < @nextword) <
    )

    @nextwords(2)

    @prevword
    @goto_PC
    @lane_reg_end
    @copy_reg_to_A_via_B

    @lane(@L_SA,
      @times(
        @lane_end(@L_SA)
        @goto_ip_word
        @prevword
        @lane(@L_SA, +)
        @goto_PC
        @lane_reg_end
        @lane_start(@L_SA)
      )
    )
    @goto_ip_word

    @prevwords(3)
    @copy_value_to_B

    @nextwords(2)


    @lane(@L_SA,
      @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
    )

    // Now we need to copy new calculated addr to PC
    @lane(@L_SB,
      [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))
    )

    @goto_PC @clear @lane_reg_end
    @goto_ip_word
    @prevwords(4)

    @lane(@L_SB,
      @times(
        @lane_end(@L_SB)
        @goto_PC + @lane_reg_end
        @goto_ip_word
        @prevwords(4)
        @lane_start(@L_SB)
      )
    )
    @nextwords(4)
    // Copied. Safe to jump!

    // MARK: HERE!!!
    @set_noinc_pc_flag

    @_jump_to_bank_addr // ?

  @endif
}

#define mem_ptr_fill_banks(offs_from_ip) {
  @lane(@L_SB,
    @set(@BANK_SIZE)
  )
  @lane(@L_SA,
    @times(
      >
      @times(
        @lane_end(@L_SB)
        @goto_start
        @lane(@L_PTR, @goto_zero_right_lane @inc(1))

        @goto_ptr_start @nextword
        @nextword @goto_ip_word
        offs_from_ip
        @lane_start(@L_SB)
      )
      <
    )
  )
  @lane(@L_SB, @clear)
}

#define mem_ptr_fill(offs_from_ip) {
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start

      @lane(@L_PTR, @goto_zero_right_lane @inc(1))

      @nextword @goto_ip_word
      offs_from_ip
      @lane_start(@L_SA)
    )
  )
}

#define ins_stor {
  @fetch_from_register(@prevword)

  @prevwords(2)

  // Before all this shit we want to possibly mo mmapped shit
  // If we are writing to @OUT, then we want to twinkle twinkle

  @lane(@L_SA,
    // copy via sB prevword
    [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
  )

  // if @L_SB is not zero, then poop
  // if zero, then check addr

  // memory mapped io subroutine
  @prevword
    @lane(@L_SA,
      [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
    )

    @lane(@L_SB,
      @eq(@nextword, @prevword)
      [-@prevword+@prevword+@nextword @nextword] @prevword @prevword [-@nextword @nextword+ @prevword @prevword] @nextword @nextword

      @if
        @nextwords(2) <
          @print
        > @prevwords(2)
      @endif
    )
  @nextword

  @mem_ptr_fill_banks(@prevwords(2))

  // Filling ptr lane up to the needed cell
  @prevword
  @mem_ptr_fill(@prevwords(3))
  @nextwords(3)

  // clear mem
  @prevword
  @goto_start
  @goto_ptr_end
    @lane(@L_RAM, @clear)
  @goto_ptr_start
  @nextword
  @goto_ip_word

  // memset
  @prevword
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)

      @goto_start
      @goto_ptr_end
        @lane(@L_RAM, @inc(1))
        @prevword
      @goto_ptr_start
      @nextword
      @goto_ip_word

      @prevword
      @lane_start(@L_SA)
    )
  )


  @prevwords(3)
  @lane(@L_SB,
    @if
      @lane_end(@L_SB)
      @goto_start
        @lane(@L_RAM, @nextword @clear @inc(1) @prevword)
      @nextword
      @goto_ip_word
      @prevwords(3)
      @lane_start(@L_SB)
    @endif
  )
  @nextwords(2)

  @goto_start
  @ptr_cleanup
  @nextword
  @goto_ip_word
}

#define ins_load {
  @prevwords(2)
  @mem_ptr_fill_banks(@prevwords(2))

  // Filling ptr lane up to the needed cell
  @prevword
  @mem_ptr_fill(@prevwords(3))
  @nextwords(3)

  // memget
  @prevword
  @goto_start
  @goto_ptr_end

  @lane(@L_RAM,
    [->+>+<<] >> [-<<+>>] << // Copy ram value to sA via sB
  )

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)

      @prevword @goto_ptr_start

      @nextword @nextword
      @goto_ip_word
      @lane(@L_SB, @inc(1))
      @prevword
      @goto_start

      @goto_ptr_end
      @lane_start(@L_SA)
    )
  )

  @goto_start
  @ptr_cleanup
  @nextword
  @goto_ip_word
}

// MARK: --------Instructions end --------

// MARK: -- Bin ops
#define bit_and {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )
  @lane(@L_SB, [-<+>]) // copy b to a
}

#define bit_or {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )

  @lane(@L_SB, [-<+>])
}

#define bit_xor {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )
  @lane(@L_SB, [-<+>])
}

#define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}

// MARK: -- Helpers
#define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
#define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)

#define set_bit_1(lane_start, lane_end) {
    lane_end
    @goto_zero_right_lane
    lane_start
    +
    lane_end
    @prevword
    @clear
    @prevword
    @goto_zero_left_lane
    lane_start
    @nextwords(2)
}

#define set_bit_0(lane_start, lane_end) {
    lane_end
    @goto_zero_right_lane
    @prevword
    @clear
    @prevword
    @goto_zero_left_lane
    lane_start
    @nextwords(2)
}

#define sb0a @set_bit_0(@lane_start(@L_SA), @lane_end(@L_SA))
#define sb1a @set_bit_1(@lane_start(@L_SA), @lane_end(@L_SA))

#define sb0b @set_bit_0(@lane_start(@L_SB), @lane_end(@L_SB))
#define sb1b @set_bit_1(@lane_start(@L_SB), @lane_end(@L_SB))

// TODO: Think if this is really necessary.
#define scratch_lane(n) {if(n, @lane_start(@L_SA), @lane_start(@L_SB))}
#define scratch_lane_end(n) {if(n, @lane_end(@L_SA), @lane_end(@L_SB))}

#define sA 1
#define sB 0

#define set_next_bit(lane, bit) {if(lane, {if(bit, @sb1a, @sb0a)}, {if(bit, @sb1b, @sb0b)})}

#define set_and_nextword(v) @set(v) @nextword

#define b2d_add_dec {
  @lane(#L_SB,
    @times(
      @lane_end(#L_SB)
      @set(1)
      @goto_zero_left_lane
      @lane(#L_SA, @inc(1))
      @nextword
      @goto_zero_right_lane
      @prevword
      @lane_start(#L_SB)
    )
  )
}

#define b2d_skip_bit @lane(@L_SB, @clear)

// Division layout is n, 0, d, 0, 0, 0, 0
// Result layout is >0, n, d-n%d, n%d, n/d
#define divmod [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)]

// Result will be stored in scratch lane 16 cells starting from current_word + 9
#define dec2bin(sl) {
  @prefill_fastlane(24)
  @scratch_lane(sl)
  [
  @nextwords(2)
  @set(2)
  @prevwords(2)
  @divmod
  @nextword @clear
  @nextword @clear
  @nextword
  +
  @switch(2, @default, @prevword, @nextword)
  @case(2, @set_next_bit(sl, 1), @prevword, @nextword)
  @case(1, @set_next_bit(sl, 0), @prevword, @nextword)
  @nextword
  @move_l_n(4)
  ]
  @scratch_lane_end(sl)
  @clear_fastlane(24)
}

#define b2d_setup {
  @prefill_fastlane(24)
  @nextwords(10)
  @scratch_lane(@sB)
  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))}
  @prevword
  @scratch_lane_end(@sB)
}

#define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)

// bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
#define bin2dec {
  @b2d_setup
  @scratch_lane(@sB)
  @while(
    @prev(1)
    @inc(1)
    @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA))
      @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA))
      @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA))
    @prevword
    @next(1)
  )
  @scratch_lane_end(@sB)
  @b2d_cleanup
}

// TODO: NEVER! NEVER CALL THIS ONE DIRECTLY WITHOUT
// CHECKING THAT B IS 0!
#define _cmp_unsigned_neq_lt {
  <
  @nextword
  @move_r_n(4)
  @prevwords(4)
  >[-<+>]<

  @move_r_n(3)
  // Careful here — this will never run if b is 0.
  [-[@nextword-[@prevword @prevword-@prevword]@prevword[-]@nextwords(2)+@nextword @prevwords(3)]@nextword @clear @nextwords(2)]
  @prevword @move_l_n(5)

  @prevword
  >
}

#define _cmp_unsigned_lt { // TODO: Replace with @lt
// Requires [0, 0, 0, b, a, 0, 0]
  @lane(#L_SA,

    // If one of them is zero, then the other one is zero too.
    // So we can just gtfo.
    // Let's copy b to scratch
    >
    [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_r_n(2)
    <
    @prevword

    [->-<]+>[<->[-]]< // What the fuck is this sorcery?
    +
    // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
    @switch(2, @default, >, <)
      @case(2, @nextword @clear < @clear > @prevword, >, <) // Both were 0, gtfo
      @case(1, @_cmp_unsigned_neq_lt, >, <) // They were not, compare
    @nextword

  )
}

// MARK: ------ Opcode Handlers ---------

#define ophandler(handler) @lane_end(#L_SB) handler @lane_start(#L_SB)

#define add  @ophandler(@two_registers_op(@alu_add))
#define sub  @ophandler(@two_registers_op(@alu_sub))
#define and  @ophandler(@two_registers_op(@alu_and))
#define or   @ophandler(@two_registers_op(@alu_or))
#define xor  @ophandler(@two_registers_op(@alu_xor))
#define sl   @ophandler(@two_registers_op(@alu_sl))
#define sr   @ophandler(@two_registers_op(@alu_sr))
#define slt  @ophandler(@two_registers_op(@alu_slt))
#define sltu @ophandler(@two_registers_op(@alu_sltu))

#define addi @ophandler(@one_register_op(@alu_add))
#define andi @ophandler(@one_register_op(@alu_and))
#define ori  @ophandler(@one_register_op(@alu_or))
#define xori @ophandler(@one_register_op(@alu_xor))
#define li   @ophandler(@no_register_imm1_op(@alu_or))
#define sli  @ophandler(@one_register_op(@alu_sl))
#define sri  @ophandler(@one_register_op(@alu_sr))

#define load @ophandler(@two_registers_op(@ins_load)) // MARK: TODO: SHOULD FUCKING COPY THE VALUE
#define stor @ophandler(@two_registers_op_no_set(@ins_stor))

#define jal  @ophandler(@no_register_imm2_op(@ins_jal))
#define jalr @ophandler(@two_registers_op_no_set(@ins_jal))

#define beq  @ophandler(@two_registers_branch_op(@ins_beq(#FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
#define bne  @ophandler(@two_registers_branch_op(@ins_beq(#TRUE)))
#define blt  @ophandler(@two_registers_branch_op(@ins_blt(#FALSE)))
#define bge  @ophandler(@two_registers_branch_op(@ins_blt(#TRUE)))

#define opcase(op, han) @case(op,  han, >, <)

#define program_start(w1, w2, w3, w4) {
  {repeat(@REG_ZONE_CW,
    @instr(@i1(#OP_NOP) @i1(0) @i1(0) @i1(0))
  )}

  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
}

#define cmd(w1, w2, w3, w4) {
  @instr(@i0(w1) @i0(w2) @i0(w3) @i0(w4))
}

#define program_end {
  @cmd(  #OP_HALT, #OP_NOP, #OP_NOP, #OP_NOP)
}

// MARK: ------------ MAIN ---------------
// Set START marker
@set(#STATE_SETUP)

// MARK: -- Set registers
@nextword
@nextword
#define REG_VALUES {0,0}
@lane(#L_REG,
  {for(v in #REG_VALUES, @set(v) @nextword)}
)

@goto_start_slow

@skip_mmapped

#define prg(data, code) data @goto_start_slow @nextword code
@PROGRAM

@prevword
@clear_to_zero_left_lane
@nextword
@set(#STATE_RUNNING)

// MARK: -- Main loop
@while(
  [->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
  >
  @switch(2, @default, >, <)
  @case(#STATE_RUNNING, <<@execute>>, >, <)
  @case(#STATE_HALT, @clear <<@clear>>, >, <)
  <
)

// MARK: ---- Executor
#define execute {
  @nextword

  @goto_ip_word #BRK_IF_DEBUG
  @lane(@L_CODE, @copy_to_A)
  @lane(@L_SA,
    @inc(1) // To properly work with switch statement

    // MARK: ------- Opcode Switch
    @switch(26, @default, >, <)

      @opcase(#OP_BRK,   $ )

      @opcase(#OP_BGE,   @bge)
      @opcase(#OP_BLT,   @blt)
      @opcase(#OP_BNE,   @bne)
      @opcase(#OP_BEQ,   @beq)

      @opcase(#OP_JALR,  @jalr)
      @opcase(#OP_JAL,   @jal)

      @opcase(#OP_STOR,  @stor)
      @opcase(#OP_LOAD,  @load)

      @opcase(#OP_SRI,   @sri)
      @opcase(#OP_SLI,   @sli)
      @opcase(#OP_LI,    @li)
      @opcase(#OP_XORI,  @xori)
      @opcase(#OP_ORI,   @ori)
      @opcase(#OP_ANDI,  @andi)
      @opcase(#OP_ADDI,  @addi)
      @opcase(#OP_SLTU,  @sltu)
      @opcase(#OP_SLT,   @slt)
      @opcase(#OP_SR,    @sr)
      @opcase(#OP_SL,    @sl)
      @opcase(#OP_XOR,   @xor)
      @opcase(#OP_OR,    @or)
      @opcase(#OP_AND,   @and)
      @opcase(#OP_SUB,   @sub)
      @opcase(#OP_ADD,   @add)
      @opcase(#OP_HALT,  @lane_end(#L_SB) @prevword @goto_start @set(#STATE_HALT) @goto_ip_word @lane_start(#L_SB))
  )

  @move_ip_next_command

  @goto_start
}
````

### 29. The CPU without a program

`git show f7edb480:src/cpu/template.ts`

Changes since 28 (`f7edb480`):

````diff
@@ -1,2 +1,4 @@
+export const CPU_HEADER = `//Pefectly Engineered Nonstandard Instruction Set v1.0
+
 // MARK: ------------- START -------------
 
@@ -6,90 +8,7 @@
 
 #define PROGRAM {
-@prg(
-  // Memory
-  @lane(#L_MEM,
-    {for(s in {'F','i','z','z',0,'B','u','z','z',0,'F','i','z','z','B','u','z','z',0,10,0,' ',0}, @set(s) @nextword)}
-  ),
-
-  // Program
-  @program_start(@OP_LI    , @R3 , 1   , 0)
-  @cmd(@OP_LI    , @R4 , 101 , 0)
-  @cmd(@OP_BEQ   , @R3 , @R4 , 35)
-  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
-  @cmd(@OP_LI    , @R6 , 15  , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 38)
-  @cmd(@OP_BEQ   , @R7 , @R0 , 11)
-  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
-  @cmd(@OP_LI    , @R6 , 3   , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 38)
-  @cmd(@OP_BEQ   , @R7 , @R0 , 10)
-  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
-  @cmd(@OP_LI    , @R6 , 5   , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 38)
-  @cmd(@OP_BEQ   , @R7 , @R0 , 9)
-  @cmd(@OP_JAL   , 0   , 0   , 51)
-  @cmd(@OP_JAL   , 0   , 0   , 26)
-  @cmd(@OP_LI    , @R8 , 12  , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 44)
-  @cmd(@OP_JAL   , 0   , 0   , 26)
-  @cmd(@OP_LI    , @R8 , 2   , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 44)
-  @cmd(@OP_JAL   , 0   , 0   , 26)
-  @cmd(@OP_LI    , @R8 , 7   , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 44)
-  @cmd(@OP_JAL   , 0   , 0   , 26)
-  @cmd(@OP_ADD   , @R5 , @R3 , @R0)
-  @cmd(@OP_LI    , @R6 , 10  , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 38)
-  @cmd(@OP_BEQ   , @R7 , @R0 , 4)
-  @cmd(@OP_LI    , @R8 , 23  , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 44)
-  @cmd(@OP_JAL   , 0   , 0   , 35)
-  @cmd(@OP_LI    , @R8 , 21  , 0)
-  @cmd(@OP_JAL   , 0   , 0   , 44)
-  @cmd(@OP_ADDI  , @R3 , @R3 , 1)
-  @cmd(@OP_JAL   , 0   , 0   , 1)
-  @cmd(@OP_HALT  , 0   , 0   , 0)
-  @cmd(@OP_ADD   , @R9 , @RA , @R0)
-  @cmd(@OP_ADD   , @R7 , @R5 , @R0)
-  @cmd(@OP_BLT   , @R7 , @R6 , 3)
-  @cmd(@OP_SUB   , @R7 , @R7 , @R6)
-  @cmd(@OP_JAL   , 0   , 0   , 40)
-  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
-  @cmd(@OP_ADD   , @R9 , @RA , @R0)
-  @cmd(@OP_LOAD  , @R10, @R0 , @R8)
-  @cmd(@OP_BEQ   , @R10, @R0 , 4)
-  @cmd(@OP_STOR  , @R10, @R0 , 0)
-  @cmd(@OP_ADDI  , @R8 , @R8 , 1)
-  @cmd(@OP_JAL   , 0   , 0   , 45)
-  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
-  @cmd(@OP_ADD   , @R9 , @RA , @R0)
-  @cmd(@OP_LI    , @R10, 100 , 0)
-  @cmd(@OP_BNE   , @R3 , @R10, 7)
-  @cmd(@OP_LI    , @R10, 49  , 0)
-  @cmd(@OP_STOR  , @R10, @R0 , 0)
-  @cmd(@OP_LI    , @R10, 48  , 0)
-  @cmd(@OP_STOR  , @R10, @R0 , 0)
-  @cmd(@OP_STOR  , @R10, @R0 , 0)
-  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
-  @cmd(@OP_LI    , @R10, 10  , 0)
-  @cmd(@OP_BLT   , @R3 , @R10, 13)
-  @cmd(@OP_ADD   , @R12, @R3 , @R0)
-  @cmd(@OP_LI    , @R13, 0   , 0)
-  @cmd(@OP_SLT   , @R11, @R12, @R10)
-  @cmd(@OP_BNE   , @R11, @R0 , 4)
-  @cmd(@OP_SUB   , @R12, @R12, @R10)
-  @cmd(@OP_ADDI  , @R13, @R13, 1)
-  @cmd(@OP_JAL   , 0   , 0   , 64)
-  @cmd(@OP_ADDI  , @R13, @R13, 48)
-  @cmd(@OP_STOR  , @R13, @R0 , 0)
-  @cmd(@OP_ADDI  , @R12, @R12, 48)
-  @cmd(@OP_STOR  , @R12, @R0 , 0)
-  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
-  @cmd(@OP_ADDI  , @R10, @R3 , 48)
-  @cmd(@OP_STOR  , @R10, @R0 , 0)
-  @cmd(@OP_JALR  , @R0 , @R0 , @R9)
-  @program_end
-)
+`
+
+export const CPU_FOOTER = `
 }
 
@@ -333,5 +252,5 @@
           @nextwords(2) @dec(1) @prevwords(2) // PC
       )
-
+      
       @nextword
       @goto_ip_word
@@ -818,5 +737,5 @@
   )
 
-
+  
 }
 
@@ -838,5 +757,5 @@
 // MARK: ---------- Instructions ---------
 
-#define _jump_to_bank_addr {
+#define _jump_to_bank_addr { 
   // MARK: START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
   // 1. Copy fastlane to PTR. Now fastlane can be freely changed
@@ -881,5 +800,5 @@
 
     // So now, @CMD_SIZE * PC + 1 times we need to :
-    @nextwords(2)
+    @nextwords(2) 
     @times( // @CMD_SIZE times
       // Copy PC to sA
@@ -918,5 +837,5 @@
 
   @fl({repeat(4, @set(1) @nextword)})
-  @prevword
+  @prevword 
   @fl(@clear) // We need 0 in the last fastlane pos
 }
@@ -1074,5 +993,5 @@
     @nextwords(2)
 
-
+    
     @lane(@L_SA,
       @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
@@ -1562,5 +1481,5 @@
 // MARK: ---- Executor
 #define execute {
-  @nextword
+  @nextword 
 
   @goto_ip_word #BRK_IF_DEBUG
@@ -1604,6 +1523,7 @@
   )
 
-  @move_ip_next_command
+  @move_ip_next_command 
 
   @goto_start
 }
+`
````

### 30. Room for MUL, DIV and MOD

`git show 7136f85c:src/cpu/template.ts`

Changes since 29 (`f7edb480`):

````diff
@@ -141,4 +141,12 @@
 #define OP_BRK  0x19
 
+#define OP_MUL  0x1A
+#define OP_DIV  0x1B
+#define OP_MOD  0x1C
+
+#define OP_MULI  0x1D
+#define OP_DIVI  0x1E
+#define OP_MODI  0x1F
+
 // MARK: ----- Register Constants
 #define REG_ZONE_W  20
@@ -1489,5 +1497,12 @@
 
     // MARK: ------- Opcode Switch
-    @switch(26, @default, >, <)
+    @switch(32, @default, >, <)
+      @opcase(#OP_MODI,   $ )
+      @opcase(#OP_DIVI,   $ ) 
+      @opcase(#OP_MULI,   $ )
+
+      @opcase(#OP_MOD,   $ )
+      @opcase(#OP_DIV,   $ )
+      @opcase(#OP_MUL,   $ )
 
       @opcase(#OP_BRK,   $ )
````

### 31. cpu.bfm stops here

`git show c2269480:src/experiments/cpu.bfm`

Changes since 28 (`f7edb480`):

````diff
@@ -3,4 +3,5 @@
 #define DEBUG 0
 
+
 #define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}
````

### 32. asm → obj → bfm → bf → run

`git show d24fee00:src/ripple-asm/src/cpu_header.bfm` · `git show d24fee00:src/ripple-asm/src/cpu_footer.bfm`

Changes since 30 (`7136f85c`):

````diff
@@ -1,3 +1,3 @@
-export const CPU_HEADER = `//Pefectly Engineered Nonstandard Instruction Set v1.0
+//Pefectly Engineered Nonstandard Instruction Set v1.0
 
 // MARK: ------------- START -------------
@@ -8,7 +8,5 @@
 
 #define PROGRAM {
-`
-
-export const CPU_FOOTER = `
+⋯⋯⋯⋯⋯⋯ the assembled program goes between the two files ⋯⋯⋯⋯⋯⋯
 }
 
@@ -16,15 +14,4 @@
 
 
-
-
-
-
-
-
-
-
-
-
-
 #define FALSE 0
 #define TRUE  1
@@ -141,12 +128,4 @@
 #define OP_BRK  0x19
 
-#define OP_MUL  0x1A
-#define OP_DIV  0x1B
-#define OP_MOD  0x1C
-
-#define OP_MULI  0x1D
-#define OP_DIVI  0x1E
-#define OP_MODI  0x1F
-
 // MARK: ----- Register Constants
 #define REG_ZONE_W  20
@@ -260,5 +239,5 @@
           @nextwords(2) @dec(1) @prevwords(2) // PC
       )
-      
+
       @nextword
       @goto_ip_word
@@ -745,5 +724,5 @@
   )
 
-  
+
 }
 
@@ -765,5 +744,5 @@
 // MARK: ---------- Instructions ---------
 
-#define _jump_to_bank_addr { 
+#define _jump_to_bank_addr {
   // MARK: START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
   // 1. Copy fastlane to PTR. Now fastlane can be freely changed
@@ -808,5 +787,5 @@
 
     // So now, @CMD_SIZE * PC + 1 times we need to :
-    @nextwords(2) 
+    @nextwords(2)
     @times( // @CMD_SIZE times
       // Copy PC to sA
@@ -845,5 +824,5 @@
 
   @fl({repeat(4, @set(1) @nextword)})
-  @prevword 
+  @prevword
   @fl(@clear) // We need 0 in the last fastlane pos
 }
@@ -1001,5 +980,5 @@
     @nextwords(2)
 
-    
+
     @lane(@L_SA,
       @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
@@ -1489,5 +1468,5 @@
 // MARK: ---- Executor
 #define execute {
-  @nextword 
+  @nextword
 
   @goto_ip_word #BRK_IF_DEBUG
@@ -1497,12 +1476,5 @@
 
     // MARK: ------- Opcode Switch
-    @switch(32, @default, >, <)
-      @opcase(#OP_MODI,   $ )
-      @opcase(#OP_DIVI,   $ ) 
-      @opcase(#OP_MULI,   $ )
-
-      @opcase(#OP_MOD,   $ )
-      @opcase(#OP_DIV,   $ )
-      @opcase(#OP_MUL,   $ )
+    @switch(26, @default, >, <)
 
       @opcase(#OP_BRK,   $ )
@@ -1538,7 +1510,6 @@
   )
 
-  @move_ip_next_command 
+  @move_ip_next_command
 
   @goto_start
 }
-`
````

### 33. Pointers find a mistake

`git show 0ac4afb8:src/ripple-asm/src/cpu_header.bfm` · `git show 0ac4afb8:src/ripple-asm/src/cpu_footer.bfm`

Changes since 32 (`d24fee00`):

````diff
@@ -14,4 +14,15 @@
 
 
+
+
+
+
+
+
+
+
+
+
+
 #define FALSE 0
 #define TRUE  1
@@ -128,4 +139,12 @@
 #define OP_BRK  0x19
 
+#define OP_MUL  0x1A
+#define OP_DIV  0x1B
+#define OP_MOD  0x1C
+
+#define OP_MULI  0x1D
+#define OP_DIVI  0x1E
+#define OP_MODI  0x1F
+
 // MARK: ----- Register Constants
 #define REG_ZONE_W  20
@@ -1018,4 +1037,5 @@
     @set(@BANK_SIZE)
   )
+
   @lane(@L_SA,
     @times(
@@ -1045,4 +1065,6 @@
       @lane(@L_PTR, @goto_zero_right_lane @inc(1))
 
+      @goto_ptr_start @nextword
+
       @nextword @goto_ip_word
       offs_from_ip
@@ -1086,4 +1108,5 @@
   @nextword
 
+
   @mem_ptr_fill_banks(@prevwords(2))
 
@@ -1098,4 +1121,5 @@
   @goto_ptr_end
     @lane(@L_RAM, @clear)
+  @prevword
   @goto_ptr_start
   @nextword
@@ -1476,5 +1500,12 @@
 
     // MARK: ------- Opcode Switch
-    @switch(26, @default, >, <)
+    @switch(32, @default, >, <)
+      @opcase(#OP_MODI,   $ )
+      @opcase(#OP_DIVI,   $ )
+      @opcase(#OP_MULI,   $ )
+
+      @opcase(#OP_MOD,   $ )
+      @opcase(#OP_DIV,   $ )
+      @opcase(#OP_MUL,   $ )
 
       @opcase(#OP_BRK,   $ )
````

### 34. SLTU, first attempt

`git show f64d688a:src/ripple-asm/src/cpu_header.bfm` · `git show f64d688a:src/ripple-asm/src/cpu_footer.bfm`

Changes since 33 (`0ac4afb8`):

````diff
@@ -747,14 +747,12 @@
 
 #define alu_sltu {
+
   @lane(@L_SA,
     @prevwords(2)
-    @move_r_n(2)
-    @prevwords(3)
-    @move_to(@nextwords(3) >, < @prevwords(3)) <
+    @lt
+    @prevword @clear @nextword
+    @move_to(@nextwords(2) >, < @prevwords(2)) <
   )
 
-  @_cmp_unsigned_lt
-
-  @lane(@L_SA, [->+<])
 }
````

### 35. DIV and MOD

`git show bcb01fab:src/ripple-asm/src/cpu_header.bfm` · `git show bcb01fab:src/ripple-asm/src/cpu_footer.bfm`

Changes since 34 (`f64d688a`):

````diff
@@ -3,5 +3,5 @@
 // MARK: ------------- START -------------
 
-#define DEBUG 0
+#define DEBUG 1
 
 #define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}
@@ -547,4 +547,33 @@
 }
 
+#define alu_mod {
+  @prevword @prevword @prevword
+  @lane(@L_SA,
+
+    @move_r_n(3) @prevwords(2)
+    @divmod
+    @nextword @clear
+    @nextword @clear
+    @nextword
+    @nextword @clear
+    @prevword
+    @move_to(@prevword >, < @nextword) <
+  )
+}
+
+#define alu_div {
+  @prevword @prevword @prevword
+  @lane(@L_SA,
+
+    @move_r_n(3) @prevwords(2)
+    @divmod
+    @nextword @clear
+    @nextword @clear
+    @nextword @clear // mod here
+    @nextword
+    @move_to(@prevwords(2) >, < @nextwords(2)) <
+  )
+}
+
 #define _alu_bin(binop) {
   @prevwords(3)
@@ -747,12 +776,14 @@
 
 #define alu_sltu {
-
   @lane(@L_SA,
     @prevwords(2)
-    @lt
-    @prevword @clear @nextword
-    @move_to(@nextwords(2) >, < @prevwords(2)) <
+    @move_r_n(2)
+    @prevwords(3)
+    @move_to(@nextwords(3) >, < @prevwords(3)) <
   )
 
+  @_cmp_unsigned_lt
+
+  @lane(@L_SA, [->+<])
 }
 
@@ -1035,5 +1066,4 @@
     @set(@BANK_SIZE)
   )
-
   @lane(@L_SA,
     @times(
@@ -1064,5 +1094,4 @@
 
       @goto_ptr_start @nextword
-
       @nextword @goto_ip_word
       offs_from_ip
@@ -1106,5 +1135,4 @@
   @nextword
 
-
   @mem_ptr_fill_banks(@prevwords(2))
 
@@ -1119,4 +1147,5 @@
   @goto_ptr_end
     @lane(@L_RAM, @clear)
+
   @prevword
   @goto_ptr_start
@@ -1409,4 +1438,6 @@
 #define add  @ophandler(@two_registers_op(@alu_add))
 #define sub  @ophandler(@two_registers_op(@alu_sub))
+#define mod  @ophandler(@two_registers_op(@alu_mod))
+#define div  @ophandler(@two_registers_op(@alu_div))
 #define and  @ophandler(@two_registers_op(@alu_and))
 #define or   @ophandler(@two_registers_op(@alu_or))
@@ -1418,4 +1449,6 @@
 
 #define addi @ophandler(@one_register_op(@alu_add))
+#define modi  @ophandler(@two_registers_op(@alu_mod))
+#define divi  @ophandler(@two_registers_op(@alu_div))
 #define andi @ophandler(@one_register_op(@alu_and))
 #define ori  @ophandler(@one_register_op(@alu_or))
@@ -1499,10 +1532,10 @@
     // MARK: ------- Opcode Switch
     @switch(32, @default, >, <)
-      @opcase(#OP_MODI,   $ )
-      @opcase(#OP_DIVI,   $ )
+      @opcase(#OP_MODI,   @modi )
+      @opcase(#OP_DIVI,   @divi )
       @opcase(#OP_MULI,   $ )
 
-      @opcase(#OP_MOD,   $ )
-      @opcase(#OP_DIV,   $ )
+      @opcase(#OP_MOD,   @mod )
+      @opcase(#OP_DIV,   @div )
       @opcase(#OP_MUL,   $ )
````

### 36. SLTU, done

`git show 9e90891d:src/ripple-asm/src/cpu_header.bfm` · `git show 9e90891d:src/ripple-asm/src/cpu_footer.bfm`

Changes since 35 (`bcb01fab`):

````diff
@@ -9,4 +9,5 @@
 #define PROGRAM {
 ⋯⋯⋯⋯⋯⋯ the assembled program goes between the two files ⋯⋯⋯⋯⋯⋯
+
 }
 
@@ -458,5 +459,7 @@
   ]
 
-  < @prevword @prevword
+  @prevword @clear @prevword < @prevword @clear @nextword
+
+
 }
 
@@ -777,11 +780,11 @@
 #define alu_sltu {
   @lane(@L_SA,
-    @prevwords(2)
-    @move_r_n(2)
-    @prevwords(3)
-    @move_to(@nextwords(3) >, < @prevwords(3)) <
-  )
+    // // [0, y, >x, [0, 1]]
+    @prevword > @set(1) < @prevword
 
-  @_cmp_unsigned_lt
+    @lt
+
+    @move_to(@nextwords(2) >, < @prevwords(2)) <
+  )
 
   @lane(@L_SA, [->+<])
@@ -959,4 +962,5 @@
   @lane(@L_SA,
     cmp
+    $
     {if(should_inverse, @not(>, <), @nop)}
   )
````

### 37. The breakpoint goes

`git show 3e4c4547:src/ripple-asm/src/cpu_header.bfm` · `git show 3e4c4547:src/ripple-asm/src/cpu_footer.bfm`

Changes since 36 (`9e90891d`):

````diff
@@ -962,5 +962,4 @@
   @lane(@L_SA,
     cmp
-    $
     {if(should_inverse, @not(>, <), @nop)}
   )
````

### 38. MUL, and a much shorter SLT

`git show b8616a06:src/ripple-asm/src/cpu_header.bfm` · `git show b8616a06:src/ripple-asm/src/cpu_footer.bfm`

Changes since 37 (`3e4c4547`):

````diff
@@ -579,4 +579,21 @@
 }
 
+
+#define alu_mul {
+  @prevword @prevword
+  @lane(@L_SA,
+   [>+<-]
+   >
+   [
+     @prevword < [@nextword+@prevword > + < -]>[<+>-]
+     @nextword -
+   ]
+
+   < @prevword @clear @nextword
+
+   @move_to(@nextwords(2) >, < @prevwords(2))  <
+  )
+}
+
 #define _alu_bin(binop) {
   @prevwords(3)
@@ -692,88 +709,24 @@
 }
 
-#define _alu_slt_different_sign {
-  // If the sign is different, then we just move rs's sign to the result cell
-  @lane(@L_SA,
-    @prevword
-
-    @move_to(@prevwords(8) >, < @nextwords(8))
-    <
-    @nextwords(8)
-  )
-}
-
-#define _alu_slt_same_sign {
-  @lane(@L_SA,
-    @nextwords(2)
-    // Clean the old binary representations
-    {repeat(16, @clear @nextword)}
-    >
-    {repeat(16, @clear @prevword)}
-    <
-    @prevwords(2)
-
-    @prevwords(10)
-
-    @move_r
-    @prevword >
-    @move_r <
-  )
-
-  @_cmp_unsigned_lt
-
-  @lane(@L_SA, [->+<])
-
-  @nextwords(8)
-}
-
 #define alu_slt {
-  @prevwords(2)
-  @lane_start(@L_SA) // MARK: Bad Pavlo, starts at sA, ends at sB
-  [-@nextword+@nextword+@prevwords(2)]@nextwords(2)
-
-  @prevwords(3)
-  [->+<]>
-  [-@nextwords(2)+@nextword+@prevwords(3)]@nextwords(3)
-  @lane_end(@L_SB)
-
-  @dec2bin(@sA)
-  @dec2bin(@sB)
-
-  @nextwords(10)
-  @lane_start(@L_SA)
-
-  [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
-  >
-  [-@prevword+@prevword+@prevword+@nextwords(3)] @prevwords(3) @move_to(@nextwords(3), @prevwords(3))
-  <
+  // Unsigned comparison is the same as signed minus bias
 
   @prevwords(1)
 
-  [->+<]
-  >+
-
-  @switch(3, @default, @lane_end(@L_SB), @lane_start(@L_SB))
-  @case(3, @_alu_slt_same_sign, @lane_end(@L_SB), @lane_start(@L_SB))
-  @case(2, @_alu_slt_different_sign, @lane_end(@L_SB), @lane_start(@L_SB)) // When signs are different, the one with 0 is bigger. We can just copy the sign of the second operand
-  @case(1, @_alu_slt_same_sign, @lane_end(@L_SB), @lane_start(@L_SB))
-
-  @prevwords(8)
-  @lane_end(@L_SB)
-
-  // Cleanup
-  @prevword
-  @lane(@L_SA, @clear > @clear <)
-  @nextword
-
   @lane(@L_SA,
-    @nextwords(8)
-    {repeat(18, @clear @nextword)}
+    @set(0x8000)
     >
-    {repeat(18, @clear @prevword)}
+    @set(0x8000)
+
+    [-<@prevword-@nextword>]
     <
-    @prevwords(8)
-  )
+    [-@prevwords(2)-@nextwords(2)]
+
+    @prevword
 
+    @lt
 
+    @move_to(@nextwords(2) >, < @prevwords(2)) <
+  )
 }
 
@@ -1442,4 +1395,5 @@
 #define sub  @ophandler(@two_registers_op(@alu_sub))
 #define mod  @ophandler(@two_registers_op(@alu_mod))
+#define mul  @ophandler(@two_registers_op(@alu_mul))
 #define div  @ophandler(@two_registers_op(@alu_div))
 #define and  @ophandler(@two_registers_op(@alu_and))
@@ -1452,6 +1406,7 @@
 
 #define addi @ophandler(@one_register_op(@alu_add))
-#define modi  @ophandler(@two_registers_op(@alu_mod))
-#define divi  @ophandler(@two_registers_op(@alu_div))
+#define modi  @ophandler(@one_register_op(@alu_mod))
+#define divi  @ophandler(@one_register_op(@alu_div))
+#define muli  @ophandler(@one_register_op(@alu_mul))
 #define andi @ophandler(@one_register_op(@alu_and))
 #define ori  @ophandler(@one_register_op(@alu_or))
@@ -1537,9 +1492,9 @@
       @opcase(#OP_MODI,   @modi )
       @opcase(#OP_DIVI,   @divi )
-      @opcase(#OP_MULI,   $ )
+      @opcase(#OP_MULI,   @muli )
 
       @opcase(#OP_MOD,   @mod )
       @opcase(#OP_DIV,   @div )
-      @opcase(#OP_MUL,   $ )
+      @opcase(#OP_MUL,   @mul )
 
       @opcase(#OP_BRK,   $ )
````

Complete:

````brainfuck
//Pefectly Engineered Nonstandard Instruction Set v1.0

// MARK: ------------- START -------------

#define DEBUG 1

#define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}

#define PROGRAM {
⋯⋯⋯⋯⋯⋯ the assembled program goes between the two files ⋯⋯⋯⋯⋯⋯

}

// MARK: ----------- CODE END ----------













#define FALSE 0
#define TRUE  1

#define ENDL 0xA

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}
#define nop +-
#define print .

#define set_int_max @clear -


// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, clear then execute
#define if [ @clear
#define endif ]

// While current cell is non-zero
#define while(code) [code]
#define times(code) [- code]

// Basic loop n times

#define default [@clear]
#define switch(n_branches, default, flag, x) flag @clear+ x {repeat(n_branches, [-)} default
#define case(n, code, flag, x) flag [@clear code] x ]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) [$]
#define halt @break

// MARK: ----- Lane Constants

#define STATE_SETUP   3
#define STATE_RUNNING 2
#define STATE_HALT    1

#define BANK_SIZE 16 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
#define CMD_SIZE 4

#define LANES_COUNT 8

#define L_START 0

#define L_REG 1

#define L_POINTER 2

#define L_CODE 3
#define L_RAM 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// Shorter aliases
#define L_SA @L_SCRATCH_A
#define L_SB @L_SCRATCH_B
#define L_PTR @L_POINTER
#define L_MEM @L_RAM

// FASTLANE is always the last lane, marking the range between start and instruction pointer

// MARK: ----- Opcode Constants
#define cmd_halt @halt

#define T_OP  0
#define T_VAL 1

#define OP_HALT 0
#define OP_NOP  0 // TODO: Make some real code

#define OP_ADD  0x1
#define OP_SUB  0x2
#define OP_AND  0x3
#define OP_OR   0x4
#define OP_XOR  0x5
#define OP_SL   0x6 // Bit Shift Left
#define OP_SR   0x7 // Bit Shift Right
#define OP_SLT  0x8 // Set Less Than signed
#define OP_SLTU 0x9 // Set Less Than unsigned

#define OP_ADDI 0xA
#define OP_ANDI 0xB
#define OP_ORI  0xC
#define OP_XORI 0xD
#define OP_LI   0xE
#define OP_SLI  0xF
#define OP_SRI  0x10

#define OP_LOAD 0x11

#define OP_STOR 0x12

#define OP_JAL  0x13
#define OP_JALR 0x14

#define OP_BEQ  0x15
#define OP_BNE  0x16
#define OP_BLT  0x17
#define OP_BGE  0x18

#define OP_BRK  0x19

#define OP_MUL  0x1A
#define OP_DIV  0x1B
#define OP_MOD  0x1C

#define OP_MULI  0x1D
#define OP_DIVI  0x1E
#define OP_MODI  0x1F

// MARK: ----- Register Constants
#define REG_ZONE_W  20
#define REG_ZONE_CW 5

#define R0   0

#define PC   1
#define PCB  2

#define RA   3 // R1
#define RAB  4 // R2

#define R3   5
#define R4   6
#define R5   7
#define R6   8
#define R7   9
#define R8   10
#define R9   11
#define R10  12
#define R11  13
#define R12  14
#define R13  15
#define R14  16
#define R15  17

// MARK: -- Memory mapping
#define OUT      0x00
#define OUT_FLAG 0x01

// MARK: -- Lane Operations

#define nextword @next(#LANES_COUNT)
#define prevword @prev(#LANES_COUNT)
#define lane_start(n) @next(n)
#define lane_end(n) {repeat(n, <)}

#define nextwords(n) {repeat(n, @nextword)}
#define prevwords(n) {repeat(n, @prevword)}

#define lane_reg @lane_start(@L_REG)
#define lane_reg_end @lane_end(@L_REG)

#define lane(lane, code) @lane_start(lane) code @lane_end(lane)

#define fastlane @nextword <
#define fastlane_end > @prevword

#define fl(code) @fastlane code @fastlane_end

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define clear_to_zero_left_lane [-@left(@LANES_COUNT)]

// MARK: -- Movement Helpers

#define set_lane(lane, v) @lane(lane, @set(v))

#define instr(instrs) @nextwords(3) instrs @nextwords(5)

#define _instr(value, ftl) + @lane(@L_CODE, @set(value)) @fl(@set(ftl)) @prevword
#define i1(value) @_instr(value, 1)
#define i0(value) @_instr(value, 0)

#define move_to(dest, source) [-dest+source]dest

#define move_l @move_to(@prevword, @nextword)
#define move_r @move_to(@nextword, @prevword)

#define move_l_n(n) @move_to(@prevwords(n), @nextwords(n))
#define move_r_n(n) @move_to(@nextwords(n), @prevwords(n))

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fl(@goto_zero_left_lane)

// To make sure it always works: go to start, and then go to IP from the left
#define goto_ip_word @goto_start @nextword @fl(@goto_zero_right_lane)
#define goto_ip_left @fl(@goto_nonzero_left_lane @nextword)

// MARK: -- IP movement and prg flow

#define skip_mmapped @lane(#L_MEM, @nextwords(2))

#define set_noinc_pc_flag {
  @prevword
  @goto_start
  @lane(@L_SA, @set(1))
  @nextword
  @goto_ip_word
}

// Requires to be on IP
#define move_ip_next_command {
  @prevword
  @goto_start
  @lane(@L_SA,
    @if
      @lane_end(@L_SA)
      @lane(@L_REG,
          @nextwords(2) @dec(1) @prevwords(2) // PC
      )

      @nextword
      @goto_ip_word
      @fl(@prevword
        - @prevword
        - @prevword
        - @prevword
        - @prevword
      )
      @goto_start
      @lane_start(@L_SA)
    @endif
  )

  @nextword
  @goto_ip_word

  @fl( {repeat(@CMD_SIZE, +@nextword)} ) @prevword
  @goto_PC @inc(1) @lane_end(@L_REG)
  // TODO: IF INCREMENT WRAPPED PC, NEED TO INC PCB!!!
  @goto_ip_word
  @prevword

}

// MARK: -- PTR ops

#define goto_ptr_start @lane(@L_POINTER, @goto_zero_left_lane)
#define goto_ptr_end @lane(@L_POINTER, @goto_zero_right_lane)

#define ptr_cleanup {
  @lane(@L_POINTER,
    @goto_zero_right_lane
    @prevword
    [-@prevword]
  )
}

// MARK: -- Registers Movement
// TODO: Make these conform to "all goto ops go to word n lane L_START"
#define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)} @nextword
#define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)} @nextword

#define _inc_and_copy_pc_ra {
   >+<
   @_copy_pc_ra
   >-<
}

#define _copy_pc_ra {
  @copy_reg_to_A_via_B

  @nextwords(2)
  @lane(@L_REG, @clear)
  @prevwords(2)

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(2)
      @lane_reg
      +
      @lane_reg_end
      @prevwords(2)
      @lane_start(@L_SA)
    )
  )
}

// MARK: -- Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<

#define copy_value_to_A @lane(@L_CODE, @copy_to_A)
#define copy_value_to_B @lane(@L_CODE, @copy_to_B)

#define copy_reg_to_A_via_B @lane(@L_REG, [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<<)

// MARK: -- Registers fetch
#define mark_register(offs) {
  @lane(@L_SA, // MARK: do lane times
    @times(
      @lane_end(@L_SA)
      @goto_start

      @nextword

      @lane(@L_PTR, [@nextword]+)

      @goto_start
      @nextword

      @goto_ip_word
      offs
      @lane_start(@L_SA)
    )
  )
}

#define goto_marked_register {
  @goto_start
  @nextword
  @goto_ptr_end
}

#define move_register_to_ip_sA(offs) {
  @lane(@L_REG,
    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
  )

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start
      @nextword
      @goto_ip_word

      offs
      @lane(@L_SA, +)
      @lane(@L_SB, @goto_nonzero_left_lane)
      @lane_start(@L_SA)
    )
  )
}


#define fetch_from_register(offs_from_ip) {
    offs_from_ip
    @copy_value_to_A
    @mark_register(offs_from_ip)
    @goto_marked_register
    @move_register_to_ip_sA(offs_from_ip)
    @fetch_register_cleanup
}

#define fetch_register_cleanup {
    @lane(@L_SB, @clear)
    @goto_start
    @nextword
    @ptr_cleanup
    @nextword
    @goto_ip_word
}

#define clear_and_mark_destination_register {
    @prevword
    @copy_value_to_A
    @mark_register(@prevword)
    @goto_marked_register
    @lane(@L_REG, @clear)
    @goto_ip_word
}

#define move_result_to_destination_register {
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_marked_register
      @lane(@L_REG, +)
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )
}

#define reset_register_mark {
    @prevword

    @goto_start
    @nextword

    @ptr_cleanup
    @nextword
    @goto_ip_word
}

// MARK: -- math and logic

#define eq(tox, toy) [-toy-tox]+toy[tox-toy[-]] tox
#define not(totemp, tox) - [totemp-tox-] totemp[tox+totemp-] tox
#define neq(tox, toy) @eq(tox, toy) @not(tox, toy)

// Ok. This abomination works ONLY in sA, required layout words: [0, y, >x, [0, 1]]
#define lt {
  @nextword > + < @prevword
  +@prevword+@nextword

  [-@prevword-[@prevword]@nextword @nextword]

  >[-
       // BLOCK (a>=b)
      < @prevword @set(0) @nextword >
  ]

  @nextword[-
       // BLOCK(a<b)
    < @prevwords(2) - @nextword @set(1) @nextwords(2) >
  ]

  @prevword @clear @prevword < @prevword @clear @nextword


}

// MARK: -- simple_register_op

#define two_registers_op(op) {
    @fetch_from_register(@prevword @prevword)
    @fetch_from_register(@prevword @prevword @prevword)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define two_registers_op_no_set(op) {
    @fetch_from_register(@prevword @prevword)
    @fetch_from_register(@prevword @prevword @prevword)
    op
}

#define two_registers_branch_op(op) {
  @fetch_from_register(@prevword)
  @fetch_from_register(@prevword @prevword)
  op
}

#define one_register_op(op) {
    @fetch_from_register(@prevwords(2))
    // Load immediate
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define no_register_imm1_op(op) {
    // Load immediate
    @prevwords(2)
    @copy_value_to_A
    @nextwords(2)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define no_register_imm2_op(op) {
    // Load immediate
    @prevwords(2)
    @copy_value_to_A
    @nextwords(2)
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
}

// MARK: ------------ ALU ops ------------
// Result is stored in sB of the IP word

#define alu_add {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [-@nextword+@prevword]
    @nextword
    @move_to(@nextword @nextword >, < @prevword @prevword)
    <
  )
}

#define alu_sub {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [@nextword-@prevword>+<-]
    >[<+>-]<
    @clear
    @nextword
    @move_r
    @nextword
    @clear
    @prevword
    @move_r
    [->+<]
  )
}

#define alu_mod {
  @prevword @prevword @prevword
  @lane(@L_SA,

    @move_r_n(3) @prevwords(2)
    @divmod
    @nextword @clear
    @nextword @clear
    @nextword
    @nextword @clear
    @prevword
    @move_to(@prevword >, < @nextword) <
  )
}

#define alu_div {
  @prevword @prevword @prevword
  @lane(@L_SA,

    @move_r_n(3) @prevwords(2)
    @divmod
    @nextword @clear
    @nextword @clear
    @nextword @clear // mod here
    @nextword
    @move_to(@prevwords(2) >, < @nextwords(2)) <
  )
}


#define alu_mul {
  @prevword @prevword
  @lane(@L_SA,
   [>+<-]
   >
   [
     @prevword < [@nextword+@prevword > + < -]>[<+>-]
     @nextword -
   ]

   < @prevword @clear @nextword

   @move_to(@nextwords(2) >, < @prevwords(2))  <
  )
}

#define _alu_bin(binop) {
  @prevwords(3)
  @lane(@L_SA,
    @move_to(@nextwords(3), @prevwords(3))
    @prevwords(2)
    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )
  @dec2bin(@sA)
  @dec2bin(@sB)
  @nextwords(9)
  @prefill_fastlane(15)
  @nextword
  @goto_zero_right_lane
  @set(1)
  [
    binop
    @prevword
  ]
  @prevwords(9)
  @bin2dec
  @lane(@L_SA, [->+<])
}

#define alu_and @_alu_bin(@bit_and)
#define alu_or @_alu_bin(@bit_or)
#define alu_xor @_alu_bin(@bit_xor)

#define setup_alu_shift {
  @lane(@L_SA,
    @prevwords(2)
    @move_to(@nextwords(2),  @prevwords(2))
  )
  @dec2bin(@sA)
  @prevwords(3)
  @lane(@L_SA,
    @move_to(@nextwords(3), @prevwords(3))
  )
}

#define alu_sl {
  @setup_alu_shift

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(9)
      @prefill_fastlane(16) // Yes, 16 to capture the LSB

      @nextword
      @times(

        @lane(@L_SA,
          @move_l
          @nextword
        )

        @nextword
      )

      @goto_ip_left
      @lane_start(@L_SA)
    )
  )

  @lane(@L_SA,
    @nextwords(9)
    @clear
    @prevwords(9)
  )

  @bin2dec

  @lane(@L_SA, [->+<]) // MARK: Candidate for extract
}

#define alu_sr {
  @setup_alu_shift

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(9)
      @prefill_fastlane(16) // Yes, 16 to capture the LSB
      @nextword
      @goto_zero_right_lane

      @prevword

      @times(
        @lane(@L_SA,
          @move_r
          @prevword
        )

        @prevword
      )

      @goto_ip_left
      @lane_start(@L_SA)
    )
  )

  @lane(@L_SA,
    @nextwords(26)
    @clear
    @prevwords(26)
  )

  @bin2dec

  @lane(@L_SA, [->+<])
}

#define alu_slt {
  // Unsigned comparison is the same as signed minus bias

  @prevwords(1)

  @lane(@L_SA,
    @set(0x8000)
    >
    @set(0x8000)

    [-<@prevword-@nextword>]
    <
    [-@prevwords(2)-@nextwords(2)]

    @prevword

    @lt

    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )
}

#define alu_sltu {
  @lane(@L_SA,
    // // [0, y, >x, [0, 1]]
    @prevword > @set(1) < @prevword

    @lt

    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )

  @lane(@L_SA, [->+<])
}

// MARK: ---------- ALU ops end ----------

// MARK: ---------- Instructions ---------

#define _jump_to_bank_addr {
  // MARK: START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
  @prevword
  @fl(
    [
      @fastlane_end
      @lane(@L_PTR, +)
      @fastlane
      @prevword
    ]
  )

  @nextword
  @goto_ptr_end

  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
  @prevword
  @fl([-@prevword])

  @fl(@prefill_fastlane(@REG_ZONE_W))

  @nextword
  @goto_ptr_end

  @prevword
  @lane(@L_SA, @set(@BANK_SIZE))
  @lane(@L_SB, @set(@CMD_SIZE))

  @prevword
  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
    @nextword @clear < @clear > @prevword // MARK: Now let's just clear the fuck out
  )

  @prevword

  @lane(@L_SB,
    @nextwords(2)
      @set(@CMD_SIZE)
    @prevwords(2)

    // So now, @CMD_SIZE * PC + 1 times we need to :
    @nextwords(2)
    @times( // @CMD_SIZE times
      // Copy PC to sA
      @prevwords(2)
      [-<+@nextword+@prevword>]
       <@nextword
      [->@prevword+@nextword<]
      @prevword>

      @times( // PC times
        @lane_end(@L_SB)
        @goto_ptr_start

        @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)

        @nextword
        @goto_ptr_end
        @prevwords(3)
        @lane_start(@L_SB)
      )

      <[->+<]>
      @nextwords(2)
    )

    @prevwords(2)
    @clear
    @nextwords(2)
  )

  @goto_ptr_start
  @nextword
  @ptr_cleanup
  @nextword
  @goto_ip_word

  @fl({repeat(4, @set(1) @nextword)})
  @prevword
  @fl(@clear) // We need 0 in the last fastlane pos
}

#define ins_jal {
  @prevword
  @goto_PC
  @lane_reg_end

  // Copy PC to RA // Here is the bug! We need to put +1 here!

  @_inc_and_copy_pc_ra


  @nextword

  @_copy_pc_ra

  @goto_ip_word
  @prevwords(2)
  @lane(@L_SA, // First op param is BANK
    [->+@nextwords(2)+@prevwords(2)<]@nextwords(2)
  )

  // MARK: Candidate for "set pcb"
  @prevword
  @goto_start
  @goto_PCB @clear
  @lane_reg_end
  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @goto_PCB
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  @prevwords(3)
  @lane(@L_SA, // Second op param is ADDR
    [->+@nextwords(3)+@prevwords(3)<]@nextwords(3)
  )

  // MARK: Candidate for "set pc"
  @prevword
  @goto_start
  @nextword

  @goto_PC @clear
  @lane_reg_end

  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @nextword @goto_PC
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  // Now bank and addr are in word[-2] and word[-3]

  @set_noinc_pc_flag

  @_jump_to_bank_addr


}

#define ins_beq(should_inverse) @ins_branch(@eq(@nextword, @prevword), should_inverse)
#define ins_blt(should_inverse) @ins_branch(@lt, should_inverse)

#define ins_branch(cmp, should_inverse) {
  @prevword

  @lane(@L_SA,
    cmp
    {if(should_inverse, @not(>, <), @nop)}
  )
  @lane_start(@L_SA)

  // Early exit
  // Copy comparison result to here[-2]
  [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))

  @eq(<, >)  // if zero
  @if
    @lane_end(@L_SA)
    @nextword
  @endif

  @prevword [-@nextword+@prevword] @nextword

  @if
    @lane_end(@L_SA)

    // Copy from PCB to word[-1][sA], extract and reuse for other branch commands
    @goto_PCB
    @lane_reg_end
    @copy_reg_to_A_via_B

    @lane(@L_SA,
      @times(
        @lane_end(@L_SA)
        @goto_ip_word
        @prevword
        @lane(@L_SA, +)
        @goto_PCB
        @lane_reg_end
        @lane_start(@L_SA)
      )
    )
    @goto_ip_word // word[-1][sA] LOADED from PCB

    // move it to word[-2]
    @prevword

    @lane(@L_SA,
      @move_to(@prevword >, < @nextword) <
    )

    @nextwords(2)

    @prevword
    @goto_PC
    @lane_reg_end
    @copy_reg_to_A_via_B

    @lane(@L_SA,
      @times(
        @lane_end(@L_SA)
        @goto_ip_word
        @prevword
        @lane(@L_SA, +)
        @goto_PC
        @lane_reg_end
        @lane_start(@L_SA)
      )
    )
    @goto_ip_word

    @prevwords(3)
    @copy_value_to_B

    @nextwords(2)


    @lane(@L_SA,
      @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
    )

    // Now we need to copy new calculated addr to PC
    @lane(@L_SB,
      [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))
    )

    @goto_PC @clear @lane_reg_end
    @goto_ip_word
    @prevwords(4)

    @lane(@L_SB,
      @times(
        @lane_end(@L_SB)
        @goto_PC + @lane_reg_end
        @goto_ip_word
        @prevwords(4)
        @lane_start(@L_SB)
      )
    )
    @nextwords(4)
    // Copied. Safe to jump!

    // MARK: HERE!!!
    @set_noinc_pc_flag

    @_jump_to_bank_addr // ?

  @endif
}

#define mem_ptr_fill_banks(offs_from_ip) {
  @lane(@L_SB,
    @set(@BANK_SIZE)
  )
  @lane(@L_SA,
    @times(
      >
      @times(
        @lane_end(@L_SB)
        @goto_start
        @lane(@L_PTR, @goto_zero_right_lane @inc(1))

        @goto_ptr_start @nextword
        @nextword @goto_ip_word
        offs_from_ip
        @lane_start(@L_SB)
      )
      <
    )
  )
  @lane(@L_SB, @clear)
}

#define mem_ptr_fill(offs_from_ip) {
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start

      @lane(@L_PTR, @goto_zero_right_lane @inc(1))

      @goto_ptr_start @nextword
      @nextword @goto_ip_word
      offs_from_ip
      @lane_start(@L_SA)
    )
  )
}

#define ins_stor {
  @fetch_from_register(@prevword)

  @prevwords(2)

  // Before all this shit we want to possibly mo mmapped shit
  // If we are writing to @OUT, then we want to twinkle twinkle

  @lane(@L_SA,
    // copy via sB prevword
    [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
  )

  // if @L_SB is not zero, then poop
  // if zero, then check addr

  // memory mapped io subroutine
  @prevword
    @lane(@L_SA,
      [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
    )

    @lane(@L_SB,
      @eq(@nextword, @prevword)
      [-@prevword+@prevword+@nextword @nextword] @prevword @prevword [-@nextword @nextword+ @prevword @prevword] @nextword @nextword

      @if
        @nextwords(2) <
          @print
        > @prevwords(2)
      @endif
    )
  @nextword

  @mem_ptr_fill_banks(@prevwords(2))

  // Filling ptr lane up to the needed cell
  @prevword
  @mem_ptr_fill(@prevwords(3))
  @nextwords(3)

  // clear mem
  @prevword
  @goto_start
  @goto_ptr_end
    @lane(@L_RAM, @clear)

  @prevword
  @goto_ptr_start
  @nextword
  @goto_ip_word

  // memset
  @prevword
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)

      @goto_start
      @goto_ptr_end
        @lane(@L_RAM, @inc(1))
        @prevword
      @goto_ptr_start
      @nextword
      @goto_ip_word

      @prevword
      @lane_start(@L_SA)
    )
  )


  @prevwords(3)
  @lane(@L_SB,
    @if
      @lane_end(@L_SB)
      @goto_start
        @lane(@L_RAM, @nextword @clear @inc(1) @prevword)
      @nextword
      @goto_ip_word
      @prevwords(3)
      @lane_start(@L_SB)
    @endif
  )
  @nextwords(2)

  @goto_start
  @ptr_cleanup
  @nextword
  @goto_ip_word
}

#define ins_load {
  @prevwords(2)
  @mem_ptr_fill_banks(@prevwords(2))

  // Filling ptr lane up to the needed cell
  @prevword
  @mem_ptr_fill(@prevwords(3))
  @nextwords(3)

  // memget
  @prevword
  @goto_start
  @goto_ptr_end

  @lane(@L_RAM,
    [->+>+<<] >> [-<<+>>] << // Copy ram value to sA via sB
  )

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)

      @prevword @goto_ptr_start

      @nextword @nextword
      @goto_ip_word
      @lane(@L_SB, @inc(1))
      @prevword
      @goto_start

      @goto_ptr_end
      @lane_start(@L_SA)
    )
  )

  @goto_start
  @ptr_cleanup
  @nextword
  @goto_ip_word
}

// MARK: --------Instructions end --------

// MARK: -- Bin ops
#define bit_and {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )
  @lane(@L_SB, [-<+>]) // copy b to a
}

#define bit_or {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )

  @lane(@L_SB, [-<+>])
}

#define bit_xor {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )
  @lane(@L_SB, [-<+>])
}

#define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}

// MARK: -- Helpers
#define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
#define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)

#define set_bit_1(lane_start, lane_end) {
    lane_end
    @goto_zero_right_lane
    lane_start
    +
    lane_end
    @prevword
    @clear
    @prevword
    @goto_zero_left_lane
    lane_start
    @nextwords(2)
}

#define set_bit_0(lane_start, lane_end) {
    lane_end
    @goto_zero_right_lane
    @prevword
    @clear
    @prevword
    @goto_zero_left_lane
    lane_start
    @nextwords(2)
}

#define sb0a @set_bit_0(@lane_start(@L_SA), @lane_end(@L_SA))
#define sb1a @set_bit_1(@lane_start(@L_SA), @lane_end(@L_SA))

#define sb0b @set_bit_0(@lane_start(@L_SB), @lane_end(@L_SB))
#define sb1b @set_bit_1(@lane_start(@L_SB), @lane_end(@L_SB))

// TODO: Think if this is really necessary.
#define scratch_lane(n) {if(n, @lane_start(@L_SA), @lane_start(@L_SB))}
#define scratch_lane_end(n) {if(n, @lane_end(@L_SA), @lane_end(@L_SB))}

#define sA 1
#define sB 0

#define set_next_bit(lane, bit) {if(lane, {if(bit, @sb1a, @sb0a)}, {if(bit, @sb1b, @sb0b)})}

#define set_and_nextword(v) @set(v) @nextword

#define b2d_add_dec {
  @lane(#L_SB,
    @times(
      @lane_end(#L_SB)
      @set(1)
      @goto_zero_left_lane
      @lane(#L_SA, @inc(1))
      @nextword
      @goto_zero_right_lane
      @prevword
      @lane_start(#L_SB)
    )
  )
}

#define b2d_skip_bit @lane(@L_SB, @clear)

// Division layout is n, 0, d, 0, 0, 0, 0
// Result layout is >0, n, d-n%d, n%d, n/d
#define divmod [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)]

// Result will be stored in scratch lane 16 cells starting from current_word + 9
#define dec2bin(sl) {
  @prefill_fastlane(24)
  @scratch_lane(sl)
  [
  @nextwords(2)
  @set(2)
  @prevwords(2)
  @divmod
  @nextword @clear
  @nextword @clear
  @nextword
  +
  @switch(2, @default, @prevword, @nextword)
  @case(2, @set_next_bit(sl, 1), @prevword, @nextword)
  @case(1, @set_next_bit(sl, 0), @prevword, @nextword)
  @nextword
  @move_l_n(4)
  ]
  @scratch_lane_end(sl)
  @clear_fastlane(24)
}

#define b2d_setup {
  @prefill_fastlane(24)
  @nextwords(10)
  @scratch_lane(@sB)
  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))}
  @prevword
  @scratch_lane_end(@sB)
}

#define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)

// bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
#define bin2dec {
  @b2d_setup
  @scratch_lane(@sB)
  @while(
    @prev(1)
    @inc(1)
    @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA))
      @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA))
      @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA))
    @prevword
    @next(1)
  )
  @scratch_lane_end(@sB)
  @b2d_cleanup
}

// TODO: NEVER! NEVER CALL THIS ONE DIRECTLY WITHOUT
// CHECKING THAT B IS 0!
#define _cmp_unsigned_neq_lt {
  <
  @nextword
  @move_r_n(4)
  @prevwords(4)
  >[-<+>]<

  @move_r_n(3)
  // Careful here — this will never run if b is 0.
  [-[@nextword-[@prevword @prevword-@prevword]@prevword[-]@nextwords(2)+@nextword @prevwords(3)]@nextword @clear @nextwords(2)]
  @prevword @move_l_n(5)

  @prevword
  >
}

#define _cmp_unsigned_lt { // TODO: Replace with @lt
// Requires [0, 0, 0, b, a, 0, 0]
  @lane(#L_SA,

    // If one of them is zero, then the other one is zero too.
    // So we can just gtfo.
    // Let's copy b to scratch
    >
    [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_r_n(2)
    <
    @prevword

    [->-<]+>[<->[-]]< // What the fuck is this sorcery?
    +
    // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
    @switch(2, @default, >, <)
      @case(2, @nextword @clear < @clear > @prevword, >, <) // Both were 0, gtfo
      @case(1, @_cmp_unsigned_neq_lt, >, <) // They were not, compare
    @nextword

  )
}

// MARK: ------ Opcode Handlers ---------

#define ophandler(handler) @lane_end(#L_SB) handler @lane_start(#L_SB)

#define add  @ophandler(@two_registers_op(@alu_add))
#define sub  @ophandler(@two_registers_op(@alu_sub))
#define mod  @ophandler(@two_registers_op(@alu_mod))
#define mul  @ophandler(@two_registers_op(@alu_mul))
#define div  @ophandler(@two_registers_op(@alu_div))
#define and  @ophandler(@two_registers_op(@alu_and))
#define or   @ophandler(@two_registers_op(@alu_or))
#define xor  @ophandler(@two_registers_op(@alu_xor))
#define sl   @ophandler(@two_registers_op(@alu_sl))
#define sr   @ophandler(@two_registers_op(@alu_sr))
#define slt  @ophandler(@two_registers_op(@alu_slt))
#define sltu @ophandler(@two_registers_op(@alu_sltu))

#define addi @ophandler(@one_register_op(@alu_add))
#define modi  @ophandler(@one_register_op(@alu_mod))
#define divi  @ophandler(@one_register_op(@alu_div))
#define muli  @ophandler(@one_register_op(@alu_mul))
#define andi @ophandler(@one_register_op(@alu_and))
#define ori  @ophandler(@one_register_op(@alu_or))
#define xori @ophandler(@one_register_op(@alu_xor))
#define li   @ophandler(@no_register_imm1_op(@alu_or))
#define sli  @ophandler(@one_register_op(@alu_sl))
#define sri  @ophandler(@one_register_op(@alu_sr))

#define load @ophandler(@two_registers_op(@ins_load)) // MARK: TODO: SHOULD FUCKING COPY THE VALUE
#define stor @ophandler(@two_registers_op_no_set(@ins_stor))

#define jal  @ophandler(@no_register_imm2_op(@ins_jal))
#define jalr @ophandler(@two_registers_op_no_set(@ins_jal))

#define beq  @ophandler(@two_registers_branch_op(@ins_beq(#FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
#define bne  @ophandler(@two_registers_branch_op(@ins_beq(#TRUE)))
#define blt  @ophandler(@two_registers_branch_op(@ins_blt(#FALSE)))
#define bge  @ophandler(@two_registers_branch_op(@ins_blt(#TRUE)))

#define opcase(op, han) @case(op,  han, >, <)

#define program_start(w1, w2, w3, w4) {
  {repeat(@REG_ZONE_CW,
    @instr(@i1(#OP_NOP) @i1(0) @i1(0) @i1(0))
  )}

  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
}

#define cmd(w1, w2, w3, w4) {
  @instr(@i0(w1) @i0(w2) @i0(w3) @i0(w4))
}

#define program_end {
  @cmd(  #OP_HALT, #OP_NOP, #OP_NOP, #OP_NOP)
}

// MARK: ------------ MAIN ---------------
// Set START marker
@set(#STATE_SETUP)

// MARK: -- Set registers
@nextword
@nextword
#define REG_VALUES {0,0}
@lane(#L_REG,
  {for(v in #REG_VALUES, @set(v) @nextword)}
)

@goto_start_slow

@skip_mmapped

#define prg(data, code) data @goto_start_slow @nextword code
@PROGRAM

@prevword
@clear_to_zero_left_lane
@nextword
@set(#STATE_RUNNING)

// MARK: -- Main loop
@while(
  [->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
  >
  @switch(2, @default, >, <)
  @case(#STATE_RUNNING, <<@execute>>, >, <)
  @case(#STATE_HALT, @clear <<@clear>>, >, <)
  <
)

// MARK: ---- Executor
#define execute {
  @nextword

  @goto_ip_word #BRK_IF_DEBUG
  @lane(@L_CODE, @copy_to_A)
  @lane(@L_SA,
    @inc(1) // To properly work with switch statement

    // MARK: ------- Opcode Switch
    @switch(32, @default, >, <)
      @opcase(#OP_MODI,   @modi )
      @opcase(#OP_DIVI,   @divi )
      @opcase(#OP_MULI,   @muli )

      @opcase(#OP_MOD,   @mod )
      @opcase(#OP_DIV,   @div )
      @opcase(#OP_MUL,   @mul )

      @opcase(#OP_BRK,   $ )

      @opcase(#OP_BGE,   @bge)
      @opcase(#OP_BLT,   @blt)
      @opcase(#OP_BNE,   @bne)
      @opcase(#OP_BEQ,   @beq)

      @opcase(#OP_JALR,  @jalr)
      @opcase(#OP_JAL,   @jal)

      @opcase(#OP_STOR,  @stor)
      @opcase(#OP_LOAD,  @load)

      @opcase(#OP_SRI,   @sri)
      @opcase(#OP_SLI,   @sli)
      @opcase(#OP_LI,    @li)
      @opcase(#OP_XORI,  @xori)
      @opcase(#OP_ORI,   @ori)
      @opcase(#OP_ANDI,  @andi)
      @opcase(#OP_ADDI,  @addi)
      @opcase(#OP_SLTU,  @sltu)
      @opcase(#OP_SLT,   @slt)
      @opcase(#OP_SR,    @sr)
      @opcase(#OP_SL,    @sl)
      @opcase(#OP_XOR,   @xor)
      @opcase(#OP_OR,    @or)
      @opcase(#OP_AND,   @and)
      @opcase(#OP_SUB,   @sub)
      @opcase(#OP_ADD,   @add)
      @opcase(#OP_HALT,  @lane_end(#L_SB) @prevword @goto_start @set(#STATE_HALT) @goto_ip_word @lane_start(#L_SB))
  )

  @move_ip_next_command

  @goto_start
}
````

### 39. 32 registers

`git show 977ab098:src/ripple-asm/src/cpu_header.bfm` · `git show 977ab098:src/ripple-asm/src/cpu_footer.bfm`

Changes since 38 (`b8616a06`):

````diff
@@ -1,3 +1,3 @@
-//Pefectly Engineered Nonstandard Instruction Set v1.0
+// Pefectly Engineered Nonstandard Instruction Set v1.0
 
 // MARK: ------------- START -------------
@@ -74,5 +74,5 @@
 #define STATE_HALT    1
 
-#define BANK_SIZE 16 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
+#define BANK_SIZE 64000 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
 #define CMD_SIZE 4
 
@@ -149,6 +149,6 @@
 
 // MARK: ----- Register Constants
-#define REG_ZONE_W  20
-#define REG_ZONE_CW 5
+#define REG_ZONE_W  36
+#define REG_ZONE_CW 10
 
 #define R0   0
@@ -157,20 +157,74 @@
 #define PCB  2
 
-#define RA   3 // R1
-#define RAB  4 // R2
-
-#define R3   5
-#define R4   6
-#define R5   7
-#define R6   8
-#define R7   9
-#define R8   10
-#define R9   11
-#define R10  12
-#define R11  13
-#define R12  14
-#define R13  15
-#define R14  16
-#define R15  17
+#define RA   3
+#define RAB  4
+
+#define RV0   5
+#define RV1   6
+
+#define A0   7
+#define A1   8
+#define A2   9
+#define A3   10
+
+#define X0   11
+#define X1   12
+#define X2   13
+#define X3   14
+
+#define T0   15
+#define T1   16
+#define T2   17
+#define T3   18
+#define T4   19
+#define T5   20
+#define T6   21
+#define T7   22
+
+#define S0   23
+#define S1   24
+#define S2   25
+#define S3   26
+
+#define SC   27
+
+#define SB   28
+#define SP   29
+
+#define FP   30
+#define GP   31
+
+#define R1  #PC
+#define R2  #PCB
+#define R3  #RA
+#define R4  #RAB
+#define R5  #RV0
+#define R6  #RV1
+#define R7  #A0
+#define R8  #A1
+#define R9  #A2
+#define R10 #A3
+#define R11 #X0
+#define R12 #X1
+#define R13 #X2
+#define R14 #X3
+#define R15 #T0
+#define R16 #T1
+#define R17 #T2
+#define R18 #T3
+#define R19 #T4
+#define R20 #T5
+#define R21 #T6
+#define R22 #T7
+#define R23 #S0
+#define R24 #S1
+#define R25 #S2
+#define R26 #S3
+#define R27 #SC
+#define R28 #SB
+#define R29 #SP
+#define R30 #FP
+#define R31 #GP
+
 
 // MARK: -- Memory mapping
````

### 40. SLLI and SRLI

`git show bab560ae:src/ripple-asm/src/cpu_header.bfm` · `git show bab560ae:src/ripple-asm/src/cpu_footer.bfm`

Changes since 39 (`977ab098`):

````diff
@@ -123,6 +123,6 @@
 #define OP_XORI 0xD
 #define OP_LI   0xE
-#define OP_SLI  0xF
-#define OP_SRI  0x10
+#define OP_SLLI 0xF
+#define OP_SRLI 0x10
 
 #define OP_LOAD 0x11
@@ -1565,6 +1565,6 @@
       @opcase(#OP_LOAD,  @load)
 
-      @opcase(#OP_SRI,   @sri)
-      @opcase(#OP_SLI,   @sli)
+      @opcase(#OP_SRLI,   @sri)
+      @opcase(#OP_SLLI,   @sli)
       @opcase(#OP_LI,    @li)
       @opcase(#OP_XORI,  @xori)
````

### 41. Ten becomes nine

`git show 50b9ff27:src/ripple-asm/src/cpu_header.bfm` · `git show 50b9ff27:src/ripple-asm/src/cpu_footer.bfm`

Changes since 40 (`bab560ae`):

````diff
@@ -150,5 +150,5 @@
 // MARK: ----- Register Constants
 #define REG_ZONE_W  36
-#define REG_ZONE_CW 10
+#define REG_ZONE_CW 9
 
 #define R0   0
@@ -393,5 +393,5 @@
 // MARK: -- Registers fetch
 #define mark_register(offs) {
-  @lane(@L_SA, // MARK: do lane times
+  @lane(@L_SA,
     @times(
       @lane_end(@L_SA)
@@ -722,5 +722,5 @@
   @bin2dec
 
-  @lane(@L_SA, [->+<]) // MARK: Candidate for extract
+  @lane(@L_SA, [->+<]) // TODO: Candidate for extract
 }
 
@@ -803,5 +803,5 @@
 
 #define _jump_to_bank_addr {
-  // MARK: START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
+  // START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
   // 1. Copy fastlane to PTR. Now fastlane can be freely changed
   @prevword
@@ -834,5 +834,5 @@
   @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
     @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
-    @nextword @clear < @clear > @prevword // MARK: Now let's just clear the fuck out
+    @nextword @clear < @clear > @prevword // Now let's just clear the fuck out
   )
 
@@ -906,5 +906,5 @@
   )
 
-  // MARK: Candidate for "set pcb"
+  // TODO: Candidate for "set pcb"
   @prevword
   @goto_start
@@ -930,5 +930,5 @@
   )
 
-  // MARK: Candidate for "set pc"
+  // TODO: Candidate for "set pc"
   @prevword
   @goto_start
@@ -1064,5 +1064,4 @@
     // Copied. Safe to jump!
 
-    // MARK: HERE!!!
     @set_noinc_pc_flag
 
@@ -1470,5 +1469,5 @@
 #define sri  @ophandler(@one_register_op(@alu_sr))
 
-#define load @ophandler(@two_registers_op(@ins_load)) // MARK: TODO: SHOULD FUCKING COPY THE VALUE
+#define load @ophandler(@two_registers_op(@ins_load)) // TODO: SHOULD FUCKING COPY THE VALUE
 #define stor @ophandler(@two_registers_op_no_set(@ins_stor))
````

### 42. Long jumps

`git show 0d9591c3:src/ripple-asm/src/cpu_header.bfm` · `git show 0d9591c3:src/ripple-asm/src/cpu_footer.bfm`

Changes since 41 (`50b9ff27`):

````diff
@@ -804,4 +804,10 @@
 #define _jump_to_bank_addr {
   // START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
+
+  // Algo:
+  // REG_ZONE_W
+  // + PCB * BANK_SIZE * CMD_SIZE
+  // + PC  * CMD_SIZE
+
   // 1. Copy fastlane to PTR. Now fastlane can be freely changed
   @prevword
@@ -818,5 +824,5 @@
   @goto_ptr_end
 
-  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
+  // Clean the fastlane
   @prevword
   @fl([-@prevword])
@@ -827,14 +833,51 @@
   @goto_ptr_end
 
+  // Here we start to fill fastlane with 1 up to:
+  // REG_ZONE_W
+  // + PCB * BANK_SIZE * CMD_SIZE
   @prevword
+
   @lane(@L_SA, @set(@BANK_SIZE))
   @lane(@L_SB, @set(@CMD_SIZE))
 
   @prevword
-  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
-    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
-    @nextword @clear < @clear > @prevword // Now let's just clear the fuck out
+
+  @lane(@L_SB,
+    // Here we are at a cell that holds new bank
+    // @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
+    @times(
+      @nextword // Here we are at CMD_SIZE
+      @times(
+        < // Here we are at BANK_SIZE
+
+        @times(
+          @lane_end(@L_SA)
+
+          @goto_ptr_start // Get to the very beginning of everything, add 1 to fastlane
+
+          @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
+          @nextword
+
+          @goto_ptr_end
+          @prevwords(1)
+
+          @lane_start(@L_SA)
+
+        )
+
+        @set(@BANK_SIZE) // Restore the bank size here for the outer loop
+
+        >
+      )
+
+      @set(@CMD_SIZE) // Restore the cmd_size here for the outer loop
+
+      @prevword
+    )
+
+    @nextword @clear < @clear > @prevword // Now cleanup unnecessary restored values
   )
 
+  // And here we do the second part:  + PC  * CMD_SIZE
   @prevword
 
@@ -856,5 +899,5 @@
       @times( // PC times
         @lane_end(@L_SB)
-        @goto_ptr_start
+        @goto_ptr_start // Get to the very beginning of everything, add 1 to fastlane
 
         @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
@@ -884,4 +927,5 @@
   @prevword
   @fl(@clear) // We need 0 in the last fastlane pos
+
 }
````

### 43. A piece gets a name

`git show e1443bf1:src/ripple-asm/src/cpu_header.bfm` · `git show e1443bf1:src/ripple-asm/src/cpu_footer.bfm`

Changes since 42 (`0d9591c3`):

````diff
@@ -802,13 +802,5 @@
 // MARK: ---------- Instructions ---------
 
-#define _jump_to_bank_addr {
-  // START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
-
-  // Algo:
-  // REG_ZONE_W
-  // + PCB * BANK_SIZE * CMD_SIZE
-  // + PC  * CMD_SIZE
-
-  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
+#define _copy_fastlane_to_ptr {
   @prevword
   @fl(
@@ -823,4 +815,16 @@
   @nextword
   @goto_ptr_end
+}
+
+#define _jump_to_bank_addr {
+  // START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
+
+  // Algo:
+  // REG_ZONE_W
+  // + PCB * BANK_SIZE * CMD_SIZE
+  // + PC  * CMD_SIZE
+
+  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
+  @_copy_fastlane_to_ptr
 
   // Clean the fastlane
````

### 44. Two more numbers

`git show 070310b3:src/ripple-asm/src/cpu_header.bfm` · `git show 070310b3:src/ripple-asm/src/cpu_footer.bfm`

Changes since 43 (`e1443bf1`):

````diff
@@ -147,4 +147,6 @@
 #define OP_DIVI  0x1E
 #define OP_MODI  0x1F
+#define OP_LOADC 0x20
+#define OP_STORC 0x21
 
 // MARK: ----- Register Constants
````

### 45. Long jumps disappear

`git show 3bd55263:src/ripple-asm/src/cpu_header.bfm` · `git show 3bd55263:src/ripple-asm/src/cpu_footer.bfm`

Changes since 44 (`070310b3`):

````diff
@@ -106,5 +106,5 @@
 
 #define OP_HALT 0
-#define OP_NOP  0 // TODO: Make some real code
+#define OP_NOP  0x42
 
 #define OP_ADD  0x1
@@ -147,6 +147,4 @@
 #define OP_DIVI  0x1E
 #define OP_MODI  0x1F
-#define OP_LOADC 0x20
-#define OP_STORC 0x21
 
 // MARK: ----- Register Constants
@@ -821,14 +819,8 @@
 #define _jump_to_bank_addr {
   // START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
-
-  // Algo:
-  // REG_ZONE_W
-  // + PCB * BANK_SIZE * CMD_SIZE
-  // + PC  * CMD_SIZE
-
   // 1. Copy fastlane to PTR. Now fastlane can be freely changed
   @_copy_fastlane_to_ptr
 
-  // Clean the fastlane
+  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
   @prevword
   @fl([-@prevword])
@@ -839,51 +831,14 @@
   @goto_ptr_end
 
-  // Here we start to fill fastlane with 1 up to:
-  // REG_ZONE_W
-  // + PCB * BANK_SIZE * CMD_SIZE
   @prevword
-
   @lane(@L_SA, @set(@BANK_SIZE))
   @lane(@L_SB, @set(@CMD_SIZE))
 
   @prevword
-
-  @lane(@L_SB,
-    // Here we are at a cell that holds new bank
-    // @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
-    @times(
-      @nextword // Here we are at CMD_SIZE
-      @times(
-        < // Here we are at BANK_SIZE
-
-        @times(
-          @lane_end(@L_SA)
-
-          @goto_ptr_start // Get to the very beginning of everything, add 1 to fastlane
-
-          @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
-          @nextword
-
-          @goto_ptr_end
-          @prevwords(1)
-
-          @lane_start(@L_SA)
-
-        )
-
-        @set(@BANK_SIZE) // Restore the bank size here for the outer loop
-
-        >
-      )
-
-      @set(@CMD_SIZE) // Restore the cmd_size here for the outer loop
-
-      @prevword
-    )
-
-    @nextword @clear < @clear > @prevword // Now cleanup unnecessary restored values
+  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
+    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
+    @nextword @clear < @clear > @prevword // Now let's just clear the fuck out
   )
 
-  // And here we do the second part:  + PC  * CMD_SIZE
   @prevword
 
@@ -905,5 +860,5 @@
       @times( // PC times
         @lane_end(@L_SB)
-        @goto_ptr_start // Get to the very beginning of everything, add 1 to fastlane
+        @goto_ptr_start
 
         @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
@@ -933,5 +888,4 @@
   @prevword
   @fl(@clear) // We need 0 in the last fastlane pos
-
 }
 
@@ -1530,9 +1484,11 @@
 #define bge  @ophandler(@two_registers_branch_op(@ins_blt(#TRUE)))
 
+#define opnop @ophandler(@nop)
+
 #define opcase(op, han) @case(op,  han, >, <)
 
 #define program_start(w1, w2, w3, w4) {
   {repeat(@REG_ZONE_CW,
-    @instr(@i1(#OP_NOP) @i1(0) @i1(0) @i1(0))
+    @instr(@i1(#OP_HALT) @i1(0) @i1(0) @i1(0))
   )}
 
@@ -1545,5 +1501,5 @@
 
 #define program_end {
-  @cmd(  #OP_HALT, #OP_NOP, #OP_NOP, #OP_NOP)
+  @cmd(  #OP_HALT, #OP_HALT, #OP_HALT, #OP_HALT)
 }
 
@@ -1592,5 +1548,7 @@
 
     // MARK: ------- Opcode Switch
-    @switch(32, @default, >, <)
+    @switch(33, @default, >, <)
+      @opcase(#OP_NOP,    @opnop )
+
       @opcase(#OP_MODI,   @modi )
       @opcase(#OP_DIVI,   @divi )
````

### 46. A host for the CPU

`git show 4ad26c63:src/ripple-asm/src/cpu_header.bfm` · `git show 4ad26c63:src/ripple-asm/src/cpu_footer.bfm`

Changes since 45 (`3bd55263`):

````diff
@@ -3,7 +3,14 @@
 // MARK: ------------- START -------------
 
-#define DEBUG 1
+#define DEBUG 0
 
 #define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}
+#define HOST_MODE 0
+#define HOST_LOAD @nop
+#define HOST_STORE @nop
+#define HOST_TTY @print
+#define HOST_BREAK $
+#define ENTRY_POINT 0
+#define PROGRAM_WORDS 0
 
 #define PROGRAM {
@@ -890,19 +897,54 @@
 }
 
-#define ins_jal {
-  @prevword
-  @goto_PC
-  @lane_reg_end
-
-  // Copy PC to RA // Here is the bug! We need to put +1 here!
-
-  @_inc_and_copy_pc_ra
-
+// Preserve a register in an unused scratch-B cell at the current instruction.
+// goto_reg must finish in L_REG; offs selects a word relative to the opcode.
+#define copy_register_to_ip_B(goto_reg, offs) {
+  @prevword goto_reg @lane_reg_end
+  @copy_reg_to_A_via_B
+  @lane(@L_SA,
+    @times(
+      @lane_end(@L_SA)
+      @goto_ip_word offs @lane(@L_SB, +)
+      @prevword goto_reg @lane_reg_end @lane_start(@L_SA)
+    )
+  )
+  @goto_ip_word
+}
 
+#define link_return_address {
+  // Snapshot PCB before writing rd: rd itself may be PCB or RAB.
+  @copy_register_to_ip_B(@goto_PCB, @prevword)
+  @copy_register_to_ip_B(@goto_PC, @nop)
+  @lane(@L_SB, +)
+  @clear_and_mark_destination_register
+  @move_result_to_destination_register
+  @reset_register_mark
+
+  // The link pair is (rd, RAB), with the saved PCB winning if rd == RAB.
+  @prevword @goto_PCB @nextwords(2) @clear @lane_reg_end
+  @goto_ip_word @prevword
+  @lane(@L_SB,
+    @times(
+      @lane_end(@L_SB)
+      @goto_PCB @nextwords(2) + @lane_reg_end
+      @goto_ip_word @prevword @lane_start(@L_SB)
+    )
+  )
   @nextword
+}
 
-  @_copy_pc_ra
-
-  @goto_ip_word
+#define ins_jal {
+  // rd == R0 is a non-linking jump. JALR operands were already fetched, so
+  // writing an aliased link destination cannot change the snapshotted target.
+  @prevword
+  @copy_value_to_A
+  @lane(@L_SA,
+    @if
+      @lane_end(@L_SA) @nextword
+      @link_return_address
+      @prevword @lane_start(@L_SA)
+    @endif
+  )
+  @nextword
   @prevwords(2)
   @lane(@L_SA, // First op param is BANK
@@ -966,5 +1008,6 @@
 
 #define ins_beq(should_inverse) @ins_branch(@eq(@nextword, @prevword), should_inverse)
-#define ins_blt(should_inverse) @ins_branch(@lt, should_inverse)
+#define signed_lt @dec(0x8000) @prevword @dec(0x8000) @nextword @lt
+#define ins_blt(should_inverse) @ins_branch(@signed_lt, should_inverse)
 
 #define ins_branch(cmp, should_inverse) {
@@ -1076,10 +1119,8 @@
 
 #define mem_ptr_fill_banks(offs_from_ip) {
-  @lane(@L_SB,
-    @set(@BANK_SIZE)
-  )
   @lane(@L_SA,
     @times(
       >
+      @set(@BANK_SIZE)
       @times(
         @lane_end(@L_SB)
@@ -1142,5 +1183,5 @@
       @if
         @nextwords(2) <
-          @print
+          @HOST_TTY
         > @prevwords(2)
       @endif
@@ -1185,4 +1226,6 @@
   )
 
+  // A host sees the completed store, never its intermediate clear/increments.
+  {if(#HOST_MODE, @notify_host_store, @nop)}
 
   @prevwords(3)
@@ -1206,4 +1249,11 @@
 }
 
+#define notify_host_store {
+  @goto_start
+  @goto_ptr_end
+  @lane(@L_RAM, @HOST_STORE)
+  @prevword @goto_ptr_start @nextword @goto_ip_word @prevword
+}
+
 #define ins_load {
   @prevwords(2)
@@ -1221,4 +1271,5 @@
 
   @lane(@L_RAM,
+    @HOST_LOAD
     [->+>+<<] >> [-<<+>>] << // Copy ram value to sA via sB
   )
@@ -1496,4 +1547,18 @@
 }
 
+// Instructions preceding a nonzero entry point have a filled fast lane.
+#define program_prefix_start(w1, w2, w3, w4) {
+  {repeat(@REG_ZONE_CW,
+    @instr(@i1(#OP_HALT) @i1(0) @i1(0) @i1(0))
+  )}
+  @cmd_prefix(w1, w2, w3, w4)
+}
+#define cmd_prefix(w1, w2, w3, w4) {
+  @instr(@i1(w1) @i1(w2) @i1(w3) @i1(w4))
+}
+#define cmd_entry(w1, w2, w3, w4) {
+  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
+}
+
 #define cmd(w1, w2, w3, w4) {
   @instr(@i0(w1) @i0(w2) @i0(w3) @i0(w4))
@@ -1511,5 +1576,5 @@
 @nextword
 @nextword
-#define REG_VALUES {0,0}
+#define REG_VALUES {#ENTRY_POINT,0}
 @lane(#L_REG,
   {for(v in #REG_VALUES, @set(v) @nextword)}
@@ -1524,6 +1589,7 @@
 
 @prevword
-@clear_to_zero_left_lane
-@nextword
+// Generated images know their extent: stop at word zero instead of wrapping
+// around the tape while searching for a zero to the left of the state flag.
+{if(#PROGRAM_WORDS, {repeat(#PROGRAM_WORDS, @clear @prevword)}, @clear_to_zero_left_lane @nextword)}
 @set(#STATE_RUNNING)
 
@@ -1559,5 +1625,5 @@
       @opcase(#OP_MUL,   @mul )
 
-      @opcase(#OP_BRK,   $ )
+      @opcase(#OP_BRK,   @HOST_BREAK )
 
       @opcase(#OP_BGE,   @bge)
@@ -1594,3 +1660,5 @@
 
   @goto_start
+  // Every guest instruction preserves the architectural zero register.
+  @nextword @lane(@L_REG, @clear) @prevword
 }
````

### 47. Code across banks

`git show dcb4ce4b:src/ripple-asm/src/cpu_header.bfm` · `git show dcb4ce4b:src/ripple-asm/src/cpu_footer.bfm`

Changes since 46 (`4ad26c63`):

````diff
@@ -12,4 +12,5 @@
 #define HOST_BREAK $
 #define ENTRY_POINT 0
+#define ENTRY_BANK 0
 #define PROGRAM_WORDS 0
 
@@ -315,32 +316,54 @@
   @goto_start
   @lane(@L_SA,
+    // A taken branch already positioned the fast lane and PC. Consume its
+    // no-increment flag without temporarily decrementing/wrapping PC.
+    >+< @times(>-<) >
     @if
-      @lane_end(@L_SA)
-      @lane(@L_REG,
-          @nextwords(2) @dec(1) @prevwords(2) // PC
-      )
+      @lane_end(@L_SB)
+      @advance_pc_and_ip
+      @goto_start @lane_start(@L_SB)
+    @endif
+    <
+  )
+  @nextword @goto_ip_word @prevword
+}
 
-      @nextword
+// RVM permits raw PC >= BANK_SIZE after jumps/branches. An ordinary advance
+// resets PC and increments PCB whenever old PC + 1 >= BANK_SIZE. Compare before
+// incrementing so PC=65535 also rolls over correctly with 16-bit BF cells.
+#define advance_pc_and_ip {
+  @goto_PC @lane_reg_end @copy_reg_to_A_via_B
+  @prevword @lane(@L_SA, @set(@BANK_SIZE) -) @nextword
+  @lane(@L_SA,
+    // lt internally increments both operands, so its maximum x would wrap.
+    // PC=65535 is unconditionally an overflow. For other values, retain the
+    // comparison result in the now-clear state flag while leaving this loop.
+    +[
+      - @lt
+      @move_to(@prevwords(2), @nextwords(2)) @nextwords(2)
+    ]
+    @prevword @clear @prevword
+    @move_to(@nextwords(2), @prevwords(2))
+    >+<
+    @if
+      // PC < BANK_SIZE-1: the next instruction is physically adjacent.
+      >-< @lane_end(@L_SA)
+      @lane(@L_REG, +)
+      @goto_ip_word @fl({repeat(@CMD_SIZE, +@nextword)})
+      @prevword @goto_PC @lane_reg_end @lane_start(@L_SA)
+    @endif
+    >
+    @if
+      // Re-seek even if the raw PC was already beyond this bank. Advancing
+      // only the physical marker would disagree with the register pair.
+      @lane_end(@L_SB)
+      @lane(@L_REG, @clear @nextword + @prevword)
       @goto_ip_word
-      @fl(@prevword
-        - @prevword
-        - @prevword
-        - @prevword
-        - @prevword
-      )
-      @goto_start
-      @lane_start(@L_SA)
+      @copy_register_to_ip_B(@goto_PCB, @prevwords(2))
+      @_jump_to_bank_addr
+      @prevword @goto_PC @lane_reg_end @lane_start(@L_SB)
     @endif
+    <
   )
-
-  @nextword
-  @goto_ip_word
-
-  @fl( {repeat(@CMD_SIZE, +@nextword)} ) @prevword
-  @goto_PC @inc(1) @lane_end(@L_REG)
-  // TODO: IF INCREMENT WRAPPED PC, NEED TO INC PCB!!!
-  @goto_ip_word
-  @prevword
-
 }
 
@@ -838,12 +861,19 @@
   @goto_ptr_end
 
-  @prevword
-  @lane(@L_SA, @set(@BANK_SIZE))
-  @lane(@L_SB, @set(@CMD_SIZE))
-
-  @prevword
-  @lane(@L_SB, // Now we are at a new bank. @nextword has @CMD_SIZE, @nextword < has @BANK_SIZE
-    @nop // MARK: HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!
-    @nextword @clear < @clear > @prevword // Now let's just clear the fuck out
+  @prevwords(2)
+  @lane(@L_SB,
+    // Do not multiply PCB*BANK_SIZE*CMD_SIZE in a 16-bit cell: the result
+    // can exceed 65535. Nested loops extend the physical fast lane instead.
+    @times(
+      {repeat(@CMD_SIZE,
+        @nextword @set(@BANK_SIZE)
+        @times(
+          @lane_end(@L_SB) @goto_ptr_start
+          @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
+          @nextword @goto_ptr_end @prevword @lane_start(@L_SB)
+        )
+        @prevword
+      )}
+    )
   )
 
@@ -914,5 +944,6 @@
 #define link_return_address {
   // Snapshot PCB before writing rd: rd itself may be PCB or RAB.
-  @copy_register_to_ip_B(@goto_PCB, @prevword)
+  // word[-1].SB is used while marking rd; word[-4].SB stays untouched.
+  @copy_register_to_ip_B(@goto_PCB, @prevwords(4))
   @copy_register_to_ip_B(@goto_PC, @nop)
   @lane(@L_SB, +)
@@ -923,13 +954,13 @@
   // The link pair is (rd, RAB), with the saved PCB winning if rd == RAB.
   @prevword @goto_PCB @nextwords(2) @clear @lane_reg_end
-  @goto_ip_word @prevword
+  @goto_ip_word @prevwords(4)
   @lane(@L_SB,
     @times(
       @lane_end(@L_SB)
       @goto_PCB @nextwords(2) + @lane_reg_end
-      @goto_ip_word @prevword @lane_start(@L_SB)
+      @goto_ip_word @prevwords(4) @lane_start(@L_SB)
     )
   )
-  @nextword
+  @nextwords(4)
 }
 
@@ -1576,5 +1607,5 @@
 @nextword
 @nextword
-#define REG_VALUES {#ENTRY_POINT,0}
+#define REG_VALUES {#ENTRY_POINT,#ENTRY_BANK}
 @lane(#L_REG,
   {for(v in #REG_VALUES, @set(v) @nextword)}
````

### 48. The one number lt got wrong

`git show 45fc69a9:src/ripple-asm/src/cpu_header.bfm` · `git show 45fc69a9:src/ripple-asm/src/cpu_footer.bfm`

Changes since 47 (`dcb4ce4b`):

````diff
@@ -336,5 +336,4 @@
   @prevword @lane(@L_SA, @set(@BANK_SIZE) -) @nextword
   @lane(@L_SA,
-    // lt internally increments both operands, so its maximum x would wrap.
     // PC=65535 is unconditionally an overflow. For other values, retain the
     // comparison result in the now-clear state flag while leaving this loop.
@@ -526,6 +525,22 @@
 #define neq(tox, toy) @eq(tox, toy) @not(tox, toy)
 
-// Ok. This abomination works ONLY in sA, required layout words: [0, y, >x, [0, 1]]
+// Unsigned x < y, consuming both operands and returning the result at x.
+// Scratch-A words: [0, y, >x, 0]; the next word's scratch-B marker is cleared.
+// The scan increments x before counting down. Guard its wrapping maximum:
+// maximum < y is always false, including when y is also maximum. The first
+// scratch-A word holds the result only after the scan has finished using it.
 #define lt {
+  +[
+    - @_lt_nonmaximum
+    @move_to(@prevwords(2), @nextwords(2)) @nextwords(2)
+  ]
+  @nextword > @clear < @prevword
+  @prevword @clear @prevword
+  @move_to(@nextwords(2), @prevwords(2))
+}
+
+// x must not be the maximum cell value. A maximum y is safe: its increment
+// wraps to zero, and its first decrement restores the full countdown range.
+#define _lt_nonmaximum {
   @nextword > + < @prevword
   +@prevword+@nextword
````

### 49. LI stops being an OR

`git show 9a70a0a7:src/ripple-asm/src/cpu_header.bfm` · `git show 9a70a0a7:src/ripple-asm/src/cpu_footer.bfm`

Changes since 48 (`45fc69a9`):

````diff
@@ -598,10 +598,12 @@
 }
 
-#define no_register_imm1_op(op) {
-    // Load immediate
+#define ins_li {
+    // Preserve the code operand and move its copy directly into the result
+    // cell. LI needs no decimal/binary conversion or bitwise operation.
     @prevwords(2)
-    @copy_value_to_A
-    @nextwords(2)
-    op
+    @copy_value_to_B
+    @lane(@L_SB,
+      @move_to(@nextwords(2), @prevwords(2))
+    )
     @clear_and_mark_destination_register
     @move_result_to_destination_register
@@ -1566,5 +1568,5 @@
 #define ori  @ophandler(@one_register_op(@alu_or))
 #define xori @ophandler(@one_register_op(@alu_xor))
-#define li   @ophandler(@no_register_imm1_op(@alu_or))
+#define li   @ophandler(@ins_li)
 #define sli  @ophandler(@one_register_op(@alu_sl))
 #define sri  @ophandler(@one_register_op(@alu_sr))
````

### 50. Doom's banner

`git show 32159939:src/ripple-asm/src/cpu_header.bfm` · `git show 32159939:src/ripple-asm/src/cpu_footer.bfm`

Changes since 49 (`9a70a0a7`):

````diff
@@ -944,4 +944,57 @@
 }
 
+// Move a branch's fast-lane boundary by a count of instructions carried in
+// the pointer lane. Every iteration consumes one instruction and transfers
+// the remaining count to the next boundary; all pointer cells end at zero.
+// Unlike a full bank seek, only the changed suffix of the fast lane is touched.
+#define _branch_forward {
+  [
+    -
+    @next(5) + @nextword + @nextword + @nextword + @nextword @prev(5)
+    @prevwords(4) [-@nextwords(4)+@prevwords(4)] @nextwords(4)
+  ]
+}
+
+#define _branch_backward {
+  [
+    -
+    @next(5) @prevword @clear @prevword @clear @prevword @clear @prevword @clear @prev(5)
+    @nextwords(4) [-@prevwords(4)+@nextwords(4)] @prevwords(4)
+  ]
+}
+
+// A conditional branch preserves PCB, including when its signed displacement
+// wraps the raw 16-bit PC or leaves PC >= BANK_SIZE. Compare old/new raw PCs
+// to choose physical direction; their unsigned difference is at most 65535.
+// Inputs: old PC in word[-4].SA, target PC in word[-3].SB; architectural PC
+// is already updated. PCB is unchanged and need not be fetched or copied.
+#define _branch_to_same_bank {
+  @prevwords(3) @lane_start(@L_SB)
+  // Consume target into comparison operand and wrapping delta accumulator.
+  [-@prevwords(2)<+>@prevword+@nextwords(3)]
+  @prevword <
+  // Retain old PC while subtracting it from delta, using word[-3].SA.
+  [-@prevwords(2)>-<@nextwords(3)+@prevword]
+  @nextword [-@prevword+@nextword] @prevword
+  @lt
+  >+<
+  @if
+    >-< @lane_end(@L_SA) @nextwords(4)
+    @prevwords(6) @lane_start(@L_SB)
+    [-@nextwords(6)<<<<+>>>>@prevwords(6)] @nextwords(6) <<<<
+    @_branch_forward
+    @lane_end(@L_PTR) @prevwords(4) @lane_start(@L_SA)
+  @endif
+  >
+  @if
+    @lane_end(@L_SB) @nextwords(4)
+    @prevwords(6) @lane_start(@L_SB)
+    [-@nextwords(6)<<<<->>>>@prevwords(6)] @nextwords(6) <<<<
+    @_branch_backward
+    @lane_end(@L_PTR) @prevwords(4) @lane_start(@L_SB)
+  @endif
+  < @lane_end(@L_SA) @nextwords(4)
+}
+
 // Preserve a register in an unused scratch-B cell at the current instruction.
 // goto_reg must finish in L_REG; offs selects a word relative to the opcode.
@@ -1083,31 +1136,4 @@
     @lane_end(@L_SA)
 
-    // Copy from PCB to word[-1][sA], extract and reuse for other branch commands
-    @goto_PCB
-    @lane_reg_end
-    @copy_reg_to_A_via_B
-
-    @lane(@L_SA,
-      @times(
-        @lane_end(@L_SA)
-        @goto_ip_word
-        @prevword
-        @lane(@L_SA, +)
-        @goto_PCB
-        @lane_reg_end
-        @lane_start(@L_SA)
-      )
-    )
-    @goto_ip_word // word[-1][sA] LOADED from PCB
-
-    // move it to word[-2]
-    @prevword
-
-    @lane(@L_SA,
-      @move_to(@prevword >, < @nextword) <
-    )
-
-    @nextwords(2)
-
     @prevword
     @goto_PC
@@ -1135,4 +1161,7 @@
 
     @lane(@L_SA,
+      // Preserve old PC for a relative physical branch after PC is updated.
+      [-@prevwords(3)+@prevword+@nextwords(4)]
+      @prevwords(4) [-@nextwords(4)+@prevwords(4)] @nextwords(4)
       @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
     )
@@ -1161,5 +1190,5 @@
     @set_noinc_pc_flag
 
-    @_jump_to_bank_addr // ?
+    @_branch_to_same_bank
 
   @endif
@@ -1208,6 +1237,6 @@
   @prevwords(2)
 
-  // Before all this shit we want to possibly mo mmapped shit
-  // If we are writing to @OUT, then we want to twinkle twinkle
+  // Snapshot the bank and offset for the TTY check. The scratch-A operands
+  // remain intact for the memory address calculation below.
 
   @lane(@L_SA,
@@ -1216,8 +1245,5 @@
   )
 
-  // if @L_SB is not zero, then poop
-  // if zero, then check addr
-
-  // memory mapped io subroutine
+  // Native TTY output is mapped only at bank 0, offset 0.
   @prevword
     @lane(@L_SA,
@@ -1226,4 +1252,12 @@
 
     @lane(@L_SB,
+      // A nonzero bank makes this a RAM store, even when the offset is zero.
+      // Consume the bank copy and force the copied offset nonzero in that
+      // case. Do not add them: two nonzero 16-bit values could wrap to zero.
+      @nextword
+      @if
+        @prevword @set(1) @nextword
+      @endif
+      @prevword
       @eq(@nextword, @prevword)
       [-@prevword+@prevword+@nextword @nextword] @prevword @prevword [-@nextword @nextword+ @prevword @prevword] @nextword @nextword
@@ -1320,5 +1354,7 @@
   @lane(@L_RAM,
     @HOST_LOAD
-    [->+>+<<] >> [-<<+>>] << // Copy ram value to sA via sB
+    // Duplicate RAM into scratch A/B, then restore RAM from B. Only the
+    // scratch-A copy is consumed below; repeated LOADs preserve the source.
+    [->+>+<<] >> [-<<+>>] <<
   )
 
@@ -1572,5 +1608,6 @@
 #define sri  @ophandler(@one_register_op(@alu_sr))
 
-#define load @ophandler(@two_registers_op(@ins_load)) // TODO: SHOULD FUCKING COPY THE VALUE
+// Fetch both address operands before overwriting a possibly aliased destination.
+#define load @ophandler(@two_registers_op(@ins_load))
 #define stor @ophandler(@two_registers_op_no_set(@ins_stor))
````

Complete:

````brainfuck
// Pefectly Engineered Nonstandard Instruction Set v1.0

// MARK: ------------- START -------------

#define DEBUG 0

#define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}
#define HOST_MODE 0
#define HOST_LOAD @nop
#define HOST_STORE @nop
#define HOST_TTY @print
#define HOST_BREAK $
#define ENTRY_POINT 0
#define ENTRY_BANK 0
#define PROGRAM_WORDS 0

#define PROGRAM {
⋯⋯⋯⋯⋯⋯ the assembled program goes between the two files ⋯⋯⋯⋯⋯⋯

}

// MARK: ----------- CODE END ----------













#define FALSE 0
#define TRUE  1

#define ENDL 0xA

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}
#define nop +-
#define print .

#define set_int_max @clear -


// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, clear then execute
#define if [ @clear
#define endif ]

// While current cell is non-zero
#define while(code) [code]
#define times(code) [- code]

// Basic loop n times

#define default [@clear]
#define switch(n_branches, default, flag, x) flag @clear+ x {repeat(n_branches, [-)} default
#define case(n, code, flag, x) flag [@clear code] x ]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) [$]
#define halt @break

// MARK: ----- Lane Constants

#define STATE_SETUP   3
#define STATE_RUNNING 2
#define STATE_HALT    1

#define BANK_SIZE 64000 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
#define CMD_SIZE 4

#define LANES_COUNT 8

#define L_START 0

#define L_REG 1

#define L_POINTER 2

#define L_CODE 3
#define L_RAM 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// Shorter aliases
#define L_SA @L_SCRATCH_A
#define L_SB @L_SCRATCH_B
#define L_PTR @L_POINTER
#define L_MEM @L_RAM

// FASTLANE is always the last lane, marking the range between start and instruction pointer

// MARK: ----- Opcode Constants
#define cmd_halt @halt

#define T_OP  0
#define T_VAL 1

#define OP_HALT 0
#define OP_NOP  0x42

#define OP_ADD  0x1
#define OP_SUB  0x2
#define OP_AND  0x3
#define OP_OR   0x4
#define OP_XOR  0x5
#define OP_SL   0x6 // Bit Shift Left
#define OP_SR   0x7 // Bit Shift Right
#define OP_SLT  0x8 // Set Less Than signed
#define OP_SLTU 0x9 // Set Less Than unsigned

#define OP_ADDI 0xA
#define OP_ANDI 0xB
#define OP_ORI  0xC
#define OP_XORI 0xD
#define OP_LI   0xE
#define OP_SLLI 0xF
#define OP_SRLI 0x10

#define OP_LOAD 0x11

#define OP_STOR 0x12

#define OP_JAL  0x13
#define OP_JALR 0x14

#define OP_BEQ  0x15
#define OP_BNE  0x16
#define OP_BLT  0x17
#define OP_BGE  0x18

#define OP_BRK  0x19

#define OP_MUL  0x1A
#define OP_DIV  0x1B
#define OP_MOD  0x1C

#define OP_MULI  0x1D
#define OP_DIVI  0x1E
#define OP_MODI  0x1F

// MARK: ----- Register Constants
#define REG_ZONE_W  36
#define REG_ZONE_CW 9

#define R0   0

#define PC   1
#define PCB  2

#define RA   3
#define RAB  4

#define RV0   5
#define RV1   6

#define A0   7
#define A1   8
#define A2   9
#define A3   10

#define X0   11
#define X1   12
#define X2   13
#define X3   14

#define T0   15
#define T1   16
#define T2   17
#define T3   18
#define T4   19
#define T5   20
#define T6   21
#define T7   22

#define S0   23
#define S1   24
#define S2   25
#define S3   26

#define SC   27

#define SB   28
#define SP   29

#define FP   30
#define GP   31

#define R1  #PC
#define R2  #PCB
#define R3  #RA
#define R4  #RAB
#define R5  #RV0
#define R6  #RV1
#define R7  #A0
#define R8  #A1
#define R9  #A2
#define R10 #A3
#define R11 #X0
#define R12 #X1
#define R13 #X2
#define R14 #X3
#define R15 #T0
#define R16 #T1
#define R17 #T2
#define R18 #T3
#define R19 #T4
#define R20 #T5
#define R21 #T6
#define R22 #T7
#define R23 #S0
#define R24 #S1
#define R25 #S2
#define R26 #S3
#define R27 #SC
#define R28 #SB
#define R29 #SP
#define R30 #FP
#define R31 #GP


// MARK: -- Memory mapping
#define OUT      0x00
#define OUT_FLAG 0x01

// MARK: -- Lane Operations

#define nextword @next(#LANES_COUNT)
#define prevword @prev(#LANES_COUNT)
#define lane_start(n) @next(n)
#define lane_end(n) {repeat(n, <)}

#define nextwords(n) {repeat(n, @nextword)}
#define prevwords(n) {repeat(n, @prevword)}

#define lane_reg @lane_start(@L_REG)
#define lane_reg_end @lane_end(@L_REG)

#define lane(lane, code) @lane_start(lane) code @lane_end(lane)

#define fastlane @nextword <
#define fastlane_end > @prevword

#define fl(code) @fastlane code @fastlane_end

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define clear_to_zero_left_lane [-@left(@LANES_COUNT)]

// MARK: -- Movement Helpers

#define set_lane(lane, v) @lane(lane, @set(v))

#define instr(instrs) @nextwords(3) instrs @nextwords(5)

#define _instr(value, ftl) + @lane(@L_CODE, @set(value)) @fl(@set(ftl)) @prevword
#define i1(value) @_instr(value, 1)
#define i0(value) @_instr(value, 0)

#define move_to(dest, source) [-dest+source]dest

#define move_l @move_to(@prevword, @nextword)
#define move_r @move_to(@nextword, @prevword)

#define move_l_n(n) @move_to(@prevwords(n), @nextwords(n))
#define move_r_n(n) @move_to(@nextwords(n), @prevwords(n))

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fl(@goto_zero_left_lane)

// To make sure it always works: go to start, and then go to IP from the left
#define goto_ip_word @goto_start @nextword @fl(@goto_zero_right_lane)
#define goto_ip_left @fl(@goto_nonzero_left_lane @nextword)

// MARK: -- IP movement and prg flow

#define skip_mmapped @lane(#L_MEM, @nextwords(2))

#define set_noinc_pc_flag {
  @prevword
  @goto_start
  @lane(@L_SA, @set(1))
  @nextword
  @goto_ip_word
}

// Requires to be on IP
#define move_ip_next_command {
  @prevword
  @goto_start
  @lane(@L_SA,
    // A taken branch already positioned the fast lane and PC. Consume its
    // no-increment flag without temporarily decrementing/wrapping PC.
    >+< @times(>-<) >
    @if
      @lane_end(@L_SB)
      @advance_pc_and_ip
      @goto_start @lane_start(@L_SB)
    @endif
    <
  )
  @nextword @goto_ip_word @prevword
}

// RVM permits raw PC >= BANK_SIZE after jumps/branches. An ordinary advance
// resets PC and increments PCB whenever old PC + 1 >= BANK_SIZE. Compare before
// incrementing so PC=65535 also rolls over correctly with 16-bit BF cells.
#define advance_pc_and_ip {
  @goto_PC @lane_reg_end @copy_reg_to_A_via_B
  @prevword @lane(@L_SA, @set(@BANK_SIZE) -) @nextword
  @lane(@L_SA,
    // PC=65535 is unconditionally an overflow. For other values, retain the
    // comparison result in the now-clear state flag while leaving this loop.
    +[
      - @lt
      @move_to(@prevwords(2), @nextwords(2)) @nextwords(2)
    ]
    @prevword @clear @prevword
    @move_to(@nextwords(2), @prevwords(2))
    >+<
    @if
      // PC < BANK_SIZE-1: the next instruction is physically adjacent.
      >-< @lane_end(@L_SA)
      @lane(@L_REG, +)
      @goto_ip_word @fl({repeat(@CMD_SIZE, +@nextword)})
      @prevword @goto_PC @lane_reg_end @lane_start(@L_SA)
    @endif
    >
    @if
      // Re-seek even if the raw PC was already beyond this bank. Advancing
      // only the physical marker would disagree with the register pair.
      @lane_end(@L_SB)
      @lane(@L_REG, @clear @nextword + @prevword)
      @goto_ip_word
      @copy_register_to_ip_B(@goto_PCB, @prevwords(2))
      @_jump_to_bank_addr
      @prevword @goto_PC @lane_reg_end @lane_start(@L_SB)
    @endif
    <
  )
}

// MARK: -- PTR ops

#define goto_ptr_start @lane(@L_POINTER, @goto_zero_left_lane)
#define goto_ptr_end @lane(@L_POINTER, @goto_zero_right_lane)

#define ptr_cleanup {
  @lane(@L_POINTER,
    @goto_zero_right_lane
    @prevword
    [-@prevword]
  )
}

// MARK: -- Registers Movement
// TODO: Make these conform to "all goto ops go to word n lane L_START"
#define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)} @nextword
#define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)} @nextword

#define _inc_and_copy_pc_ra {
   >+<
   @_copy_pc_ra
   >-<
}

#define _copy_pc_ra {
  @copy_reg_to_A_via_B

  @nextwords(2)
  @lane(@L_REG, @clear)
  @prevwords(2)

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(2)
      @lane_reg
      +
      @lane_reg_end
      @prevwords(2)
      @lane_start(@L_SA)
    )
  )
}

// MARK: -- Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<

#define copy_value_to_A @lane(@L_CODE, @copy_to_A)
#define copy_value_to_B @lane(@L_CODE, @copy_to_B)

#define copy_reg_to_A_via_B @lane(@L_REG, [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<<)

// MARK: -- Registers fetch
#define mark_register(offs) {
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start

      @nextword

      @lane(@L_PTR, [@nextword]+)

      @goto_start
      @nextword

      @goto_ip_word
      offs
      @lane_start(@L_SA)
    )
  )
}

#define goto_marked_register {
  @goto_start
  @nextword
  @goto_ptr_end
}

#define move_register_to_ip_sA(offs) {
  @lane(@L_REG,
    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
  )

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start
      @nextword
      @goto_ip_word

      offs
      @lane(@L_SA, +)
      @lane(@L_SB, @goto_nonzero_left_lane)
      @lane_start(@L_SA)
    )
  )
}


#define fetch_from_register(offs_from_ip) {
    offs_from_ip
    @copy_value_to_A
    @mark_register(offs_from_ip)
    @goto_marked_register
    @move_register_to_ip_sA(offs_from_ip)
    @fetch_register_cleanup
}

#define fetch_register_cleanup {
    @lane(@L_SB, @clear)
    @goto_start
    @nextword
    @ptr_cleanup
    @nextword
    @goto_ip_word
}

#define clear_and_mark_destination_register {
    @prevword
    @copy_value_to_A
    @mark_register(@prevword)
    @goto_marked_register
    @lane(@L_REG, @clear)
    @goto_ip_word
}

#define move_result_to_destination_register {
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_marked_register
      @lane(@L_REG, +)
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )
}

#define reset_register_mark {
    @prevword

    @goto_start
    @nextword

    @ptr_cleanup
    @nextword
    @goto_ip_word
}

// MARK: -- math and logic

#define eq(tox, toy) [-toy-tox]+toy[tox-toy[-]] tox
#define not(totemp, tox) - [totemp-tox-] totemp[tox+totemp-] tox
#define neq(tox, toy) @eq(tox, toy) @not(tox, toy)

// Unsigned x < y, consuming both operands and returning the result at x.
// Scratch-A words: [0, y, >x, 0]; the next word's scratch-B marker is cleared.
// The scan increments x before counting down. Guard its wrapping maximum:
// maximum < y is always false, including when y is also maximum. The first
// scratch-A word holds the result only after the scan has finished using it.
#define lt {
  +[
    - @_lt_nonmaximum
    @move_to(@prevwords(2), @nextwords(2)) @nextwords(2)
  ]
  @nextword > @clear < @prevword
  @prevword @clear @prevword
  @move_to(@nextwords(2), @prevwords(2))
}

// x must not be the maximum cell value. A maximum y is safe: its increment
// wraps to zero, and its first decrement restores the full countdown range.
#define _lt_nonmaximum {
  @nextword > + < @prevword
  +@prevword+@nextword

  [-@prevword-[@prevword]@nextword @nextword]

  >[-
       // BLOCK (a>=b)
      < @prevword @set(0) @nextword >
  ]

  @nextword[-
       // BLOCK(a<b)
    < @prevwords(2) - @nextword @set(1) @nextwords(2) >
  ]

  @prevword @clear @prevword < @prevword @clear @nextword


}

// MARK: -- simple_register_op

#define two_registers_op(op) {
    @fetch_from_register(@prevword @prevword)
    @fetch_from_register(@prevword @prevword @prevword)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define two_registers_op_no_set(op) {
    @fetch_from_register(@prevword @prevword)
    @fetch_from_register(@prevword @prevword @prevword)
    op
}

#define two_registers_branch_op(op) {
  @fetch_from_register(@prevword)
  @fetch_from_register(@prevword @prevword)
  op
}

#define one_register_op(op) {
    @fetch_from_register(@prevwords(2))
    // Load immediate
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define ins_li {
    // Preserve the code operand and move its copy directly into the result
    // cell. LI needs no decimal/binary conversion or bitwise operation.
    @prevwords(2)
    @copy_value_to_B
    @lane(@L_SB,
      @move_to(@nextwords(2), @prevwords(2))
    )
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define no_register_imm2_op(op) {
    // Load immediate
    @prevwords(2)
    @copy_value_to_A
    @nextwords(2)
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
}

// MARK: ------------ ALU ops ------------
// Result is stored in sB of the IP word

#define alu_add {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [-@nextword+@prevword]
    @nextword
    @move_to(@nextword @nextword >, < @prevword @prevword)
    <
  )
}

#define alu_sub {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [@nextword-@prevword>+<-]
    >[<+>-]<
    @clear
    @nextword
    @move_r
    @nextword
    @clear
    @prevword
    @move_r
    [->+<]
  )
}

#define alu_mod {
  @prevword @prevword @prevword
  @lane(@L_SA,

    @move_r_n(3) @prevwords(2)
    @divmod
    @nextword @clear
    @nextword @clear
    @nextword
    @nextword @clear
    @prevword
    @move_to(@prevword >, < @nextword) <
  )
}

#define alu_div {
  @prevword @prevword @prevword
  @lane(@L_SA,

    @move_r_n(3) @prevwords(2)
    @divmod
    @nextword @clear
    @nextword @clear
    @nextword @clear // mod here
    @nextword
    @move_to(@prevwords(2) >, < @nextwords(2)) <
  )
}


#define alu_mul {
  @prevword @prevword
  @lane(@L_SA,
   [>+<-]
   >
   [
     @prevword < [@nextword+@prevword > + < -]>[<+>-]
     @nextword -
   ]

   < @prevword @clear @nextword

   @move_to(@nextwords(2) >, < @prevwords(2))  <
  )
}

#define _alu_bin(binop) {
  @prevwords(3)
  @lane(@L_SA,
    @move_to(@nextwords(3), @prevwords(3))
    @prevwords(2)
    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )
  @dec2bin(@sA)
  @dec2bin(@sB)
  @nextwords(9)
  @prefill_fastlane(15)
  @nextword
  @goto_zero_right_lane
  @set(1)
  [
    binop
    @prevword
  ]
  @prevwords(9)
  @bin2dec
  @lane(@L_SA, [->+<])
}

#define alu_and @_alu_bin(@bit_and)
#define alu_or @_alu_bin(@bit_or)
#define alu_xor @_alu_bin(@bit_xor)

#define setup_alu_shift {
  @lane(@L_SA,
    @prevwords(2)
    @move_to(@nextwords(2),  @prevwords(2))
  )
  @dec2bin(@sA)
  @prevwords(3)
  @lane(@L_SA,
    @move_to(@nextwords(3), @prevwords(3))
  )
}

#define alu_sl {
  @setup_alu_shift

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(9)
      @prefill_fastlane(16) // Yes, 16 to capture the LSB

      @nextword
      @times(

        @lane(@L_SA,
          @move_l
          @nextword
        )

        @nextword
      )

      @goto_ip_left
      @lane_start(@L_SA)
    )
  )

  @lane(@L_SA,
    @nextwords(9)
    @clear
    @prevwords(9)
  )

  @bin2dec

  @lane(@L_SA, [->+<]) // TODO: Candidate for extract
}

#define alu_sr {
  @setup_alu_shift

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(9)
      @prefill_fastlane(16) // Yes, 16 to capture the LSB
      @nextword
      @goto_zero_right_lane

      @prevword

      @times(
        @lane(@L_SA,
          @move_r
          @prevword
        )

        @prevword
      )

      @goto_ip_left
      @lane_start(@L_SA)
    )
  )

  @lane(@L_SA,
    @nextwords(26)
    @clear
    @prevwords(26)
  )

  @bin2dec

  @lane(@L_SA, [->+<])
}

#define alu_slt {
  // Unsigned comparison is the same as signed minus bias

  @prevwords(1)

  @lane(@L_SA,
    @set(0x8000)
    >
    @set(0x8000)

    [-<@prevword-@nextword>]
    <
    [-@prevwords(2)-@nextwords(2)]

    @prevword

    @lt

    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )
}

#define alu_sltu {
  @lane(@L_SA,
    // // [0, y, >x, [0, 1]]
    @prevword > @set(1) < @prevword

    @lt

    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )

  @lane(@L_SA, [->+<])
}

// MARK: ---------- ALU ops end ----------

// MARK: ---------- Instructions ---------

#define _copy_fastlane_to_ptr {
  @prevword
  @fl(
    [
      @fastlane_end
      @lane(@L_PTR, +)
      @fastlane
      @prevword
    ]
  )

  @nextword
  @goto_ptr_end
}

#define _jump_to_bank_addr {
  // START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
  @_copy_fastlane_to_ptr

  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
  @prevword
  @fl([-@prevword])

  @fl(@prefill_fastlane(@REG_ZONE_W))

  @nextword
  @goto_ptr_end

  @prevwords(2)
  @lane(@L_SB,
    // Do not multiply PCB*BANK_SIZE*CMD_SIZE in a 16-bit cell: the result
    // can exceed 65535. Nested loops extend the physical fast lane instead.
    @times(
      {repeat(@CMD_SIZE,
        @nextword @set(@BANK_SIZE)
        @times(
          @lane_end(@L_SB) @goto_ptr_start
          @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
          @nextword @goto_ptr_end @prevword @lane_start(@L_SB)
        )
        @prevword
      )}
    )
  )

  @prevword

  @lane(@L_SB,
    @nextwords(2)
      @set(@CMD_SIZE)
    @prevwords(2)

    // So now, @CMD_SIZE * PC + 1 times we need to :
    @nextwords(2)
    @times( // @CMD_SIZE times
      // Copy PC to sA
      @prevwords(2)
      [-<+@nextword+@prevword>]
       <@nextword
      [->@prevword+@nextword<]
      @prevword>

      @times( // PC times
        @lane_end(@L_SB)
        @goto_ptr_start

        @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)

        @nextword
        @goto_ptr_end
        @prevwords(3)
        @lane_start(@L_SB)
      )

      <[->+<]>
      @nextwords(2)
    )

    @prevwords(2)
    @clear
    @nextwords(2)
  )

  @goto_ptr_start
  @nextword
  @ptr_cleanup
  @nextword
  @goto_ip_word

  @fl({repeat(4, @set(1) @nextword)})
  @prevword
  @fl(@clear) // We need 0 in the last fastlane pos
}

// Move a branch's fast-lane boundary by a count of instructions carried in
// the pointer lane. Every iteration consumes one instruction and transfers
// the remaining count to the next boundary; all pointer cells end at zero.
// Unlike a full bank seek, only the changed suffix of the fast lane is touched.
#define _branch_forward {
  [
    -
    @next(5) + @nextword + @nextword + @nextword + @nextword @prev(5)
    @prevwords(4) [-@nextwords(4)+@prevwords(4)] @nextwords(4)
  ]
}

#define _branch_backward {
  [
    -
    @next(5) @prevword @clear @prevword @clear @prevword @clear @prevword @clear @prev(5)
    @nextwords(4) [-@prevwords(4)+@nextwords(4)] @prevwords(4)
  ]
}

// A conditional branch preserves PCB, including when its signed displacement
// wraps the raw 16-bit PC or leaves PC >= BANK_SIZE. Compare old/new raw PCs
// to choose physical direction; their unsigned difference is at most 65535.
// Inputs: old PC in word[-4].SA, target PC in word[-3].SB; architectural PC
// is already updated. PCB is unchanged and need not be fetched or copied.
#define _branch_to_same_bank {
  @prevwords(3) @lane_start(@L_SB)
  // Consume target into comparison operand and wrapping delta accumulator.
  [-@prevwords(2)<+>@prevword+@nextwords(3)]
  @prevword <
  // Retain old PC while subtracting it from delta, using word[-3].SA.
  [-@prevwords(2)>-<@nextwords(3)+@prevword]
  @nextword [-@prevword+@nextword] @prevword
  @lt
  >+<
  @if
    >-< @lane_end(@L_SA) @nextwords(4)
    @prevwords(6) @lane_start(@L_SB)
    [-@nextwords(6)<<<<+>>>>@prevwords(6)] @nextwords(6) <<<<
    @_branch_forward
    @lane_end(@L_PTR) @prevwords(4) @lane_start(@L_SA)
  @endif
  >
  @if
    @lane_end(@L_SB) @nextwords(4)
    @prevwords(6) @lane_start(@L_SB)
    [-@nextwords(6)<<<<->>>>@prevwords(6)] @nextwords(6) <<<<
    @_branch_backward
    @lane_end(@L_PTR) @prevwords(4) @lane_start(@L_SB)
  @endif
  < @lane_end(@L_SA) @nextwords(4)
}

// Preserve a register in an unused scratch-B cell at the current instruction.
// goto_reg must finish in L_REG; offs selects a word relative to the opcode.
#define copy_register_to_ip_B(goto_reg, offs) {
  @prevword goto_reg @lane_reg_end
  @copy_reg_to_A_via_B
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_ip_word offs @lane(@L_SB, +)
      @prevword goto_reg @lane_reg_end @lane_start(@L_SA)
    )
  )
  @goto_ip_word
}

#define link_return_address {
  // Snapshot PCB before writing rd: rd itself may be PCB or RAB.
  // word[-1].SB is used while marking rd; word[-4].SB stays untouched.
  @copy_register_to_ip_B(@goto_PCB, @prevwords(4))
  @copy_register_to_ip_B(@goto_PC, @nop)
  @lane(@L_SB, +)
  @clear_and_mark_destination_register
  @move_result_to_destination_register
  @reset_register_mark

  // The link pair is (rd, RAB), with the saved PCB winning if rd == RAB.
  @prevword @goto_PCB @nextwords(2) @clear @lane_reg_end
  @goto_ip_word @prevwords(4)
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @goto_PCB @nextwords(2) + @lane_reg_end
      @goto_ip_word @prevwords(4) @lane_start(@L_SB)
    )
  )
  @nextwords(4)
}

#define ins_jal {
  // rd == R0 is a non-linking jump. JALR operands were already fetched, so
  // writing an aliased link destination cannot change the snapshotted target.
  @prevword
  @copy_value_to_A
  @lane(@L_SA,
    @if
      @lane_end(@L_SA) @nextword
      @link_return_address
      @prevword @lane_start(@L_SA)
    @endif
  )
  @nextword
  @prevwords(2)
  @lane(@L_SA, // First op param is BANK
    [->+@nextwords(2)+@prevwords(2)<]@nextwords(2)
  )

  // TODO: Candidate for "set pcb"
  @prevword
  @goto_start
  @goto_PCB @clear
  @lane_reg_end
  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @goto_PCB
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  @prevwords(3)
  @lane(@L_SA, // Second op param is ADDR
    [->+@nextwords(3)+@prevwords(3)<]@nextwords(3)
  )

  // TODO: Candidate for "set pc"
  @prevword
  @goto_start
  @nextword

  @goto_PC @clear
  @lane_reg_end

  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @nextword @goto_PC
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  // Now bank and addr are in word[-2] and word[-3]

  @set_noinc_pc_flag

  @_jump_to_bank_addr


}

#define ins_beq(should_inverse) @ins_branch(@eq(@nextword, @prevword), should_inverse)
#define signed_lt @dec(0x8000) @prevword @dec(0x8000) @nextword @lt
#define ins_blt(should_inverse) @ins_branch(@signed_lt, should_inverse)

#define ins_branch(cmp, should_inverse) {
  @prevword

  @lane(@L_SA,
    cmp
    {if(should_inverse, @not(>, <), @nop)}
  )
  @lane_start(@L_SA)

  // Early exit
  // Copy comparison result to here[-2]
  [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))

  @eq(<, >)  // if zero
  @if
    @lane_end(@L_SA)
    @nextword
  @endif

  @prevword [-@nextword+@prevword] @nextword

  @if
    @lane_end(@L_SA)

    @prevword
    @goto_PC
    @lane_reg_end
    @copy_reg_to_A_via_B

    @lane(@L_SA,
      @times(
        @lane_end(@L_SA)
        @goto_ip_word
        @prevword
        @lane(@L_SA, +)
        @goto_PC
        @lane_reg_end
        @lane_start(@L_SA)
      )
    )
    @goto_ip_word

    @prevwords(3)
    @copy_value_to_B

    @nextwords(2)


    @lane(@L_SA,
      // Preserve old PC for a relative physical branch after PC is updated.
      [-@prevwords(3)+@prevword+@nextwords(4)]
      @prevwords(4) [-@nextwords(4)+@prevwords(4)] @nextwords(4)
      @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
    )

    // Now we need to copy new calculated addr to PC
    @lane(@L_SB,
      [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))
    )

    @goto_PC @clear @lane_reg_end
    @goto_ip_word
    @prevwords(4)

    @lane(@L_SB,
      @times(
        @lane_end(@L_SB)
        @goto_PC + @lane_reg_end
        @goto_ip_word
        @prevwords(4)
        @lane_start(@L_SB)
      )
    )
    @nextwords(4)
    // Copied. Safe to jump!

    @set_noinc_pc_flag

    @_branch_to_same_bank

  @endif
}

#define mem_ptr_fill_banks(offs_from_ip) {
  @lane(@L_SA,
    @times(
      >
      @set(@BANK_SIZE)
      @times(
        @lane_end(@L_SB)
        @goto_start
        @lane(@L_PTR, @goto_zero_right_lane @inc(1))

        @goto_ptr_start @nextword
        @nextword @goto_ip_word
        offs_from_ip
        @lane_start(@L_SB)
      )
      <
    )
  )
  @lane(@L_SB, @clear)
}

#define mem_ptr_fill(offs_from_ip) {
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_start

      @lane(@L_PTR, @goto_zero_right_lane @inc(1))

      @goto_ptr_start @nextword
      @nextword @goto_ip_word
      offs_from_ip
      @lane_start(@L_SA)
    )
  )
}

#define ins_stor {
  @fetch_from_register(@prevword)

  @prevwords(2)

  // Snapshot the bank and offset for the TTY check. The scratch-A operands
  // remain intact for the memory address calculation below.

  @lane(@L_SA,
    // copy via sB prevword
    [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
  )

  // Native TTY output is mapped only at bank 0, offset 0.
  @prevword
    @lane(@L_SA,
      [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
    )

    @lane(@L_SB,
      // A nonzero bank makes this a RAM store, even when the offset is zero.
      // Consume the bank copy and force the copied offset nonzero in that
      // case. Do not add them: two nonzero 16-bit values could wrap to zero.
      @nextword
      @if
        @prevword @set(1) @nextword
      @endif
      @prevword
      @eq(@nextword, @prevword)
      [-@prevword+@prevword+@nextword @nextword] @prevword @prevword [-@nextword @nextword+ @prevword @prevword] @nextword @nextword

      @if
        @nextwords(2) <
          @HOST_TTY
        > @prevwords(2)
      @endif
    )
  @nextword

  @mem_ptr_fill_banks(@prevwords(2))

  // Filling ptr lane up to the needed cell
  @prevword
  @mem_ptr_fill(@prevwords(3))
  @nextwords(3)

  // clear mem
  @prevword
  @goto_start
  @goto_ptr_end
    @lane(@L_RAM, @clear)

  @prevword
  @goto_ptr_start
  @nextword
  @goto_ip_word

  // memset
  @prevword
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)

      @goto_start
      @goto_ptr_end
        @lane(@L_RAM, @inc(1))
        @prevword
      @goto_ptr_start
      @nextword
      @goto_ip_word

      @prevword
      @lane_start(@L_SA)
    )
  )

  // A host sees the completed store, never its intermediate clear/increments.
  {if(#HOST_MODE, @notify_host_store, @nop)}

  @prevwords(3)
  @lane(@L_SB,
    @if
      @lane_end(@L_SB)
      @goto_start
        @lane(@L_RAM, @nextword @clear @inc(1) @prevword)
      @nextword
      @goto_ip_word
      @prevwords(3)
      @lane_start(@L_SB)
    @endif
  )
  @nextwords(2)

  @goto_start
  @ptr_cleanup
  @nextword
  @goto_ip_word
}

#define notify_host_store {
  @goto_start
  @goto_ptr_end
  @lane(@L_RAM, @HOST_STORE)
  @prevword @goto_ptr_start @nextword @goto_ip_word @prevword
}

#define ins_load {
  @prevwords(2)
  @mem_ptr_fill_banks(@prevwords(2))

  // Filling ptr lane up to the needed cell
  @prevword
  @mem_ptr_fill(@prevwords(3))
  @nextwords(3)

  // memget
  @prevword
  @goto_start
  @goto_ptr_end

  @lane(@L_RAM,
    @HOST_LOAD
    // Duplicate RAM into scratch A/B, then restore RAM from B. Only the
    // scratch-A copy is consumed below; repeated LOADs preserve the source.
    [->+>+<<] >> [-<<+>>] <<
  )

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)

      @prevword @goto_ptr_start

      @nextword @nextword
      @goto_ip_word
      @lane(@L_SB, @inc(1))
      @prevword
      @goto_start

      @goto_ptr_end
      @lane_start(@L_SA)
    )
  )

  @goto_start
  @ptr_cleanup
  @nextword
  @goto_ip_word
}

// MARK: --------Instructions end --------

// MARK: -- Bin ops
#define bit_and {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )
  @lane(@L_SB, [-<+>]) // copy b to a
}

#define bit_or {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )

  @lane(@L_SB, [-<+>])
}

#define bit_xor {
  @lane(@L_SA,
    [->+<]>+[-<+>]<
    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(3, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
  )
  @lane(@L_SB, [-<+>])
}

#define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}

// MARK: -- Helpers
#define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
#define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)

#define set_bit_1(lane_start, lane_end) {
    lane_end
    @goto_zero_right_lane
    lane_start
    +
    lane_end
    @prevword
    @clear
    @prevword
    @goto_zero_left_lane
    lane_start
    @nextwords(2)
}

#define set_bit_0(lane_start, lane_end) {
    lane_end
    @goto_zero_right_lane
    @prevword
    @clear
    @prevword
    @goto_zero_left_lane
    lane_start
    @nextwords(2)
}

#define sb0a @set_bit_0(@lane_start(@L_SA), @lane_end(@L_SA))
#define sb1a @set_bit_1(@lane_start(@L_SA), @lane_end(@L_SA))

#define sb0b @set_bit_0(@lane_start(@L_SB), @lane_end(@L_SB))
#define sb1b @set_bit_1(@lane_start(@L_SB), @lane_end(@L_SB))

// TODO: Think if this is really necessary.
#define scratch_lane(n) {if(n, @lane_start(@L_SA), @lane_start(@L_SB))}
#define scratch_lane_end(n) {if(n, @lane_end(@L_SA), @lane_end(@L_SB))}

#define sA 1
#define sB 0

#define set_next_bit(lane, bit) {if(lane, {if(bit, @sb1a, @sb0a)}, {if(bit, @sb1b, @sb0b)})}

#define set_and_nextword(v) @set(v) @nextword

#define b2d_add_dec {
  @lane(#L_SB,
    @times(
      @lane_end(#L_SB)
      @set(1)
      @goto_zero_left_lane
      @lane(#L_SA, @inc(1))
      @nextword
      @goto_zero_right_lane
      @prevword
      @lane_start(#L_SB)
    )
  )
}

#define b2d_skip_bit @lane(@L_SB, @clear)

// Division layout is n, 0, d, 0, 0, 0, 0
// Result layout is >0, n, d-n%d, n%d, n/d
#define divmod [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)]

// Result will be stored in scratch lane 16 cells starting from current_word + 9
#define dec2bin(sl) {
  @prefill_fastlane(24)
  @scratch_lane(sl)
  [
  @nextwords(2)
  @set(2)
  @prevwords(2)
  @divmod
  @nextword @clear
  @nextword @clear
  @nextword
  +
  @switch(2, @default, @prevword, @nextword)
  @case(2, @set_next_bit(sl, 1), @prevword, @nextword)
  @case(1, @set_next_bit(sl, 0), @prevword, @nextword)
  @nextword
  @move_l_n(4)
  ]
  @scratch_lane_end(sl)
  @clear_fastlane(24)
}

#define b2d_setup {
  @prefill_fastlane(24)
  @nextwords(10)
  @scratch_lane(@sB)
  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))}
  @prevword
  @scratch_lane_end(@sB)
}

#define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)

// bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
#define bin2dec {
  @b2d_setup
  @scratch_lane(@sB)
  @while(
    @prev(1)
    @inc(1)
    @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA))
      @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA))
      @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA))
    @prevword
    @next(1)
  )
  @scratch_lane_end(@sB)
  @b2d_cleanup
}

// TODO: NEVER! NEVER CALL THIS ONE DIRECTLY WITHOUT
// CHECKING THAT B IS 0!
#define _cmp_unsigned_neq_lt {
  <
  @nextword
  @move_r_n(4)
  @prevwords(4)
  >[-<+>]<

  @move_r_n(3)
  // Careful here — this will never run if b is 0.
  [-[@nextword-[@prevword @prevword-@prevword]@prevword[-]@nextwords(2)+@nextword @prevwords(3)]@nextword @clear @nextwords(2)]
  @prevword @move_l_n(5)

  @prevword
  >
}

#define _cmp_unsigned_lt { // TODO: Replace with @lt
// Requires [0, 0, 0, b, a, 0, 0]
  @lane(#L_SA,

    // If one of them is zero, then the other one is zero too.
    // So we can just gtfo.
    // Let's copy b to scratch
    >
    [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_r_n(2)
    <
    @prevword

    [->-<]+>[<->[-]]< // What the fuck is this sorcery?
    +
    // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
    @switch(2, @default, >, <)
      @case(2, @nextword @clear < @clear > @prevword, >, <) // Both were 0, gtfo
      @case(1, @_cmp_unsigned_neq_lt, >, <) // They were not, compare
    @nextword

  )
}

// MARK: ------ Opcode Handlers ---------

#define ophandler(handler) @lane_end(#L_SB) handler @lane_start(#L_SB)

#define add  @ophandler(@two_registers_op(@alu_add))
#define sub  @ophandler(@two_registers_op(@alu_sub))
#define mod  @ophandler(@two_registers_op(@alu_mod))
#define mul  @ophandler(@two_registers_op(@alu_mul))
#define div  @ophandler(@two_registers_op(@alu_div))
#define and  @ophandler(@two_registers_op(@alu_and))
#define or   @ophandler(@two_registers_op(@alu_or))
#define xor  @ophandler(@two_registers_op(@alu_xor))
#define sl   @ophandler(@two_registers_op(@alu_sl))
#define sr   @ophandler(@two_registers_op(@alu_sr))
#define slt  @ophandler(@two_registers_op(@alu_slt))
#define sltu @ophandler(@two_registers_op(@alu_sltu))

#define addi @ophandler(@one_register_op(@alu_add))
#define modi  @ophandler(@one_register_op(@alu_mod))
#define divi  @ophandler(@one_register_op(@alu_div))
#define muli  @ophandler(@one_register_op(@alu_mul))
#define andi @ophandler(@one_register_op(@alu_and))
#define ori  @ophandler(@one_register_op(@alu_or))
#define xori @ophandler(@one_register_op(@alu_xor))
#define li   @ophandler(@ins_li)
#define sli  @ophandler(@one_register_op(@alu_sl))
#define sri  @ophandler(@one_register_op(@alu_sr))

// Fetch both address operands before overwriting a possibly aliased destination.
#define load @ophandler(@two_registers_op(@ins_load))
#define stor @ophandler(@two_registers_op_no_set(@ins_stor))

#define jal  @ophandler(@no_register_imm2_op(@ins_jal))
#define jalr @ophandler(@two_registers_op_no_set(@ins_jal))

#define beq  @ophandler(@two_registers_branch_op(@ins_beq(#FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
#define bne  @ophandler(@two_registers_branch_op(@ins_beq(#TRUE)))
#define blt  @ophandler(@two_registers_branch_op(@ins_blt(#FALSE)))
#define bge  @ophandler(@two_registers_branch_op(@ins_blt(#TRUE)))

#define opnop @ophandler(@nop)

#define opcase(op, han) @case(op,  han, >, <)

#define program_start(w1, w2, w3, w4) {
  {repeat(@REG_ZONE_CW,
    @instr(@i1(#OP_HALT) @i1(0) @i1(0) @i1(0))
  )}

  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
}

// Instructions preceding a nonzero entry point have a filled fast lane.
#define program_prefix_start(w1, w2, w3, w4) {
  {repeat(@REG_ZONE_CW,
    @instr(@i1(#OP_HALT) @i1(0) @i1(0) @i1(0))
  )}
  @cmd_prefix(w1, w2, w3, w4)
}
#define cmd_prefix(w1, w2, w3, w4) {
  @instr(@i1(w1) @i1(w2) @i1(w3) @i1(w4))
}
#define cmd_entry(w1, w2, w3, w4) {
  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
}

#define cmd(w1, w2, w3, w4) {
  @instr(@i0(w1) @i0(w2) @i0(w3) @i0(w4))
}

#define program_end {
  @cmd(  #OP_HALT, #OP_HALT, #OP_HALT, #OP_HALT)
}

// MARK: ------------ MAIN ---------------
// Set START marker
@set(#STATE_SETUP)

// MARK: -- Set registers
@nextword
@nextword
#define REG_VALUES {#ENTRY_POINT,#ENTRY_BANK}
@lane(#L_REG,
  {for(v in #REG_VALUES, @set(v) @nextword)}
)

@goto_start_slow

@skip_mmapped

#define prg(data, code) data @goto_start_slow @nextword code
@PROGRAM

@prevword
// Generated images know their extent: stop at word zero instead of wrapping
// around the tape while searching for a zero to the left of the state flag.
{if(#PROGRAM_WORDS, {repeat(#PROGRAM_WORDS, @clear @prevword)}, @clear_to_zero_left_lane @nextword)}
@set(#STATE_RUNNING)

// MARK: -- Main loop
@while(
  [->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
  >
  @switch(2, @default, >, <)
  @case(#STATE_RUNNING, <<@execute>>, >, <)
  @case(#STATE_HALT, @clear <<@clear>>, >, <)
  <
)

// MARK: ---- Executor
#define execute {
  @nextword

  @goto_ip_word #BRK_IF_DEBUG
  @lane(@L_CODE, @copy_to_A)
  @lane(@L_SA,
    @inc(1) // To properly work with switch statement

    // MARK: ------- Opcode Switch
    @switch(33, @default, >, <)
      @opcase(#OP_NOP,    @opnop )

      @opcase(#OP_MODI,   @modi )
      @opcase(#OP_DIVI,   @divi )
      @opcase(#OP_MULI,   @muli )

      @opcase(#OP_MOD,   @mod )
      @opcase(#OP_DIV,   @div )
      @opcase(#OP_MUL,   @mul )

      @opcase(#OP_BRK,   @HOST_BREAK )

      @opcase(#OP_BGE,   @bge)
      @opcase(#OP_BLT,   @blt)
      @opcase(#OP_BNE,   @bne)
      @opcase(#OP_BEQ,   @beq)

      @opcase(#OP_JALR,  @jalr)
      @opcase(#OP_JAL,   @jal)

      @opcase(#OP_STOR,  @stor)
      @opcase(#OP_LOAD,  @load)

      @opcase(#OP_SRLI,   @sri)
      @opcase(#OP_SLLI,   @sli)
      @opcase(#OP_LI,    @li)
      @opcase(#OP_XORI,  @xori)
      @opcase(#OP_ORI,   @ori)
      @opcase(#OP_ANDI,  @andi)
      @opcase(#OP_ADDI,  @addi)
      @opcase(#OP_SLTU,  @sltu)
      @opcase(#OP_SLT,   @slt)
      @opcase(#OP_SR,    @sr)
      @opcase(#OP_SL,    @sl)
      @opcase(#OP_XOR,   @xor)
      @opcase(#OP_OR,    @or)
      @opcase(#OP_AND,   @and)
      @opcase(#OP_SUB,   @sub)
      @opcase(#OP_ADD,   @add)
      @opcase(#OP_HALT,  @lane_end(#L_SB) @prevword @goto_start @set(#STATE_HALT) @goto_ip_word @lane_start(#L_SB))
  )

  @move_ip_next_command

  @goto_start
  // Every guest instruction preserves the architectural zero register.
  @nextword @lane(@L_REG, @clear) @prevword
}
````

### 51. The bits from August retire

`git show 3b46ec15:src/ripple-asm/src/cpu_header.bfm` · `git show 3b46ec15:src/ripple-asm/src/cpu_footer.bfm`

Changes since 50 (`32159939`):

````diff
@@ -4,4 +4,6 @@
 
 #define DEBUG 0
+// Opt in to exact instruction-boundary IRQ/timer accounting.
+#define ENABLE_IRQ 0
 
 #define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}
@@ -155,4 +157,9 @@
 #define OP_DIVI  0x1E
 #define OP_MODI  0x1F
+#define OP_LOADC 0x20
+#define OP_STORC 0x21
+#define OP_IRET  0x22
+#define OP_CSRR  0x23
+#define OP_CSRW  0x24
 
 // MARK: ----- Register Constants
@@ -421,100 +428,76 @@
 
 // MARK: -- Registers fetch
-#define mark_register(offs) {
-  @lane(@L_SA,
-    @times(
-      @lane_end(@L_SA)
-      @goto_start
-
-      @nextword
-
-      @lane(@L_PTR, [@nextword]+)
-
-      @goto_start
-      @nextword
+// Carry a whole value through lane zero. The fast-lane sentinel stops the
+// leftward walk at word one, so the CPU run-state at word zero is untouched.
+// Each hop is a local affine transfer; no value-sized loop contains a scan.
+#define carry_start_to_first_word {
+  @prevword
+  @fl([
+    @fastlane_end @nextword @move_l @prevword @fastlane
+  ])
+  @nextword
+}
+#define carry_start_to_ip {
+  @fl([ @fastlane_end @move_r @fastlane ])
+}
 
-      @goto_ip_word
-      offs
-      @lane_start(@L_SA)
-    )
-  )
+// Consume the selector in scratch A, leaving the head on the selected word.
+#define mark_register {
+  @lane(@L_SA, [-<<<<<+>>>>>])
+  [
+    @carry_start_to_first_word
+    [ - @lane(@L_PTR, +) @move_r ]
+  ]
+  @goto_marked_register
 }
 
 #define goto_marked_register {
-  @goto_start
-  @nextword
-  @goto_ptr_end
+  @goto_start @nextword @goto_ptr_end
 }
 
-#define move_register_to_ip_sA(offs) {
-  @lane(@L_REG,
-    [->>>>+>+@nextword+@prevword<<<<<]>>>>>@nextword[-@prevword<<<<<+>>>>>@nextword]@prevword<<<<<
-  )
-
-  @lane(@L_SA,
-    @times(
-      @lane_end(@L_SA)
-      @goto_start
-      @nextword
-      @goto_ip_word
-
-      offs
-      @lane(@L_SA, +)
-      @lane(@L_SB, @goto_nonzero_left_lane)
-      @lane_start(@L_SA)
-    )
-  )
+#define move_register_to_ip_sA(n) {
+  // Copy REG to START, restoring REG through the adjacent scratch-A cell.
+  @lane(@L_REG, [-<+>>>>>+<<<<] >>>> [-<<<<+>>>>] <<<<)
+  // Zero sources need no transport. Cleanup accepts either the selected
+  // register or the opcode as its starting word.
+  [
+    @carry_start_to_ip
+    [- @prevwords(n) @lane(@L_SA, +) @nextwords(n)]
+  ]
 }
 
-
-#define fetch_from_register(offs_from_ip) {
-    offs_from_ip
-    @copy_value_to_A
-    @mark_register(offs_from_ip)
-    @goto_marked_register
-    @move_register_to_ip_sA(offs_from_ip)
-    @fetch_register_cleanup
+#define fetch_from_register(n) {
+  @prevwords(n) @copy_value_to_A
+  @mark_register
+  @move_register_to_ip_sA(n)
+  @fetch_register_cleanup
 }
 
 #define fetch_register_cleanup {
-    @lane(@L_SB, @clear)
-    @goto_start
-    @nextword
-    @ptr_cleanup
-    @nextword
-    @goto_ip_word
+  @prevword @goto_start @nextword @ptr_cleanup
+  @nextword @goto_ip_word
 }
 
 #define clear_and_mark_destination_register {
-    @prevword
-    @copy_value_to_A
-    @mark_register(@prevword)
-    @goto_marked_register
-    @lane(@L_REG, @clear)
-    @goto_ip_word
+  @prevword @copy_value_to_A
+  @mark_register
+  @lane(@L_REG, @clear)
+  @goto_ip_word
 }
 
 #define move_result_to_destination_register {
-  @lane(@L_SB,
-    @times(
-      @lane_end(@L_SB)
-      @prevword
-      @goto_marked_register
-      @lane(@L_REG, +)
-      @goto_ip_word
-      @lane_start(@L_SB)
-    )
-  )
+  @lane(@L_SB, [-<<<<<<+>>>>>>])
+  // The destination is already clear, so a zero result needs no walk.
+  [
+    @carry_start_to_first_word
+    @lane(@L_PTR, [ @lane_end(@L_PTR) @move_r @lane_start(@L_PTR) ])
+    [->+<]
+    @goto_ip_word
+  ]
 }
 
 #define reset_register_mark {
-    @prevword
-
-    @goto_start
-    @nextword
-
-    @ptr_cleanup
-    @nextword
-    @goto_ip_word
+  @prevword @goto_start @nextword @ptr_cleanup
+  @nextword @goto_ip_word
 }
 
@@ -566,6 +549,6 @@
 
 #define two_registers_op(op) {
-    @fetch_from_register(@prevword @prevword)
-    @fetch_from_register(@prevword @prevword @prevword)
+    @fetch_from_register(2)
+    @fetch_from_register(3)
     op
     @clear_and_mark_destination_register
@@ -575,17 +558,17 @@
 
 #define two_registers_op_no_set(op) {
-    @fetch_from_register(@prevword @prevword)
-    @fetch_from_register(@prevword @prevword @prevword)
+    @fetch_from_register(2)
+    @fetch_from_register(3)
     op
 }
 
 #define two_registers_branch_op(op) {
-  @fetch_from_register(@prevword)
-  @fetch_from_register(@prevword @prevword)
+  @fetch_from_register(1)
+  @fetch_from_register(2)
   op
 }
 
 #define one_register_op(op) {
-    @fetch_from_register(@prevwords(2))
+    @fetch_from_register(2)
     // Load immediate
     @prevwords(3)
@@ -651,33 +634,7 @@
 }
 
-#define alu_mod {
-  @prevword @prevword @prevword
-  @lane(@L_SA,
-
-    @move_r_n(3) @prevwords(2)
-    @divmod
-    @nextword @clear
-    @nextword @clear
-    @nextword
-    @nextword @clear
-    @prevword
-    @move_to(@prevword >, < @nextword) <
-  )
-}
-
-#define alu_div {
-  @prevword @prevword @prevword
-  @lane(@L_SA,
-
-    @move_r_n(3) @prevwords(2)
-    @divmod
-    @nextword @clear
-    @nextword @clear
-    @nextword @clear // mod here
-    @nextword
-    @move_to(@prevwords(2) >, < @nextwords(2)) <
-  )
-}
-
+// Local generated ALU routines share the original operand/result convention.
+#define alu_mod @prevwords(3) @cpu_alu_mod @nextwords(3)
+#define alu_div @prevwords(3) @cpu_alu_div @nextwords(3)
 
 #define alu_mul {
@@ -697,116 +654,9 @@
 }
 
-#define _alu_bin(binop) {
-  @prevwords(3)
-  @lane(@L_SA,
-    @move_to(@nextwords(3), @prevwords(3))
-    @prevwords(2)
-    @move_to(@nextwords(2) >, < @prevwords(2)) <
-  )
-  @dec2bin(@sA)
-  @dec2bin(@sB)
-  @nextwords(9)
-  @prefill_fastlane(15)
-  @nextword
-  @goto_zero_right_lane
-  @set(1)
-  [
-    binop
-    @prevword
-  ]
-  @prevwords(9)
-  @bin2dec
-  @lane(@L_SA, [->+<])
-}
-
-#define alu_and @_alu_bin(@bit_and)
-#define alu_or @_alu_bin(@bit_or)
-#define alu_xor @_alu_bin(@bit_xor)
-
-#define setup_alu_shift {
-  @lane(@L_SA,
-    @prevwords(2)
-    @move_to(@nextwords(2),  @prevwords(2))
-  )
-  @dec2bin(@sA)
-  @prevwords(3)
-  @lane(@L_SA,
-    @move_to(@nextwords(3), @prevwords(3))
-  )
-}
-
-#define alu_sl {
-  @setup_alu_shift
-
-  @lane(@L_SA,
-    @times(
-      @lane_end(@L_SA)
-      @nextwords(9)
-      @prefill_fastlane(16) // Yes, 16 to capture the LSB
-
-      @nextword
-      @times(
-
-        @lane(@L_SA,
-          @move_l
-          @nextword
-        )
-
-        @nextword
-      )
-
-      @goto_ip_left
-      @lane_start(@L_SA)
-    )
-  )
-
-  @lane(@L_SA,
-    @nextwords(9)
-    @clear
-    @prevwords(9)
-  )
-
-  @bin2dec
-
-  @lane(@L_SA, [->+<]) // TODO: Candidate for extract
-}
-
-#define alu_sr {
-  @setup_alu_shift
-
-  @lane(@L_SA,
-    @times(
-      @lane_end(@L_SA)
-      @nextwords(9)
-      @prefill_fastlane(16) // Yes, 16 to capture the LSB
-      @nextword
-      @goto_zero_right_lane
-
-      @prevword
-
-      @times(
-        @lane(@L_SA,
-          @move_r
-          @prevword
-        )
-
-        @prevword
-      )
-
-      @goto_ip_left
-      @lane_start(@L_SA)
-    )
-  )
-
-  @lane(@L_SA,
-    @nextwords(26)
-    @clear
-    @prevwords(26)
-  )
-
-  @bin2dec
-
-  @lane(@L_SA, [->+<])
-}
+#define alu_and @prevwords(3) @cpu_alu_and @nextwords(3)
+#define alu_or  @prevwords(3) @cpu_alu_or @nextwords(3)
+#define alu_xor @prevwords(3) @cpu_alu_xor @nextwords(3)
+#define alu_sl  @prevwords(3) @cpu_alu_sl @nextwords(3)
+#define alu_sr  @prevwords(3) @cpu_alu_sr @nextwords(3)
 
 #define alu_slt {
@@ -1195,388 +1045,79 @@
 }
 
-#define mem_ptr_fill_banks(offs_from_ip) {
-  @lane(@L_SA,
-    @times(
-      >
-      @set(@BANK_SIZE)
-      @times(
-        @lane_end(@L_SB)
-        @goto_start
-        @lane(@L_PTR, @goto_zero_right_lane @inc(1))
-
-        @goto_ptr_start @nextword
-        @nextword @goto_ip_word
-        offs_from_ip
-        @lane_start(@L_SB)
-      )
-      <
-    )
-  )
-  @lane(@L_SB, @clear)
-}
-
-#define mem_ptr_fill(offs_from_ip) {
-  @lane(@L_SA,
-    @times(
-      @lane_end(@L_SA)
-      @goto_start
-
-      @lane(@L_PTR, @goto_zero_right_lane @inc(1))
-
-      @goto_ptr_start @nextword
-      @nextword @goto_ip_word
-      offs_from_ip
-      @lane_start(@L_SA)
-    )
-  )
+// Snapshot address/value before clearing operands or writing a destination.
+// The generated RAM walker consumes only temporary START/PTR/scratch lanes.
+#define capture_memory_address {
+  @cpu_capture_A(@prevwords(2), 65)
+  @cpu_capture_A(@prevwords(3), 66)
+  @prevwords(2) @lane(@L_SA, @clear)
+  @prevword @lane(@L_SA, @clear) @nextwords(3)
 }
-
 #define ins_stor {
-  @fetch_from_register(@prevword)
-
-  @prevwords(2)
-
-  // Snapshot the bank and offset for the TTY check. The scratch-A operands
-  // remain intact for the memory address calculation below.
-
-  @lane(@L_SA,
-    // copy via sB prevword
-    [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
-  )
-
-  // Native TTY output is mapped only at bank 0, offset 0.
-  @prevword
-    @lane(@L_SA,
-      [->+@prevword+@nextword<] >@prevword [-@nextword<+>@prevword] @nextword <
-    )
-
-    @lane(@L_SB,
-      // A nonzero bank makes this a RAM store, even when the offset is zero.
-      // Consume the bank copy and force the copied offset nonzero in that
-      // case. Do not add them: two nonzero 16-bit values could wrap to zero.
-      @nextword
-      @if
-        @prevword @set(1) @nextword
-      @endif
-      @prevword
-      @eq(@nextword, @prevword)
-      [-@prevword+@prevword+@nextword @nextword] @prevword @prevword [-@nextword @nextword+ @prevword @prevword] @nextword @nextword
-
-      @if
-        @nextwords(2) <
-          @HOST_TTY
-        > @prevwords(2)
-      @endif
-    )
-  @nextword
-
-  @mem_ptr_fill_banks(@prevwords(2))
-
-  // Filling ptr lane up to the needed cell
-  @prevword
-  @mem_ptr_fill(@prevwords(3))
-  @nextwords(3)
-
-  // clear mem
-  @prevword
-  @goto_start
-  @goto_ptr_end
-    @lane(@L_RAM, @clear)
-
-  @prevword
-  @goto_ptr_start
-  @nextword
-  @goto_ip_word
-
-  // memset
-  @prevword
-  @lane(@L_SA,
-    @times(
-      @lane_end(@L_SA)
-
-      @goto_start
-      @goto_ptr_end
-        @lane(@L_RAM, @inc(1))
-        @prevword
-      @goto_ptr_start
-      @nextword
-      @goto_ip_word
-
-      @prevword
-      @lane_start(@L_SA)
-    )
-  )
-
-  // A host sees the completed store, never its intermediate clear/increments.
-  {if(#HOST_MODE, @notify_host_store, @nop)}
-
-  @prevwords(3)
-  @lane(@L_SB,
-    @if
-      @lane_end(@L_SB)
-      @goto_start
-        @lane(@L_RAM, @nextword @clear @inc(1) @prevword)
-      @nextword
-      @goto_ip_word
-      @prevwords(3)
-      @lane_start(@L_SB)
-    @endif
-  )
-  @nextwords(2)
-
-  @goto_start
-  @ptr_cleanup
-  @nextword
-  @goto_ip_word
+  @fetch_from_register(1)
+  @capture_memory_address
+  @cpu_capture_A(@prevword, 61)
+  @prevword @lane(@L_SA, @clear) @goto_start
+  @cpu_ram_store
+  {if(#ENABLE_IRQ, @cpu_irq_store, {repeat(0, +)})}
+  @nextword @goto_ip_word
 }
-
-#define notify_host_store {
-  @goto_start
-  @goto_ptr_end
-  @lane(@L_RAM, @HOST_STORE)
-  @prevword @goto_ptr_start @nextword @goto_ip_word @prevword
-}
-
 #define ins_load {
-  @prevwords(2)
-  @mem_ptr_fill_banks(@prevwords(2))
-
-  // Filling ptr lane up to the needed cell
-  @prevword
-  @mem_ptr_fill(@prevwords(3))
-  @nextwords(3)
-
-  // memget
-  @prevword
-  @goto_start
-  @goto_ptr_end
-
-  @lane(@L_RAM,
-    @HOST_LOAD
-    // Duplicate RAM into scratch A/B, then restore RAM from B. Only the
-    // scratch-A copy is consumed below; repeated LOADs preserve the source.
-    [->+>+<<] >> [-<<+>>] <<
-  )
-
-  @lane(@L_SA,
-    @times(
-      @lane_end(@L_SA)
-
-      @prevword @goto_ptr_start
-
-      @nextword @nextword
-      @goto_ip_word
-      @lane(@L_SB, @inc(1))
-      @prevword
-      @goto_start
-
-      @goto_ptr_end
-      @lane_start(@L_SA)
-    )
-  )
-
-  @goto_start
-  @ptr_cleanup
+  @capture_memory_address
+  @prevword @goto_start @cpu_ram_load
+  // The load leaves its copied value in START at word one.
   @nextword
-  @goto_ip_word
+  [ @carry_start_to_ip [->>>>>>+<<<<<<] ]
+  @prevword @goto_start @nextword @goto_ip_word
 }
 
 // MARK: --------Instructions end --------
 
-// MARK: -- Bin ops
-#define bit_and {
-  @lane(@L_SA,
-    [->+<]>+[-<+>]<
-    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(2, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
-  )
-  @lane(@L_SB, [-<+>]) // copy b to a
-}
-
-#define bit_or {
-  @lane(@L_SA,
-    [->+<]>+[-<+>]<
-    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(3, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
-  )
-
-  @lane(@L_SB, [-<+>])
-}
-
-#define bit_xor {
-  @lane(@L_SA,
-    [->+<]>+[-<+>]<
-    @switch(3, @default, @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(3, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(2, @set_lane(@L_SB, 1), @lane_end(@L_SA), @lane_start(@L_SA))
-    @case(1, @clear, @lane_end(@L_SA), @lane_start(@L_SA))
-  )
-  @lane(@L_SB, [-<+>])
-}
-
-#define POWERS_OF_2 {1, 2, 4, 8, 16, 32, 64, 128, 256, 512, 1024, 2048, 4096, 8192, 16384, 32768}
-
-// MARK: -- Helpers
+// MARK: -- Fast-lane helpers
 #define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
 #define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)
 
-#define set_bit_1(lane_start, lane_end) {
-    lane_end
-    @goto_zero_right_lane
-    lane_start
-    +
-    lane_end
-    @prevword
-    @clear
-    @prevword
-    @goto_zero_left_lane
-    lane_start
-    @nextwords(2)
-}
-
-#define set_bit_0(lane_start, lane_end) {
-    lane_end
-    @goto_zero_right_lane
-    @prevword
-    @clear
-    @prevword
-    @goto_zero_left_lane
-    lane_start
-    @nextwords(2)
-}
-
-#define sb0a @set_bit_0(@lane_start(@L_SA), @lane_end(@L_SA))
-#define sb1a @set_bit_1(@lane_start(@L_SA), @lane_end(@L_SA))
-
-#define sb0b @set_bit_0(@lane_start(@L_SB), @lane_end(@L_SB))
-#define sb1b @set_bit_1(@lane_start(@L_SB), @lane_end(@L_SB))
-
-// TODO: Think if this is really necessary.
-#define scratch_lane(n) {if(n, @lane_start(@L_SA), @lane_start(@L_SB))}
-#define scratch_lane_end(n) {if(n, @lane_end(@L_SA), @lane_end(@L_SB))}
-
-#define sA 1
-#define sB 0
-
-#define set_next_bit(lane, bit) {if(lane, {if(bit, @sb1a, @sb0a)}, {if(bit, @sb1b, @sb0b)})}
-
-#define set_and_nextword(v) @set(v) @nextword
-
-#define b2d_add_dec {
-  @lane(#L_SB,
-    @times(
-      @lane_end(#L_SB)
-      @set(1)
-      @goto_zero_left_lane
-      @lane(#L_SA, @inc(1))
-      @nextword
-      @goto_zero_right_lane
-      @prevword
-      @lane_start(#L_SB)
-    )
-  )
-}
-
-#define b2d_skip_bit @lane(@L_SB, @clear)
-
-// Division layout is n, 0, d, 0, 0, 0, 0
-// Result layout is >0, n, d-n%d, n%d, n/d
-#define divmod [-@nextword+@nextword-[@nextword+@nextwords(2)]@nextword[+[-@prevword+@nextword]@nextword+@nextwords(2)]@prevwords(6)]
-
-// Result will be stored in scratch lane 16 cells starting from current_word + 9
-#define dec2bin(sl) {
-  @prefill_fastlane(24)
-  @scratch_lane(sl)
+// Copy a scratch-A operand into persistent CPU state without consuming it.
+// All captures finish at the current opcode and leave lane zero clear.
+#define cpu_capture_A(offs, word) {
+  @prevword @goto_start @nextwords(word) @lane(@L_REG, @clear)
+  @prevwords(word) @nextword @goto_ip_word
+  offs @lane(@L_SA, [-<<<<<+>>>>>>+<] >[-<+>]<)
   [
-  @nextwords(2)
-  @set(2)
-  @prevwords(2)
-  @divmod
-  @nextword @clear
-  @nextword @clear
-  @nextword
-  +
-  @switch(2, @default, @prevword, @nextword)
-  @case(2, @set_next_bit(sl, 1), @prevword, @nextword)
-  @case(1, @set_next_bit(sl, 0), @prevword, @nextword)
-  @nextword
-  @move_l_n(4)
+    @carry_start_to_first_word
+    [- @prevword @nextwords(word) @lane(@L_REG, +) @prevwords(word) @nextword]
   ]
-  @scratch_lane_end(sl)
-  @clear_fastlane(24)
-}
-
-#define b2d_setup {
-  @prefill_fastlane(24)
-  @nextwords(10)
-  @scratch_lane(@sB)
-  {for(v in {reverse(@POWERS_OF_2)}, @set_and_nextword(v))}
-  @prevword
-  @scratch_lane_end(@sB)
-}
-
-#define b2d_cleanup @goto_zero_left_lane @clear_fastlane(24)
-
-// bin2dec requires binary value to be in sA, and uses sB and lane 0 as helper lanes
-#define bin2dec {
-  @b2d_setup
-  @scratch_lane(@sB)
-  @while(
-    @prev(1)
-    @inc(1)
-    @switch(2, @default, @scratch_lane_end(@sA), @scratch_lane(@sA))
-      @case(2, @b2d_add_dec, @scratch_lane_end(@sA), @scratch_lane(@sA))
-      @case(1, @b2d_skip_bit, @scratch_lane_end(@sA), @scratch_lane(@sA))
-    @prevword
-    @next(1)
-  )
-  @scratch_lane_end(@sB)
-  @b2d_cleanup
+  @prevword @goto_start @nextword @goto_ip_word
+}
+#define cpu_capture_code(offs, back, word) {
+  offs @copy_value_to_A back
+  @cpu_capture_A(offs, word)
+  offs @lane(@L_SA, @clear) back
+}
+#define cpu_capture_words {
+  @cpu_capture_code(@prevword, @nextword, 58)
+  @cpu_capture_code(@prevwords(2), @nextwords(2), 59)
+  @cpu_capture_code(@prevwords(3), @nextwords(3), 60)
+}
+// Reuse the existing physical bank seek, leaving all ordinary registers intact.
+#define cpu_reseek {
+  @prevword @goto_start @nextwords(56) @lane(@L_REG, @clear)
+  @prevwords(56) @nextword @goto_ip_word
+  @copy_register_to_ip_B(@goto_PCB, @prevwords(2))
+  @copy_register_to_ip_B(@goto_PC, @prevwords(3))
+  @_jump_to_bank_addr
 }
-
-// TODO: NEVER! NEVER CALL THIS ONE DIRECTLY WITHOUT
-// CHECKING THAT B IS 0!
-#define _cmp_unsigned_neq_lt {
-  <
-  @nextword
-  @move_r_n(4)
-  @prevwords(4)
-  >[-<+>]<
-
-  @move_r_n(3)
-  // Careful here — this will never run if b is 0.
-  [-[@nextword-[@prevword @prevword-@prevword]@prevword[-]@nextwords(2)+@nextword @prevwords(3)]@nextword @clear @nextwords(2)]
-  @prevword @move_l_n(5)
-
-  @prevword
-  >
+#define cpu_system(handler) {
+  @cpu_capture_words
+  @prevword @goto_start handler @nextword @goto_ip_word
 }
-
-#define _cmp_unsigned_lt { // TODO: Replace with @lt
-// Requires [0, 0, 0, b, a, 0, 0]
-  @lane(#L_SA,
-
-    // If one of them is zero, then the other one is zero too.
-    // So we can just gtfo.
-    // Let's copy b to scratch
-    >
-    [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_r_n(2)
-    <
-    @prevword
-
-    [->-<]+>[<->[-]]< // What the fuck is this sorcery?
-    +
-    // Now, if b was equal to 0, we stand at 2. Otherwise at 1.
-    @switch(2, @default, >, <)
-      @case(2, @nextword @clear < @clear > @prevword, >, <) // Both were 0, gtfo
-      @case(1, @_cmp_unsigned_neq_lt, >, <) // They were not, compare
-    @nextword
-
-  )
+#define ins_iret {
+  @prevword @goto_start @cpu_iret @nextword @goto_ip_word
+  @cpu_reseek @set_noinc_pc_flag
 }
+#define loadc @ophandler(@cpu_system(@cpu_loadc))
+#define storc @ophandler(@cpu_system(@cpu_storc))
+#define csrr @ophandler(@cpu_system(@cpu_csrr))
+#define csrw @ophandler(@cpu_system(@cpu_csrw))
+#define iret @ophandler(@ins_iret)
 
 // MARK: ------ Opcode Handlers ---------
@@ -1678,4 +1219,5 @@
 {if(#PROGRAM_WORDS, {repeat(#PROGRAM_WORDS, @clear @prevword)}, @clear_to_zero_left_lane @nextword)}
 @set(#STATE_RUNNING)
+@cpu_boot
 
 // MARK: -- Main loop
@@ -1691,4 +1233,14 @@
 // MARK: ---- Executor
 #define execute {
+  {if(#ENABLE_IRQ,
+    @cpu_irq_boundary
+    @nextwords(56) @lane(@L_REG,
+      @if
+        @lane_reg_end @prevwords(56) @nextword @goto_ip_word
+        @cpu_reseek
+        @prevword @goto_start @nextwords(56) @lane_reg
+      @endif
+    ) @prevwords(56)
+  , {repeat(0, +)})}
   @nextword
 
@@ -1699,6 +1251,11 @@
 
     // MARK: ------- Opcode Switch
-    @switch(33, @default, >, <)
-      @opcase(#OP_NOP,    @opnop )
+    @switch(38, @default, >, <)
+      @opcase(#OP_NOP, @opnop)
+      @opcase(#OP_CSRW, {if(#ENABLE_IRQ, @csrw, @ophandler(@prevword @goto_start @cpu_irq_disabled @nextword @goto_ip_word))})
+      @opcase(#OP_CSRR, {if(#ENABLE_IRQ, @csrr, @ophandler(@prevword @goto_start @cpu_irq_disabled @nextword @goto_ip_word))})
+      @opcase(#OP_IRET, {if(#ENABLE_IRQ, @iret, @ophandler(@prevword @goto_start @cpu_irq_disabled @nextword @goto_ip_word))})
+      @opcase(#OP_STORC, @storc)
+      @opcase(#OP_LOADC, @loadc)
 
       @opcase(#OP_MODI,   @modi )
@@ -1747,3 +1304,4 @@
   // Every guest instruction preserves the architectural zero register.
   @nextword @lane(@L_REG, @clear) @prevword
+  {if(#ENABLE_IRQ, @cpu_timer_tick, {repeat(0, +)})}
 }
````

Complete:

````brainfuck
// Pefectly Engineered Nonstandard Instruction Set v1.0

// MARK: ------------- START -------------

#define DEBUG 0
// Opt in to exact instruction-boundary IRQ/timer accounting.
#define ENABLE_IRQ 0

#define BRK_IF_DEBUG {if(#DEBUG, $, @nop)}
#define HOST_MODE 0
#define HOST_LOAD @nop
#define HOST_STORE @nop
#define HOST_TTY @print
#define HOST_BREAK $
#define ENTRY_POINT 0
#define ENTRY_BANK 0
#define PROGRAM_WORDS 0

#define PROGRAM {
⋯⋯⋯⋯⋯⋯ the assembled program goes between the two files ⋯⋯⋯⋯⋯⋯

}

// MARK: ----------- CODE END ----------













#define FALSE 0
#define TRUE  1

#define ENDL 0xA

#define clear [-]
#define inc(n) {repeat(n, +)}
#define dec(n) {repeat(n, -)}
#define next(n) {repeat(n, >)}
#define prev(n) {repeat(n, <)}
#define nop +-
#define print .

#define set_int_max @clear -


// Aliases for readability
#define right(n) @next(n)
#define left(n) @prev(n)

#define set(n) @clear @inc(n)

// If current cell is non-zero, clear then execute
#define if [ @clear
#define endif ]

// While current cell is non-zero
#define while(code) [code]
#define times(code) [- code]

// Basic loop n times

#define default [@clear]
#define switch(n_branches, default, flag, x) flag @clear+ x {repeat(n_branches, [-)} default
#define case(n, code, flag, x) flag [@clear code] x ]

// ===== DEBUG HELPERS =====

// Create a "breakpoint" (infinite loop)
#define break @clear @inc(1) [$]
#define halt @break

// MARK: ----- Lane Constants

#define STATE_SETUP   3
#define STATE_RUNNING 2
#define STATE_HALT    1

#define BANK_SIZE 64000 // should be 65535, BUT 8*0xffff = A LOT OF CELLS, let's wait for the perf improvement of the tape UI
#define CMD_SIZE 4

#define LANES_COUNT 8

#define L_START 0

#define L_REG 1

#define L_POINTER 2

#define L_CODE 3
#define L_RAM 4

#define L_SCRATCH_A 5
#define L_SCRATCH_B 6

// Shorter aliases
#define L_SA @L_SCRATCH_A
#define L_SB @L_SCRATCH_B
#define L_PTR @L_POINTER
#define L_MEM @L_RAM

// FASTLANE is always the last lane, marking the range between start and instruction pointer

// MARK: ----- Opcode Constants
#define cmd_halt @halt

#define T_OP  0
#define T_VAL 1

#define OP_HALT 0
#define OP_NOP  0x42

#define OP_ADD  0x1
#define OP_SUB  0x2
#define OP_AND  0x3
#define OP_OR   0x4
#define OP_XOR  0x5
#define OP_SL   0x6 // Bit Shift Left
#define OP_SR   0x7 // Bit Shift Right
#define OP_SLT  0x8 // Set Less Than signed
#define OP_SLTU 0x9 // Set Less Than unsigned

#define OP_ADDI 0xA
#define OP_ANDI 0xB
#define OP_ORI  0xC
#define OP_XORI 0xD
#define OP_LI   0xE
#define OP_SLLI 0xF
#define OP_SRLI 0x10

#define OP_LOAD 0x11

#define OP_STOR 0x12

#define OP_JAL  0x13
#define OP_JALR 0x14

#define OP_BEQ  0x15
#define OP_BNE  0x16
#define OP_BLT  0x17
#define OP_BGE  0x18

#define OP_BRK  0x19

#define OP_MUL  0x1A
#define OP_DIV  0x1B
#define OP_MOD  0x1C

#define OP_MULI  0x1D
#define OP_DIVI  0x1E
#define OP_MODI  0x1F
#define OP_LOADC 0x20
#define OP_STORC 0x21
#define OP_IRET  0x22
#define OP_CSRR  0x23
#define OP_CSRW  0x24

// MARK: ----- Register Constants
#define REG_ZONE_W  36
#define REG_ZONE_CW 9

#define R0   0

#define PC   1
#define PCB  2

#define RA   3
#define RAB  4

#define RV0   5
#define RV1   6

#define A0   7
#define A1   8
#define A2   9
#define A3   10

#define X0   11
#define X1   12
#define X2   13
#define X3   14

#define T0   15
#define T1   16
#define T2   17
#define T3   18
#define T4   19
#define T5   20
#define T6   21
#define T7   22

#define S0   23
#define S1   24
#define S2   25
#define S3   26

#define SC   27

#define SB   28
#define SP   29

#define FP   30
#define GP   31

#define R1  #PC
#define R2  #PCB
#define R3  #RA
#define R4  #RAB
#define R5  #RV0
#define R6  #RV1
#define R7  #A0
#define R8  #A1
#define R9  #A2
#define R10 #A3
#define R11 #X0
#define R12 #X1
#define R13 #X2
#define R14 #X3
#define R15 #T0
#define R16 #T1
#define R17 #T2
#define R18 #T3
#define R19 #T4
#define R20 #T5
#define R21 #T6
#define R22 #T7
#define R23 #S0
#define R24 #S1
#define R25 #S2
#define R26 #S3
#define R27 #SC
#define R28 #SB
#define R29 #SP
#define R30 #FP
#define R31 #GP


// MARK: -- Memory mapping
#define OUT      0x00
#define OUT_FLAG 0x01

// MARK: -- Lane Operations

#define nextword @next(#LANES_COUNT)
#define prevword @prev(#LANES_COUNT)
#define lane_start(n) @next(n)
#define lane_end(n) {repeat(n, <)}

#define nextwords(n) {repeat(n, @nextword)}
#define prevwords(n) {repeat(n, @prevword)}

#define lane_reg @lane_start(@L_REG)
#define lane_reg_end @lane_end(@L_REG)

#define lane(lane, code) @lane_start(lane) code @lane_end(lane)

#define fastlane @nextword <
#define fastlane_end > @prevword

#define fl(code) @fastlane code @fastlane_end

#define gtnzll(n) +[@left(n)[@right(n)-]@right(n)[-@left(n)+@right(n)]@left(n)]@left(n)
#define gtnzrl(n) +[@right(n)[@left(n)-]@left(n)[-@right(n)+@left(n)]@right(n)]@right(n)

#define gtzll(n) [@left(n)]
#define gtzrl(n) [@right(n)]

#define goto_nonzero_left_lane @gtnzll(@LANES_COUNT)
#define goto_nonzero_right_lane @gtnzrl(@LANES_COUNT)

#define goto_zero_left_lane @gtzll(@LANES_COUNT)
#define goto_zero_right_lane @gtzrl(@LANES_COUNT)

#define clear_to_zero_left_lane [-@left(@LANES_COUNT)]

// MARK: -- Movement Helpers

#define set_lane(lane, v) @lane(lane, @set(v))

#define instr(instrs) @nextwords(3) instrs @nextwords(5)

#define _instr(value, ftl) + @lane(@L_CODE, @set(value)) @fl(@set(ftl)) @prevword
#define i1(value) @_instr(value, 1)
#define i0(value) @_instr(value, 0)

#define move_to(dest, source) [-dest+source]dest

#define move_l @move_to(@prevword, @nextword)
#define move_r @move_to(@nextword, @prevword)

#define move_l_n(n) @move_to(@prevwords(n), @nextwords(n))
#define move_r_n(n) @move_to(@nextwords(n), @prevwords(n))

#define goto_start_slow @goto_nonzero_left_lane
#define goto_start @fl(@goto_zero_left_lane)

// To make sure it always works: go to start, and then go to IP from the left
#define goto_ip_word @goto_start @nextword @fl(@goto_zero_right_lane)
#define goto_ip_left @fl(@goto_nonzero_left_lane @nextword)

// MARK: -- IP movement and prg flow

#define skip_mmapped @lane(#L_MEM, @nextwords(2))

#define set_noinc_pc_flag {
  @prevword
  @goto_start
  @lane(@L_SA, @set(1))
  @nextword
  @goto_ip_word
}

// Requires to be on IP
#define move_ip_next_command {
  @prevword
  @goto_start
  @lane(@L_SA,
    // A taken branch already positioned the fast lane and PC. Consume its
    // no-increment flag without temporarily decrementing/wrapping PC.
    >+< @times(>-<) >
    @if
      @lane_end(@L_SB)
      @advance_pc_and_ip
      @goto_start @lane_start(@L_SB)
    @endif
    <
  )
  @nextword @goto_ip_word @prevword
}

// RVM permits raw PC >= BANK_SIZE after jumps/branches. An ordinary advance
// resets PC and increments PCB whenever old PC + 1 >= BANK_SIZE. Compare before
// incrementing so PC=65535 also rolls over correctly with 16-bit BF cells.
#define advance_pc_and_ip {
  @goto_PC @lane_reg_end @copy_reg_to_A_via_B
  @prevword @lane(@L_SA, @set(@BANK_SIZE) -) @nextword
  @lane(@L_SA,
    // PC=65535 is unconditionally an overflow. For other values, retain the
    // comparison result in the now-clear state flag while leaving this loop.
    +[
      - @lt
      @move_to(@prevwords(2), @nextwords(2)) @nextwords(2)
    ]
    @prevword @clear @prevword
    @move_to(@nextwords(2), @prevwords(2))
    >+<
    @if
      // PC < BANK_SIZE-1: the next instruction is physically adjacent.
      >-< @lane_end(@L_SA)
      @lane(@L_REG, +)
      @goto_ip_word @fl({repeat(@CMD_SIZE, +@nextword)})
      @prevword @goto_PC @lane_reg_end @lane_start(@L_SA)
    @endif
    >
    @if
      // Re-seek even if the raw PC was already beyond this bank. Advancing
      // only the physical marker would disagree with the register pair.
      @lane_end(@L_SB)
      @lane(@L_REG, @clear @nextword + @prevword)
      @goto_ip_word
      @copy_register_to_ip_B(@goto_PCB, @prevwords(2))
      @_jump_to_bank_addr
      @prevword @goto_PC @lane_reg_end @lane_start(@L_SB)
    @endif
    <
  )
}

// MARK: -- PTR ops

#define goto_ptr_start @lane(@L_POINTER, @goto_zero_left_lane)
#define goto_ptr_end @lane(@L_POINTER, @goto_zero_right_lane)

#define ptr_cleanup {
  @lane(@L_POINTER,
    @goto_zero_right_lane
    @prevword
    [-@prevword]
  )
}

// MARK: -- Registers Movement
// TODO: Make these conform to "all goto ops go to word n lane L_START"
#define goto_PC @goto_start @lane_reg {repeat(@PC, @nextword)} @nextword
#define goto_PCB @goto_start @lane_reg {repeat(@PCB, @nextword)} @nextword

#define _inc_and_copy_pc_ra {
   >+<
   @_copy_pc_ra
   >-<
}

#define _copy_pc_ra {
  @copy_reg_to_A_via_B

  @nextwords(2)
  @lane(@L_REG, @clear)
  @prevwords(2)

  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @nextwords(2)
      @lane_reg
      +
      @lane_reg_end
      @prevwords(2)
      @lane_start(@L_SA)
    )
  )
}

// MARK: -- Scratch ops
#define copy_to_A [->>+>+<<<] >>> [-<<<+>>>] <<<
#define copy_to_B [->>+>+<<<] >> [-<<+>>] <<

#define copy_value_to_A @lane(@L_CODE, @copy_to_A)
#define copy_value_to_B @lane(@L_CODE, @copy_to_B)

#define copy_reg_to_A_via_B @lane(@L_REG, [->>>>+>+<<<<<] >>>>> [-<<<<<+>>>>>] <<<<<)

// MARK: -- Registers fetch
// Carry a whole value through lane zero. The fast-lane sentinel stops the
// leftward walk at word one, so the CPU run-state at word zero is untouched.
// Each hop is a local affine transfer; no value-sized loop contains a scan.
#define carry_start_to_first_word {
  @prevword
  @fl([
    @fastlane_end @nextword @move_l @prevword @fastlane
  ])
  @nextword
}
#define carry_start_to_ip {
  @fl([ @fastlane_end @move_r @fastlane ])
}

// Consume the selector in scratch A, leaving the head on the selected word.
#define mark_register {
  @lane(@L_SA, [-<<<<<+>>>>>])
  [
    @carry_start_to_first_word
    [ - @lane(@L_PTR, +) @move_r ]
  ]
  @goto_marked_register
}

#define goto_marked_register {
  @goto_start @nextword @goto_ptr_end
}

#define move_register_to_ip_sA(n) {
  // Copy REG to START, restoring REG through the adjacent scratch-A cell.
  @lane(@L_REG, [-<+>>>>>+<<<<] >>>> [-<<<<+>>>>] <<<<)
  // Zero sources need no transport. Cleanup accepts either the selected
  // register or the opcode as its starting word.
  [
    @carry_start_to_ip
    [- @prevwords(n) @lane(@L_SA, +) @nextwords(n)]
  ]
}

#define fetch_from_register(n) {
  @prevwords(n) @copy_value_to_A
  @mark_register
  @move_register_to_ip_sA(n)
  @fetch_register_cleanup
}

#define fetch_register_cleanup {
  @prevword @goto_start @nextword @ptr_cleanup
  @nextword @goto_ip_word
}

#define clear_and_mark_destination_register {
  @prevword @copy_value_to_A
  @mark_register
  @lane(@L_REG, @clear)
  @goto_ip_word
}

#define move_result_to_destination_register {
  @lane(@L_SB, [-<<<<<<+>>>>>>])
  // The destination is already clear, so a zero result needs no walk.
  [
    @carry_start_to_first_word
    @lane(@L_PTR, [ @lane_end(@L_PTR) @move_r @lane_start(@L_PTR) ])
    [->+<]
    @goto_ip_word
  ]
}

#define reset_register_mark {
  @prevword @goto_start @nextword @ptr_cleanup
  @nextword @goto_ip_word
}

// MARK: -- math and logic

#define eq(tox, toy) [-toy-tox]+toy[tox-toy[-]] tox
#define not(totemp, tox) - [totemp-tox-] totemp[tox+totemp-] tox
#define neq(tox, toy) @eq(tox, toy) @not(tox, toy)

// Unsigned x < y, consuming both operands and returning the result at x.
// Scratch-A words: [0, y, >x, 0]; the next word's scratch-B marker is cleared.
// The scan increments x before counting down. Guard its wrapping maximum:
// maximum < y is always false, including when y is also maximum. The first
// scratch-A word holds the result only after the scan has finished using it.
#define lt {
  +[
    - @_lt_nonmaximum
    @move_to(@prevwords(2), @nextwords(2)) @nextwords(2)
  ]
  @nextword > @clear < @prevword
  @prevword @clear @prevword
  @move_to(@nextwords(2), @prevwords(2))
}

// x must not be the maximum cell value. A maximum y is safe: its increment
// wraps to zero, and its first decrement restores the full countdown range.
#define _lt_nonmaximum {
  @nextword > + < @prevword
  +@prevword+@nextword

  [-@prevword-[@prevword]@nextword @nextword]

  >[-
       // BLOCK (a>=b)
      < @prevword @set(0) @nextword >
  ]

  @nextword[-
       // BLOCK(a<b)
    < @prevwords(2) - @nextword @set(1) @nextwords(2) >
  ]

  @prevword @clear @prevword < @prevword @clear @nextword


}

// MARK: -- simple_register_op

#define two_registers_op(op) {
    @fetch_from_register(2)
    @fetch_from_register(3)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define two_registers_op_no_set(op) {
    @fetch_from_register(2)
    @fetch_from_register(3)
    op
}

#define two_registers_branch_op(op) {
  @fetch_from_register(1)
  @fetch_from_register(2)
  op
}

#define one_register_op(op) {
    @fetch_from_register(2)
    // Load immediate
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define ins_li {
    // Preserve the code operand and move its copy directly into the result
    // cell. LI needs no decimal/binary conversion or bitwise operation.
    @prevwords(2)
    @copy_value_to_B
    @lane(@L_SB,
      @move_to(@nextwords(2), @prevwords(2))
    )
    @clear_and_mark_destination_register
    @move_result_to_destination_register
    @reset_register_mark
}

#define no_register_imm2_op(op) {
    // Load immediate
    @prevwords(2)
    @copy_value_to_A
    @nextwords(2)
    @prevwords(3)
    @copy_value_to_A
    @nextwords(3)
    op
}

// MARK: ------------ ALU ops ------------
// Result is stored in sB of the IP word

#define alu_add {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [-@nextword+@prevword]
    @nextword
    @move_to(@nextword @nextword >, < @prevword @prevword)
    <
  )
}

#define alu_sub {
  @prevword @prevword @prevword
  @lane(@L_SA,
    [@nextword-@prevword>+<-]
    >[<+>-]<
    @clear
    @nextword
    @move_r
    @nextword
    @clear
    @prevword
    @move_r
    [->+<]
  )
}

// Local generated ALU routines share the original operand/result convention.
#define alu_mod @prevwords(3) @cpu_alu_mod @nextwords(3)
#define alu_div @prevwords(3) @cpu_alu_div @nextwords(3)

#define alu_mul {
  @prevword @prevword
  @lane(@L_SA,
   [>+<-]
   >
   [
     @prevword < [@nextword+@prevword > + < -]>[<+>-]
     @nextword -
   ]

   < @prevword @clear @nextword

   @move_to(@nextwords(2) >, < @prevwords(2))  <
  )
}

#define alu_and @prevwords(3) @cpu_alu_and @nextwords(3)
#define alu_or  @prevwords(3) @cpu_alu_or @nextwords(3)
#define alu_xor @prevwords(3) @cpu_alu_xor @nextwords(3)
#define alu_sl  @prevwords(3) @cpu_alu_sl @nextwords(3)
#define alu_sr  @prevwords(3) @cpu_alu_sr @nextwords(3)

#define alu_slt {
  // Unsigned comparison is the same as signed minus bias

  @prevwords(1)

  @lane(@L_SA,
    @set(0x8000)
    >
    @set(0x8000)

    [-<@prevword-@nextword>]
    <
    [-@prevwords(2)-@nextwords(2)]

    @prevword

    @lt

    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )
}

#define alu_sltu {
  @lane(@L_SA,
    // // [0, y, >x, [0, 1]]
    @prevword > @set(1) < @prevword

    @lt

    @move_to(@nextwords(2) >, < @prevwords(2)) <
  )

  @lane(@L_SA, [->+<])
}

// MARK: ---------- ALU ops end ----------

// MARK: ---------- Instructions ---------

#define _copy_fastlane_to_ptr {
  @prevword
  @fl(
    [
      @fastlane_end
      @lane(@L_PTR, +)
      @fastlane
      @prevword
    ]
  )

  @nextword
  @goto_ptr_end
}

#define _jump_to_bank_addr {
  // START JTADDR, addr is word[-2] for BANK, word[-3] for ADDR
  // 1. Copy fastlane to PTR. Now fastlane can be freely changed
  @_copy_fastlane_to_ptr

  // Now we want to fill fastlane with REG_ZONE + new PCB * BANK_SIZE * CMD_SIZE + PC
  @prevword
  @fl([-@prevword])

  @fl(@prefill_fastlane(@REG_ZONE_W))

  @nextword
  @goto_ptr_end

  @prevwords(2)
  @lane(@L_SB,
    // Do not multiply PCB*BANK_SIZE*CMD_SIZE in a 16-bit cell: the result
    // can exceed 65535. Nested loops extend the physical fast lane instead.
    @times(
      {repeat(@CMD_SIZE,
        @nextword @set(@BANK_SIZE)
        @times(
          @lane_end(@L_SB) @goto_ptr_start
          @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)
          @nextword @goto_ptr_end @prevword @lane_start(@L_SB)
        )
        @prevword
      )}
    )
  )

  @prevword

  @lane(@L_SB,
    @nextwords(2)
      @set(@CMD_SIZE)
    @prevwords(2)

    // So now, @CMD_SIZE * PC + 1 times we need to :
    @nextwords(2)
    @times( // @CMD_SIZE times
      // Copy PC to sA
      @prevwords(2)
      [-<+@nextword+@prevword>]
       <@nextword
      [->@prevword+@nextword<]
      @prevword>

      @times( // PC times
        @lane_end(@L_SB)
        @goto_ptr_start

        @nextword @fl(@goto_zero_right_lane + @goto_zero_left_lane)

        @nextword
        @goto_ptr_end
        @prevwords(3)
        @lane_start(@L_SB)
      )

      <[->+<]>
      @nextwords(2)
    )

    @prevwords(2)
    @clear
    @nextwords(2)
  )

  @goto_ptr_start
  @nextword
  @ptr_cleanup
  @nextword
  @goto_ip_word

  @fl({repeat(4, @set(1) @nextword)})
  @prevword
  @fl(@clear) // We need 0 in the last fastlane pos
}

// Move a branch's fast-lane boundary by a count of instructions carried in
// the pointer lane. Every iteration consumes one instruction and transfers
// the remaining count to the next boundary; all pointer cells end at zero.
// Unlike a full bank seek, only the changed suffix of the fast lane is touched.
#define _branch_forward {
  [
    -
    @next(5) + @nextword + @nextword + @nextword + @nextword @prev(5)
    @prevwords(4) [-@nextwords(4)+@prevwords(4)] @nextwords(4)
  ]
}

#define _branch_backward {
  [
    -
    @next(5) @prevword @clear @prevword @clear @prevword @clear @prevword @clear @prev(5)
    @nextwords(4) [-@prevwords(4)+@nextwords(4)] @prevwords(4)
  ]
}

// A conditional branch preserves PCB, including when its signed displacement
// wraps the raw 16-bit PC or leaves PC >= BANK_SIZE. Compare old/new raw PCs
// to choose physical direction; their unsigned difference is at most 65535.
// Inputs: old PC in word[-4].SA, target PC in word[-3].SB; architectural PC
// is already updated. PCB is unchanged and need not be fetched or copied.
#define _branch_to_same_bank {
  @prevwords(3) @lane_start(@L_SB)
  // Consume target into comparison operand and wrapping delta accumulator.
  [-@prevwords(2)<+>@prevword+@nextwords(3)]
  @prevword <
  // Retain old PC while subtracting it from delta, using word[-3].SA.
  [-@prevwords(2)>-<@nextwords(3)+@prevword]
  @nextword [-@prevword+@nextword] @prevword
  @lt
  >+<
  @if
    >-< @lane_end(@L_SA) @nextwords(4)
    @prevwords(6) @lane_start(@L_SB)
    [-@nextwords(6)<<<<+>>>>@prevwords(6)] @nextwords(6) <<<<
    @_branch_forward
    @lane_end(@L_PTR) @prevwords(4) @lane_start(@L_SA)
  @endif
  >
  @if
    @lane_end(@L_SB) @nextwords(4)
    @prevwords(6) @lane_start(@L_SB)
    [-@nextwords(6)<<<<->>>>@prevwords(6)] @nextwords(6) <<<<
    @_branch_backward
    @lane_end(@L_PTR) @prevwords(4) @lane_start(@L_SB)
  @endif
  < @lane_end(@L_SA) @nextwords(4)
}

// Preserve a register in an unused scratch-B cell at the current instruction.
// goto_reg must finish in L_REG; offs selects a word relative to the opcode.
#define copy_register_to_ip_B(goto_reg, offs) {
  @prevword goto_reg @lane_reg_end
  @copy_reg_to_A_via_B
  @lane(@L_SA,
    @times(
      @lane_end(@L_SA)
      @goto_ip_word offs @lane(@L_SB, +)
      @prevword goto_reg @lane_reg_end @lane_start(@L_SA)
    )
  )
  @goto_ip_word
}

#define link_return_address {
  // Snapshot PCB before writing rd: rd itself may be PCB or RAB.
  // word[-1].SB is used while marking rd; word[-4].SB stays untouched.
  @copy_register_to_ip_B(@goto_PCB, @prevwords(4))
  @copy_register_to_ip_B(@goto_PC, @nop)
  @lane(@L_SB, +)
  @clear_and_mark_destination_register
  @move_result_to_destination_register
  @reset_register_mark

  // The link pair is (rd, RAB), with the saved PCB winning if rd == RAB.
  @prevword @goto_PCB @nextwords(2) @clear @lane_reg_end
  @goto_ip_word @prevwords(4)
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @goto_PCB @nextwords(2) + @lane_reg_end
      @goto_ip_word @prevwords(4) @lane_start(@L_SB)
    )
  )
  @nextwords(4)
}

#define ins_jal {
  // rd == R0 is a non-linking jump. JALR operands were already fetched, so
  // writing an aliased link destination cannot change the snapshotted target.
  @prevword
  @copy_value_to_A
  @lane(@L_SA,
    @if
      @lane_end(@L_SA) @nextword
      @link_return_address
      @prevword @lane_start(@L_SA)
    @endif
  )
  @nextword
  @prevwords(2)
  @lane(@L_SA, // First op param is BANK
    [->+@nextwords(2)+@prevwords(2)<]@nextwords(2)
  )

  // TODO: Candidate for "set pcb"
  @prevword
  @goto_start
  @goto_PCB @clear
  @lane_reg_end
  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @goto_PCB
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  @prevwords(3)
  @lane(@L_SA, // Second op param is ADDR
    [->+@nextwords(3)+@prevwords(3)<]@nextwords(3)
  )

  // TODO: Candidate for "set pc"
  @prevword
  @goto_start
  @nextword

  @goto_PC @clear
  @lane_reg_end

  @goto_ip_word
  @lane(@L_SB,
    @times(
      @lane_end(@L_SB)
      @prevword
      @goto_start
      @nextword @goto_PC
      +
      @lane_reg_end
      @goto_ip_word
      @lane_start(@L_SB)
    )
  )

  // Now bank and addr are in word[-2] and word[-3]

  @set_noinc_pc_flag

  @_jump_to_bank_addr


}

#define ins_beq(should_inverse) @ins_branch(@eq(@nextword, @prevword), should_inverse)
#define signed_lt @dec(0x8000) @prevword @dec(0x8000) @nextword @lt
#define ins_blt(should_inverse) @ins_branch(@signed_lt, should_inverse)

#define ins_branch(cmp, should_inverse) {
  @prevword

  @lane(@L_SA,
    cmp
    {if(should_inverse, @not(>, <), @nop)}
  )
  @lane_start(@L_SA)

  // Early exit
  // Copy comparison result to here[-2]
  [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))

  @eq(<, >)  // if zero
  @if
    @lane_end(@L_SA)
    @nextword
  @endif

  @prevword [-@nextword+@prevword] @nextword

  @if
    @lane_end(@L_SA)

    @prevword
    @goto_PC
    @lane_reg_end
    @copy_reg_to_A_via_B

    @lane(@L_SA,
      @times(
        @lane_end(@L_SA)
        @goto_ip_word
        @prevword
        @lane(@L_SA, +)
        @goto_PC
        @lane_reg_end
        @lane_start(@L_SA)
      )
    )
    @goto_ip_word

    @prevwords(3)
    @copy_value_to_B

    @nextwords(2)


    @lane(@L_SA,
      // Preserve old PC for a relative physical branch after PC is updated.
      [-@prevwords(3)+@prevword+@nextwords(4)]
      @prevwords(4) [-@nextwords(4)+@prevwords(4)] @nextwords(4)
      @move_to(@prevwords(2) >, < @nextwords(2)) < // Very important! calculating addr by PC + imm
    )

    // Now we need to copy new calculated addr to PC
    @lane(@L_SB,
      [-@prevword+@prevword+@nextwords(2)] @prevwords(2) @move_to(@nextwords(2), @prevwords(2))
    )

    @goto_PC @clear @lane_reg_end
    @goto_ip_word
    @prevwords(4)

    @lane(@L_SB,
      @times(
        @lane_end(@L_SB)
        @goto_PC + @lane_reg_end
        @goto_ip_word
        @prevwords(4)
        @lane_start(@L_SB)
      )
    )
    @nextwords(4)
    // Copied. Safe to jump!

    @set_noinc_pc_flag

    @_branch_to_same_bank

  @endif
}

// Snapshot address/value before clearing operands or writing a destination.
// The generated RAM walker consumes only temporary START/PTR/scratch lanes.
#define capture_memory_address {
  @cpu_capture_A(@prevwords(2), 65)
  @cpu_capture_A(@prevwords(3), 66)
  @prevwords(2) @lane(@L_SA, @clear)
  @prevword @lane(@L_SA, @clear) @nextwords(3)
}
#define ins_stor {
  @fetch_from_register(1)
  @capture_memory_address
  @cpu_capture_A(@prevword, 61)
  @prevword @lane(@L_SA, @clear) @goto_start
  @cpu_ram_store
  {if(#ENABLE_IRQ, @cpu_irq_store, {repeat(0, +)})}
  @nextword @goto_ip_word
}
#define ins_load {
  @capture_memory_address
  @prevword @goto_start @cpu_ram_load
  // The load leaves its copied value in START at word one.
  @nextword
  [ @carry_start_to_ip [->>>>>>+<<<<<<] ]
  @prevword @goto_start @nextword @goto_ip_word
}

// MARK: --------Instructions end --------

// MARK: -- Fast-lane helpers
#define prefill_fastlane(n) @clear {repeat(n, @nextword +)} @prevwords(n)
#define clear_fastlane(n) @clear {repeat(n, @nextword @clear)} @prevwords(n)

// Copy a scratch-A operand into persistent CPU state without consuming it.
// All captures finish at the current opcode and leave lane zero clear.
#define cpu_capture_A(offs, word) {
  @prevword @goto_start @nextwords(word) @lane(@L_REG, @clear)
  @prevwords(word) @nextword @goto_ip_word
  offs @lane(@L_SA, [-<<<<<+>>>>>>+<] >[-<+>]<)
  [
    @carry_start_to_first_word
    [- @prevword @nextwords(word) @lane(@L_REG, +) @prevwords(word) @nextword]
  ]
  @prevword @goto_start @nextword @goto_ip_word
}
#define cpu_capture_code(offs, back, word) {
  offs @copy_value_to_A back
  @cpu_capture_A(offs, word)
  offs @lane(@L_SA, @clear) back
}
#define cpu_capture_words {
  @cpu_capture_code(@prevword, @nextword, 58)
  @cpu_capture_code(@prevwords(2), @nextwords(2), 59)
  @cpu_capture_code(@prevwords(3), @nextwords(3), 60)
}
// Reuse the existing physical bank seek, leaving all ordinary registers intact.
#define cpu_reseek {
  @prevword @goto_start @nextwords(56) @lane(@L_REG, @clear)
  @prevwords(56) @nextword @goto_ip_word
  @copy_register_to_ip_B(@goto_PCB, @prevwords(2))
  @copy_register_to_ip_B(@goto_PC, @prevwords(3))
  @_jump_to_bank_addr
}
#define cpu_system(handler) {
  @cpu_capture_words
  @prevword @goto_start handler @nextword @goto_ip_word
}
#define ins_iret {
  @prevword @goto_start @cpu_iret @nextword @goto_ip_word
  @cpu_reseek @set_noinc_pc_flag
}
#define loadc @ophandler(@cpu_system(@cpu_loadc))
#define storc @ophandler(@cpu_system(@cpu_storc))
#define csrr @ophandler(@cpu_system(@cpu_csrr))
#define csrw @ophandler(@cpu_system(@cpu_csrw))
#define iret @ophandler(@ins_iret)

// MARK: ------ Opcode Handlers ---------

#define ophandler(handler) @lane_end(#L_SB) handler @lane_start(#L_SB)

#define add  @ophandler(@two_registers_op(@alu_add))
#define sub  @ophandler(@two_registers_op(@alu_sub))
#define mod  @ophandler(@two_registers_op(@alu_mod))
#define mul  @ophandler(@two_registers_op(@alu_mul))
#define div  @ophandler(@two_registers_op(@alu_div))
#define and  @ophandler(@two_registers_op(@alu_and))
#define or   @ophandler(@two_registers_op(@alu_or))
#define xor  @ophandler(@two_registers_op(@alu_xor))
#define sl   @ophandler(@two_registers_op(@alu_sl))
#define sr   @ophandler(@two_registers_op(@alu_sr))
#define slt  @ophandler(@two_registers_op(@alu_slt))
#define sltu @ophandler(@two_registers_op(@alu_sltu))

#define addi @ophandler(@one_register_op(@alu_add))
#define modi  @ophandler(@one_register_op(@alu_mod))
#define divi  @ophandler(@one_register_op(@alu_div))
#define muli  @ophandler(@one_register_op(@alu_mul))
#define andi @ophandler(@one_register_op(@alu_and))
#define ori  @ophandler(@one_register_op(@alu_or))
#define xori @ophandler(@one_register_op(@alu_xor))
#define li   @ophandler(@ins_li)
#define sli  @ophandler(@one_register_op(@alu_sl))
#define sri  @ophandler(@one_register_op(@alu_sr))

// Fetch both address operands before overwriting a possibly aliased destination.
#define load @ophandler(@two_registers_op(@ins_load))
#define stor @ophandler(@two_registers_op_no_set(@ins_stor))

#define jal  @ophandler(@no_register_imm2_op(@ins_jal))
#define jalr @ophandler(@two_registers_op_no_set(@ins_jal))

#define beq  @ophandler(@two_registers_branch_op(@ins_beq(#FALSE))) // beq rs rt imm, jumps to current pcb+pc+imm
#define bne  @ophandler(@two_registers_branch_op(@ins_beq(#TRUE)))
#define blt  @ophandler(@two_registers_branch_op(@ins_blt(#FALSE)))
#define bge  @ophandler(@two_registers_branch_op(@ins_blt(#TRUE)))

#define opnop @ophandler(@nop)

#define opcase(op, han) @case(op,  han, >, <)

#define program_start(w1, w2, w3, w4) {
  {repeat(@REG_ZONE_CW,
    @instr(@i1(#OP_HALT) @i1(0) @i1(0) @i1(0))
  )}

  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
}

// Instructions preceding a nonzero entry point have a filled fast lane.
#define program_prefix_start(w1, w2, w3, w4) {
  {repeat(@REG_ZONE_CW,
    @instr(@i1(#OP_HALT) @i1(0) @i1(0) @i1(0))
  )}
  @cmd_prefix(w1, w2, w3, w4)
}
#define cmd_prefix(w1, w2, w3, w4) {
  @instr(@i1(w1) @i1(w2) @i1(w3) @i1(w4))
}
#define cmd_entry(w1, w2, w3, w4) {
  @instr(@i0(w1) @i1(w2) @i1(w3) @i1(w4))
}

#define cmd(w1, w2, w3, w4) {
  @instr(@i0(w1) @i0(w2) @i0(w3) @i0(w4))
}

#define program_end {
  @cmd(  #OP_HALT, #OP_HALT, #OP_HALT, #OP_HALT)
}

// MARK: ------------ MAIN ---------------
// Set START marker
@set(#STATE_SETUP)

// MARK: -- Set registers
@nextword
@nextword
#define REG_VALUES {#ENTRY_POINT,#ENTRY_BANK}
@lane(#L_REG,
  {for(v in #REG_VALUES, @set(v) @nextword)}
)

@goto_start_slow

@skip_mmapped

#define prg(data, code) data @goto_start_slow @nextword code
@PROGRAM

@prevword
// Generated images know their extent: stop at word zero instead of wrapping
// around the tape while searching for a zero to the left of the state flag.
{if(#PROGRAM_WORDS, {repeat(#PROGRAM_WORDS, @clear @prevword)}, @clear_to_zero_left_lane @nextword)}
@set(#STATE_RUNNING)
@cpu_boot

// MARK: -- Main loop
@while(
  [->+>+<<]>>[-<<+>>]<< // Copy start flag to >, so switch does not fuck up our start marker
  >
  @switch(2, @default, >, <)
  @case(#STATE_RUNNING, <<@execute>>, >, <)
  @case(#STATE_HALT, @clear <<@clear>>, >, <)
  <
)

// MARK: ---- Executor
#define execute {
  {if(#ENABLE_IRQ,
    @cpu_irq_boundary
    @nextwords(56) @lane(@L_REG,
      @if
        @lane_reg_end @prevwords(56) @nextword @goto_ip_word
        @cpu_reseek
        @prevword @goto_start @nextwords(56) @lane_reg
      @endif
    ) @prevwords(56)
  , {repeat(0, +)})}
  @nextword

  @goto_ip_word #BRK_IF_DEBUG
  @lane(@L_CODE, @copy_to_A)
  @lane(@L_SA,
    @inc(1) // To properly work with switch statement

    // MARK: ------- Opcode Switch
    @switch(38, @default, >, <)
      @opcase(#OP_NOP, @opnop)
      @opcase(#OP_CSRW, {if(#ENABLE_IRQ, @csrw, @ophandler(@prevword @goto_start @cpu_irq_disabled @nextword @goto_ip_word))})
      @opcase(#OP_CSRR, {if(#ENABLE_IRQ, @csrr, @ophandler(@prevword @goto_start @cpu_irq_disabled @nextword @goto_ip_word))})
      @opcase(#OP_IRET, {if(#ENABLE_IRQ, @iret, @ophandler(@prevword @goto_start @cpu_irq_disabled @nextword @goto_ip_word))})
      @opcase(#OP_STORC, @storc)
      @opcase(#OP_LOADC, @loadc)

      @opcase(#OP_MODI,   @modi )
      @opcase(#OP_DIVI,   @divi )
      @opcase(#OP_MULI,   @muli )

      @opcase(#OP_MOD,   @mod )
      @opcase(#OP_DIV,   @div )
      @opcase(#OP_MUL,   @mul )

      @opcase(#OP_BRK,   @HOST_BREAK )

      @opcase(#OP_BGE,   @bge)
      @opcase(#OP_BLT,   @blt)
      @opcase(#OP_BNE,   @bne)
      @opcase(#OP_BEQ,   @beq)

      @opcase(#OP_JALR,  @jalr)
      @opcase(#OP_JAL,   @jal)

      @opcase(#OP_STOR,  @stor)
      @opcase(#OP_LOAD,  @load)

      @opcase(#OP_SRLI,   @sri)
      @opcase(#OP_SLLI,   @sli)
      @opcase(#OP_LI,    @li)
      @opcase(#OP_XORI,  @xori)
      @opcase(#OP_ORI,   @ori)
      @opcase(#OP_ANDI,  @andi)
      @opcase(#OP_ADDI,  @addi)
      @opcase(#OP_SLTU,  @sltu)
      @opcase(#OP_SLT,   @slt)
      @opcase(#OP_SR,    @sr)
      @opcase(#OP_SL,    @sl)
      @opcase(#OP_XOR,   @xor)
      @opcase(#OP_OR,    @or)
      @opcase(#OP_AND,   @and)
      @opcase(#OP_SUB,   @sub)
      @opcase(#OP_ADD,   @add)
      @opcase(#OP_HALT,  @lane_end(#L_SB) @prevword @goto_start @set(#STATE_HALT) @goto_ip_word @lane_start(#L_SB))
  )

  @move_ip_next_command

  @goto_start
  // Every guest instruction preserves the architectural zero register.
  @nextword @lane(@L_REG, @clear) @prevword
  {if(#ENABLE_IRQ, @cpu_timer_tick, {repeat(0, +)})}
}
````

