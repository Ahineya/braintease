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

