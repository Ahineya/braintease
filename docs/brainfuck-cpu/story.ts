/** What happened, version by version. The listings themselves come out of git: see build.ts. */

export type Step = {
  id: string; commit: string;
  /** One path, or the two halves of the CPU with the assembled program between them. */
  path: string | [string, string];
  title: string; text: string;
  /** What this version did when it was expanded and run again in December 2026. */
  ran?: string;
  /** Compare with something other than the step before. null means there is nothing sensible to compare with. */
  prev?: string | null;
  /** Worth printing in full in history.md; everything else is printed as a diff. */
  full?: boolean; big?: boolean;
};
export type Era = { name: string; when: string; text: string; steps: Step[] };

const X = "src/experiments/", A = "src/ripple-asm/src/";
const CPU = X + "cpu.bfm", TS = "src/cpu/template.ts", TWO: [string, string] = [A + "cpu_header.bfm", A + "cpu_footer.bfm"];

export const eras: Era[] = [
  {
    name: "Plain Brainfuck", when: "July 24, 2025",
    text: "The editor is a day old and already has an interpreter. The first experiments are plain Brainfuck with comments, saved as files next to the editor's source. The first three arrived in one commit, so git can't say which was written first. The order here goes from the smallest to the one that uses the others' tricks.",
    steps: [
      { id: "smallies", commit: "706c0ed3", path: X + "smallies.bf", title: "Two walks to the next zero", prev: null, full: true,
        text: "Two one-line loops that walk right until they meet a zero. One takes 1 from every cell on the way and the other clears them. Walking along a trail until it ends is the trick the whole CPU will stand on.",
        ran: "On an empty tape both loops are skipped, as they should be." },
      { id: "dup", commit: "706c0ed3", path: X + "dup.bf", title: "Copy a cell", prev: null, full: true,
        text: "Brainfuck can only move a value, so copying means moving it into two cells and moving one of them back. The same three-cell pattern is still in today's CPU as `copy_to_A` and `copy_to_B`.",
        ran: "Copies 2, then cleans up after itself." },
      { id: "move", commit: "706c0ed3", path: X + "move-n.bf", title: "Move as far as a number says", prev: null, full: true,
        text: "The pointer can only move by a distance written in the program. Here the distance is in a cell: lay a trail of ones that long, then follow it to the end and clean it up. This is indirect addressing. It comes back as the fast lane and as the pointer lane.",
        ran: "With 8-bit cells, the second experiment starts from −1 and so jumps 255 cells. The pointer ends at cell 264." },
      { id: "if", commit: "50e64da3", path: X + "if-condition.bf", title: "An if", prev: null, full: true,
        text: "A loop that clears its own condition runs at most once. The comments explain it as pseudocode, down to where the pointer must be at the end. The same commit has `carrying-one.bf`, which is an empty file. It stayed empty until it was deleted on August 5." },
      { id: "move2", commit: "50e64da3", path: X + "move-n.bf", title: "Move as far as a number says, to the left too", prev: "move",
        text: "The same trail, laid in the other direction. One line is the mirrored trail, and the other repeats the original so that the pointer goes there and back." },
      { id: "block", commit: "50e64da3", path: X + "simple-interpreter-building-block.bf", title: "The first thing that executes commands", prev: null, full: true, big: true,
        text: "The tape holds a program: operands 2 and 3, and then command 2, which means add. The code finds the command, decodes it with nested ifs, does the addition, carries the result to a results area and goes back for the next command. It calls this position the backwards program counter. Everything after this is an answer to what was awkward here.",
        ran: "Leaves 5 in cell 11. A copy that keeps the comments doesn't work, because `[5]` and the dots in them are Brainfuck too." },
      { id: "block2", commit: "0f09437f", path: X + "simple-interpreter-building-block.bf", title: "The same, tidied", prev: "block",
        text: "Nineteen minutes later only comments have changed. The commit itself matters more: it teaches the debugger to colour the tape in **lanes**, so that every fifth cell, say, belongs together. The next program is laid out that way." },
    ],
  },
  {
    name: "A macro language", when: "July 24–26, 2025",
    text: "At 23:35 the same evening the IDE gets a macro expander: `#define`, `@name` to use a macro, and `{repeat(n, …)}`. The name came later. On August 26 the About box calls the language the **Brainfuck Advanced Language Layer System**. On July 26 `doc/vm_arch.md` describes the machine to aim at: 16 bits, eight registers, R0 always zero, only load and store touch memory. It is written for hardware and ends with “This is what a sane person would implement in Brainfuck”.",
    steps: [
      { id: "macro", commit: "e8dae678", path: "src/services/macro.bf", title: "The first macro library", prev: null, full: true, big: true,
        text: "Twenty-five minutes after the expander there are 57 macros, with documentation. Some are for everyone, such as `clear`, `set`, `copy` and `print`. Others are already for a machine: five lanes, words, and commands called `nop`, `add_cmd`, `sub_cmd`, `jmp_cmd` and `jz_cmd`. Eight of them are in today's CPU unchanged: `clear`, `inc`, `dec`, `next`, `prev`, `right`, `left` and `set`.",
        ran: "Prints “Hello World!” and a new line." },
    ],
  },
  {
    name: "One register machine", when: "August 1–2, 2025",
    text: "After five days of work on the debugger and the macro language comes the first real machine. It has eight lanes. A word is eight cells side by side, one from each lane: start, register, instruction pointer, value, type, two scratch cells and the fast lane. The fast lane is a trail of ones that ends at the current instruction, so the machine finds its place by walking to the first zero.",
    steps: [
      { id: "adder", commit: "536db813", path: X + "p-adder.bfm", title: "R2 = R2 + R3", prev: null, full: true, big: true,
        text: "Eight registers, instructions of four words, and one opcode that works: add. The main loop fetches both registers, adds them, finds the destination and stores the result there. After one instruction it stops: “One operation finished. Let's chill forever”. Getting a value into a register was worth capitals: “AND WE MOVED VALUE IN THE REGISTER!!!!”.",
        ran: "4 + 2 = 6, in R2, after 11,161 Brainfuck steps." },
      { id: "adder2", commit: "8454e5ca", path: X + "p-adder.bfm", title: "SUB, and a switch", prev: "adder", full: true,
        text: "Two hours later the body of add is split into steps with names: fetch, operate, find the destination, store. Subtraction then needs only its own arithmetic. Nested ifs become `@switch` and `@case`, and the CPU still decodes its opcodes with them. (A case ignores the number it is given. Only the order counts.)",
        ran: "4 − 2 = 2, in R1." },
    ],
  },
  {
    name: "Numbers into bits", when: "August 2–3, 2025",
    text: "AND, OR and shifts need bits, and a cell is just a number. These files keep the whole machine on top as a library and use the bottom as a workbench for one problem.",
    steps: [
      { id: "d2b", commit: "c7c3d32e", path: X + "dec2bin.bfm", title: "37, divided by two", prev: "adder2",
        text: "Divide by two, keep the remainder, repeat. The division is one line with the comment “This monstrosity is divmod algo”. The open question is written down too: “TODO: HERE figure out how the fuck to move modulo to the correct binary place”. The last comment already shows the answer it should give, 0010 0101.",
        ran: "As committed, it finds the lowest bit, leaves 18 in the wrong word and stops." },
      { id: "d2b2", commit: "e4f8d2e0", path: X + "dec2bin.bfm", title: "It becomes a macro", prev: "d2b",
        text: "The TODO is solved with a trail of ones again: each bit goes to the first free place and shortens the trail. The conversion is now `dec2bin(lane)`. It chooses the lane with `{if(…)}`, which came with the second version of the macro language in this very commit.",
        ran: "As committed, four small slips (`{if (` with a space, twice, and `@lane_end` and `@lane_start` where the parameters were meant) make every bit come out as 1. With those corrected it gives the right bits for both 163 and 37." },
      { id: "b2d", commit: "e9f3a4d9", path: X + "dec2bin_and_bin2dec.bfm", title: "And back again", prev: "d2b2", full: true, big: true,
        text: "Now `bin2dec` too. It puts the powers of two beside the bits with `{for(v in {reverse(…)})}`, another addition of that night, and adds up those that have a one. The test at the end is called “Operation ‘nothing changed’”.",
        ran: "163 goes to bits and back and is 163 again. It takes 317,209 steps to change nothing." },
    ],
  },
  {
    name: "The CPU", when: "August 3–7, 2025",
    text: "The adder and the conversion become one file, `src/experiments/cpu.bfm`. In four days it goes from one AND to a machine that can loop.",
    steps: [
      { id: "cpu1", commit: "25bf7afb", path: CPU, title: "cpu.bfm appears, with AND", prev: "b2d", full: true, big: true,
        text: "The main loop of the adder is back and the bits are put to work. `alu_and` converts both operands, goes along the sixteen places with a switch on 0, 1 or 2 ones, and converts the result back. Of the 149 macros in this file, 44 are in today's CPU unchanged.",
        ran: "37 & 172 = 36, as its comment expects. 392,350 steps." },
      { id: "cpu2", commit: "bf650706", path: CPU, title: "A real loop, and HALT", prev: "cpu1",
        text: "Until now the machine stopped forever after one instruction. Now word zero holds a state, RUNNING or HALT, and the loop goes on until HALT is executed. OR and XOR join. Macros can have several lines without backslashes since 16:34 that day, so nearly every line of the file is touched. Turn on “Ignore spacing” to see what really changed.",
        ran: "Two instructions in a row for the first time: 37 XOR 172, minus 37, is 100. The comment in the file says 100 as well." },
      { id: "cpu3", commit: "25bf3705", path: CPU, title: "Shift left", prev: "cpu2",
        text: "To shift, move every bit one place along, as many times as asked. The first `// MARK:` headings split the file into chapters, and operations are now sorted by how many registers they read.",
        ran: "65535 << 1 = 65534, in 104 million steps. Converting 65535 to bits is expensive when division is counting." },
      { id: "cpu4", commit: "d51b38a3", path: CPU, title: "Shift right, and comparing", prev: "cpu3",
        text: "SR, SLT and SLTU. A signed comparison first has to look at the signs, so SLT takes both numbers to bits, compares the top ones, and only then compares the rest. There is a warning beside its helper: “NEVER! NEVER CALL THIS ONE DIRECTLY WITHOUT CHECKING THAT B IS 0!”",
        ran: "−2 < 3 is true. 65 million steps, and some bits are left behind in the scratch lane." },
      { id: "cpu5", commit: "e4f3caff", path: CPU, title: "“cpu alu done”", prev: "cpu4",
        text: "Seven instructions that carry a number inside them: ADDI, ANDI, ORI, XORI, LI, SLI and SRI. They reuse the arithmetic that is there, so this step is small. LI is done as an OR with nothing, which will be noticed fourteen months later.",
        ran: "9 >> 1 = 4." },
      { id: "cpu6", commit: "5a09424b", path: CPU, title: "Only tidying", prev: "cpu5",
        text: "The instruction table moves out of the file and a few empty lines go. “Somehow works”, says the commit, about source maps in the macro expander." },
      { id: "cpu7", commit: "0b6204c8", path: CPU, title: "The first jump", prev: "cpu6", big: true,
        text: "The biggest rebuild. Registers get their own zone of twenty words, and PC, PCB, RA and RAB live in it: the machine now knows where it is and where to return to. Programs are cut into banks. The separate instruction pointer disappears, because the end of the fast lane already says the same thing. Its lane becomes a pointer that can walk to any word. JAL has to rebuild the fast lane to the new address, four cells for each instruction.",
        ran: "The jump lands past the instruction behind it, and 1 is in RA." },
      { id: "cpu8", commit: "57f7891a", path: CPU, title: "Lanes become one macro", prev: "cpu7",
        text: "`@lane_sA … @lane_sA_end` becomes `@lane(@L_SA, …)`, so a forgotten return is no longer possible. One exception is confessed in place: “Bad Pavlo, starts at sA, ends at sB”. JAL takes its address from the instruction, and the new JALR takes it from registers." },
      { id: "cpu9", commit: "f6178866", path: CPU, title: "Branches and memory", prev: "cpu8", big: true,
        text: "BEQ, BNE, BLT, BGE, LOAD and STOR, all in one night commit. Memory is lane 4, right beside the code. `lt` is introduced as “this abomination works ONLY in sA”. The PC now counts. On paper every piece of a complete computer is here. A program can finally be written with `@cmd`, one line for each instruction.",
        ran: "LOAD empties the memory cell it reads. The loop in the next step's comments runs away in this version and never stops." },
      { id: "cpu10", commit: "8f7f9214", path: CPU, title: "Turing-complete, by one letter", prev: "cpu9", full: true, big: true,
        text: "The commit says “cpu achieves turing-completeness”, and here is what it took. JAL and JALR save the return address, and they were reading it from the wrong register: `@goto_PCB` instead of `@goto_PC`. Deleting the **B** makes loops work. LOAD now gives back what it reads, STOR clears the right cell, and a bank grows to 16,384. The proof is still in the file, commented out under the last test: a loop that counts R3 down from 5 and R8 up.",
        ran: "With that loop uncommented, R3 = 0 and R8 = 5 after 5.3 million steps. In the version before it, the same loop never ends. With only the letter B deleted there, it works." },
    ],
  },
  {
    name: "It speaks", when: "August 7–9, 2025",
    text: "A machine that can loop can run programs. Within two days it has printed a greeting, got an assembler and played FizzBuzz.",
    steps: [
      { id: "cpu11", commit: "14f6047d", path: CPU, title: "Hello, Ripple", prev: "cpu10", big: true,
        text: "Writing to memory cell 0 prints a character, and cell 1 is set when it is done. Every Ripple since has kept that. The program goes through a string in memory with LOAD, BNE, ADDI, STOR and JALR. Constants are now written with `#`, as `#L_SA`, which was added to the macro language an hour and a half earlier.",
        ran: "Prints “Hello, Ripple”. 21.7 million steps for 13 letters." },
      { id: "cpu12", commit: "f592815c", path: CPU, title: "And a new line", prev: "cpu11",
        text: "`ENDL` goes at the end of the string. Three of the changed lines only write numbers in hex or constants with `#`." },
      { id: "cpu13", commit: "903126fe", path: CPU, title: "The program moves to the top", prev: "cpu12",
        text: "The program is now a macro of its own at the start of the file, and the CPU is below it. The assembler, written the evening before, needs a place to put its output. Jumps used to land one instruction early to make up for the step that follows. Now they raise a flag that cancels the step, so branch distances are counted from the branch itself.",
        ran: "“Hello, Ripple!”, with an exclamation mark." },
      { id: "cpu14", commit: "1f42bd68", path: CPU, title: "JAL in the loop", prev: "cpu13",
        text: "A small one. The loop uses JAL with a number instead of an address kept in R4, and strings start after the two cells that belong to the output." },
      { id: "cpu15", commit: "f7edb480", path: CPU, title: "FizzBuzz", prev: "cpu14", full: true, big: true,
        text: "The assembler's FizzBuzz is pasted in: 78 instructions with functions, remainders and printing of numbers. Calls show that RA held the address of the call itself: “Here is the bug! We need to put +1 here!” BRK stops the debugger. The file still holds both the program and the machine.",
        ran: "Counts to 100 correctly. 13 billion Brainfuck steps." },
      { id: "tpl1", commit: "f7edb480", path: TS, title: "The CPU without a program", prev: "cpu15",
        text: "The same commit also puts the CPU into `template.ts`, cut in two where the program was. The IDE can now assemble, expand and run in one go. The first line gives the machine's instructions a name, and the initials are no accident." },
      { id: "tpl2", commit: "7136f85c", path: TS, title: "Room for MUL, DIV and MOD", prev: "tpl1",
        text: "Six opcodes get numbers. All of them just stop in the debugger for now." },
      { id: "cpu16", commit: "c2269480", path: CPU, title: "cpu.bfm stops here", prev: "cpu15",
        text: "One empty line is the last change this file ever got. It is still in the repository, and it still counts to 100. From here on the CPU lives with the assembler." },
    ],
  },
  {
    name: "Part of a toolchain", when: "August 9–27, 2025",
    text: "The tools are being rewritten in Rust, and the linker needs the CPU to wrap programs in. From now on it is two files, `cpu_header.bfm` and `cpu_footer.bfm`, and the program goes between them. Here they are shown as one listing. On August 9 the C compiler starts too, and it finds the CPU's remaining mistakes.",
    steps: [
      { id: "f1", commit: "d24fee00", path: TWO, title: "asm → obj → bfm → bf → run", prev: "tpl2", big: true,
        text: "“peepeeline works”. This is the first template from August 8, one evening old, so the six reserved opcodes are missing for a few hours.",
        ran: "Prints the greeting and plays FizzBuzz, as does every version below unless it says otherwise." },
      { id: "f2", commit: "0ac4afb8", path: TWO, title: "Pointers find a mistake", prev: "f1",
        text: "The day the C compiler learned pointers, arrays and strings. Two steps were missing around the memory pointer, one while laying it out and one before walking back, and both are added. The reserved opcodes are back." },
      { id: "f3", commit: "f64d688a", path: TWO, title: "SLTU, first attempt", prev: "f2",
        text: "Unsigned comparison is switched to the newer `lt`. It is undone in the next version and done properly in the one after." },
      { id: "f4", commit: "bcb01fab", path: TWO, title: "DIV and MOD", prev: "f3",
        text: "`divmod`, written to find the bits of 37, becomes two real instructions. The same commit makes `template.ts` read these two files, so there is one CPU again." },
      { id: "f5", commit: "9e90891d", path: TWO, title: "SLTU, done", prev: "f4",
        text: "`lt` now cleans up after itself and SLTU can use it. A `$` is forgotten in the branch code. It is a breakpoint." },
      { id: "f6", commit: "3e4c4547", path: TWO, title: "The breakpoint goes", prev: "f5",
        text: "One line." },
      { id: "f7", commit: "b8616a06", path: TWO, title: "MUL, and a much shorter SLT", prev: "f6", full: true, big: true,
        text: "Multiplication completes the instruction set. SLT no longer looks at bits: it adds 0x8000 to both numbers and compares them without signs. With its two helpers gone that is 64 lines fewer, and the comment needs one to say why: “Unsigned comparison is the same as signed minus bias”.",
        ran: "FizzBuzz takes 7% more steps than before." },
      { id: "f8", commit: "977ab098", path: TWO, title: "32 registers", prev: "f7",
        text: "The Rust virtual machine, written in the meantime, has moved on. The Brainfuck one catches up with 32 registers, their names, and banks of 64,000. These are the numbers the Ripple manual gives.",
        ran: "Silent. The zone before the program is one instruction too long, so nothing runs where it should." },
      { id: "f9", commit: "bab560ae", path: TWO, title: "SLLI and SRLI", prev: "f8",
        text: "Two opcodes get the names the assembler uses.", ran: "Still silent." },
      { id: "f10", commit: "50b9ff27", path: TWO, title: "Ten becomes nine", prev: "f9",
        text: "`REG_ZONE_CW` goes from 10 to 9, and the CPU works again. This is the one the IDE's tutorials use, and the last version of 2025.",
        ran: "Speaks again. Every step through the register zone is longer, so the greeting costs 38 million steps instead of 22." },
    ],
  },
  {
    name: "A year later", when: "August 18–19, 2026",
    text: "The repository wakes up on its way to an operating system. The CPU gets one evening.",
    steps: [
      { id: "g1", commit: "0d9591c3", path: TWO, title: "Long jumps", prev: "f10",
        text: "Since the first jump there was a comment: “HERE WE CAN SWITCH TO ANOTHER BANK, DO WHEN NEEDED!”. Now it is done, with three loops inside each other." },
      { id: "g2", commit: "e1443bf1", path: TWO, title: "A piece gets a name", prev: "g1", text: "Copying the fast lane to the pointer lane is taken out into its own macro." },
      { id: "g3", commit: "070310b3", path: TWO, title: "Two more numbers", prev: "g2", text: "LOADC and STORC get opcode numbers here. They work only in the Rust machine." },
      { id: "g4", commit: "3bd55263", path: TWO, title: "Long jumps disappear", prev: "g3", big: true,
        text: "NOP gets an opcode of its own, so that an empty instruction is HALT. The same commit takes out the long jumps, seven hours after they came, and puts the old comment back. It is called “Ripple OS successful boot” and says nothing about this, so it may have been an accident. They are written again on October 12." },
    ],
  },
  {
    name: "Doom, in Brainfuck", when: "October 12–16, 2026",
    text: "The last goal is absurd: run the C compiler's Doom on the CPU written in macros. A Rust program hosts the Brainfuck and gives it a terminal, graphics, a clock and storage. The comments change their tone here too. They explain and warn, and nobody swears any more.",
    steps: [
      { id: "h1", commit: "4ad26c63", path: TWO, title: "A host for the CPU", prev: "g4", big: true,
        text: "The host can see loads and stores. Programs can start anywhere. JAL saves the return address in the register it is told to, or nowhere if that is R0, as the Rust machine does. R0 is made zero after each instruction.",
        ran: "The old FizzBuzz gets stuck, because its calls rely on RA always being set. With the calls changed to say RA, it works." },
      { id: "h2", commit: "dcb4ce4b", path: TWO, title: "Code across banks", prev: "h1",
        text: "Long jumps are back, and a program can also walk from the end of one bank into the next. The comment explains what the cells can't hold: a bank times four is more than 65,535, so it has to be done with loops." },
      { id: "h3", commit: "45fc69a9", path: TWO, title: "The one number `lt` got wrong", prev: "h2",
        text: "`lt`, the abomination from the night before turing-completeness, gets a guard for the one number it was wrong about, and proper documentation." },
      { id: "h4", commit: "9a70a0a7", path: TWO, title: "LI stops being an OR", prev: "h3",
        text: "Loading a constant used to take it to bits, OR it with nothing and put it together again. Now it is moved. This had been so since “cpu alu done”." },
      { id: "h5", commit: "32159939", path: TWO, title: "Doom's banner", prev: "h4", full: true, big: true,
        text: "Branches stay inside a bank, so they no longer rebuild the fast lane from the beginning. They lengthen or shorten it by the difference. This took the CPU as far as printing Doom's banner, as the commit says. It is also the last version in which all the arithmetic is written by hand.",
        ran: "The greeting takes 35.0 million steps." },
      { id: "h6", commit: "3b46ec15", path: TWO, title: "The bits from August retire", prev: "h5", full: true, big: true,
        text: "The bitwise operations, shifts, division and memory access are now generated by a Rust program, as plain Brainfuck. `dec2bin`, `bin2dec` and `divmod` go, fourteen months after 37 was first divided by two. So do “What the fuck is this sorcery?” and 444 lines more than were added. What stays is the frame: lanes, words, the fast lane, the switch, and those first macros for `clear` and `set`. Nothing has changed here since.",
        ran: "The greeting and FizzBuzz still work. The machine is now 8.8 million characters of Brainfuck." },
    ],
  },
];

/** Brainfuck steps and size for the same two programs on every version that can run them. */
export const bench: [commit: string, chars: number, hello: number | null, fizz: number | null][] = [
  ["903126fe", 846772, 22592278, null], ["1f42bd68", 846770, 22404855, null], ["f7edb480", 865043, null, 12996649725],
  ["d24fee00", 846403, 22318675, 12996649725], ["0ac4afb8", 846515, 22322004, 12996796580], ["f64d688a", 845893, 22322004, 12996796580], ["bcb01fab", 856803, 22322004, 12996796580],
  ["9e90891d", 856250, 22322004, 12996830178], ["3e4c4547", 856250, 22322004, 12996830178], ["b8616a06", 917639, 22322004, 13875714564],
  ["977ab098", 1432263, null, null], ["bab560ae", 1432263, null, null], ["50b9ff27", 1432039, 38398036, 16268948804],
  ["0d9591c3", 1816855, 38398006, 16268943228], ["e1443bf1", 1816855, 38398006, 16268943228], ["070310b3", 1816855, 38398006, 16268943228], ["3bd55263", 1432063, 38398036, 16268948804],
  ["4ad26c63", 1565818, 32414657, 20419061609], ["dcb4ce4b", 3043382, 36415406, 21477504478], ["45fc69a9", 3044202, 36423566, 21479641558],
  ["9a70a0a7", 2973743, 35810498, 21307514935], ["32159939", 1947804, 35021888, 20501423286], ["3b46ec15", 8828861, 37642538, 17954779556],
];

/** Macros worth following from version to version. */
export const follow: [name: string, why: string][] = [
  ["divmod", "Written to find the bits of 37; later DIV and MOD"],
  ["dec2bin", "Number to bits"],
  ["switch", "How opcodes are decoded"],
  ["copy_to_A", "The copy from dup.bf"],
  ["alu_add", "The first instruction"],
  ["alu_slt", "From looking at bits to one subtraction trick"],
  ["lt", "“This abomination”"],
  ["ins_jal", "Where the letter B was"],
  ["_jump_to_bank_addr", "Long jumps come, go and come back"],
  ["move_ip_next_command", "To the next instruction"],
  ["mark_register", "Finding a register"],
  ["ins_stor", "Writing memory, and printing"],
  ["execute", "Fetch, decode, execute"],
];
