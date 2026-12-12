/** What happened to Syma, step by step. Code, dates and sizes come out of git: see build.ts. */

export type Repo = "syma" | "website" | "braintease" | "rfl";
/** `lines` lines of `file`, starting at the first line that contains `from`. */
export type Code = { file: string; from: string; lines: number; say?: string; at?: string };
export type Step = {
  id: string; at: `${Repo}:${string}`; title: string; text: string; code?: Code[];
  /** What happened when this was run again in December 2026. */
  ran?: string; big?: boolean; threads?: Thread[];
};
export type Era = { name: string; when: string; text: string; steps: Step[] };

export const threads = {
  match: "Patterns", meta: "Rules about rules", effects: "Effects and screens", bf: "Brainfuck", tools: "Tools", later: "After Syma",
};
export type Thread = keyof typeof threads;

const D = "packages/demos/syma/", B = "docs/the-book-of-syma/";

export const eras: Era[] = [
  {
    name: "One night", when: "September 18, 2025, 02:15–10:01",
    text: "Braintease went quiet on August 29, 2025. Twenty days later, at a quarter past two in the morning, a new repository begins with a commit called “Some mind-boggling stuff here”. By ten o'clock it has a counter, a todo list, rules that rewrite rules, effects as data and a Brainfuck interpreter, and each of them is made of rewrite rules.",
    steps: [
      { id: "first", at: "syma:465e379", title: "A universe of rules", big: true, threads: ["match", "effects"],
        text: "`LANGUAGE.md` is 148 lines long and calls the thing “a new symbolic language based on S-expressions”. A `Universe` holds a `Program` and its `Rules`. A rule says: when you see this pattern, put that in its place. The runtime keeps doing it until nothing matches any more, and its first comment already names the order: outermost-first. A variable is still written `(Var n)`, and `/@` lets the screen ask the state for a value. The first program is a counter with a button, in a file called `counter.lisp`.",
        code: [{ file: "src/counter.lisp", from: "(Universe", lines: 21, say: "The first program" }, { file: "LANGUAGE.md", from: "Normalization is the process", lines: 7 }],
        ran: "On the runtime of this commit, three presses of Inc count 1, 2, 3." },
      { id: "meta", at: "syma:73fe7dc", title: "Rules about rules", big: true, threads: ["meta"],
        text: "Forty-five minutes later the universe gets a third part, `RuleRules`. Their subject is the other rules: before the program runs, they rewrite its rule set. The first one finds the rule `Inc` and makes it add 2 instead of 1. From now on the language can change its own definition with the same matching it uses for everything else.",
        code: [{ file: "src/counter.lisp", from: "(RuleRules", lines: 7 }],
        ran: "The same counter on this commit's runtime counts 2, 4, 6." },
      { id: "todo", at: "syma:cafbd83", title: "A todo list, and a page for Claude", threads: ["match", "tools"],
        text: "A todo list arrived at 03:51: add, toggle, remove, filters and a count of what is left. Toggling finds one item in the middle of a list with two runs around it, `before___` and `after___`, and puts it back changed. At 04:14 comes `CLAUDE.md`, the page that tells Claude Code how the project works, so an agent was helping in the second hour. It describes the runtime as outermost-first too.",
        code: [{ file: "src/todo.lisp", from: "(R \"Toggle\"", lines: 9 }, { file: "CLAUDE.md", from: "2. **Runtime Engine", lines: 6, say: "From the page for Claude" }] },
      { id: "effects", at: "syma:1ce44cc", title: "Effects are data", big: true, threads: ["effects"],
        text: "A Syma program can't do anything to the world, so it asks. It puts requests into `(Effects (Pending …) (Inbox …))`, the host carries them out, and the answers come back into the inbox, where ordinary rules pick them up. Timers, storage and HTTP all work this way later. `docs/effects.md` is not a manual. It is a reply from a conversation, kept as it was. It begins with “🔥 That reaction tells me you’re feeling the elegance”, and it writes terms with square brackets and `rest___`, as Mathematica does.",
        code: [{ file: "docs/effects.md", from: "Yes — you just make events themselves nodes", lines: 19, say: "From docs/effects.md" }] },
      { id: "bf", at: "syma:f3b8c33", title: "“It works”: Brainfuck", big: true, threads: ["bf", "effects"],
        text: "At 09:31 the commit says “Brainfuck nearly works”, and at 10:01 “It works”. The tape is a zipper: the cells on the left, the current one, and the cells on the right. Step runs one instruction. Run asks for a timer, takes one step per tick, and stops at the end of the program or after 10,000 steps. Variables are written `act_` by now. A program with a loop is still commented “This should also print 'A', now it prints”, and the sentence stops there. Printing turns a number into a character with one rule per letter, and there are rules only for the letters of “Hello World!”, plus A and B. Every other code comes out as a number in brackets.",
        code: [{ file: "src/bf.lisp", from: "(BFState", lines: 5, say: "The state" }, { file: "src/bf.lisp", from: "(R \"BFExec/Right/Empty\"", lines: 7 }, { file: "src/bf.lisp", from: "(R \"CharFromCode/Space\"", lines: 14, say: "The whole alphabet" }],
        ran: "On this commit's own runtime, 127 presses of Step run the loop and print A. With the Hello World line from the comments put in its place, 969 presses print “Hello World![10]”: the newline at the end had no rule." },
    ],
  },
  {
    name: "A language", when: "September 18–23, 2025",
    text: "The same evening the experiment gets modules and a new look. The next days bring a second way to write calls, a REPL, a standard library, an editor grammar, and rules about rules that stay inside their module.",
    steps: [
      { id: "modules", at: "syma:9007f91", title: "Modules", threads: ["tools"],
        text: "A file becomes a `Module`, with exports, imports and rules of its own. Names are qualified with the module's name, so two modules can both have an `Inc`. The compiler is rewritten for this, and the old `sym-2-json.js` goes.",
        code: [{ file: "LANGUAGE.md", from: "(Module Module/Name", lines: 7 }] },
      { id: "braces", at: "syma:5090919", title: "Braces", big: true, threads: ["match"],
        text: "Parentheses become braces, files end in `.syma` instead of `.lisp`, and a run is written `xs...` instead of `xs___`. Here is the counter from the night before, in its new clothes.",
        code: [{ file: "src/demos/counter.syma", from: "{Module Demo/Counter", lines: 22 }] },
      { id: "calls", at: "syma:ec14a27", title: "Head(arg1, arg2)", threads: ["match"],
        text: "A second way to write the same tree: `Add(1, 2)` is `{Add 1 2}`. The two can be mixed in one file. Later programs mostly use calls for operations and braces for data.",
        code: [{ file: "LANGUAGE.md", from: "### Function Call Syntax", lines: 7 }] },
      { id: "repl", at: "syma:154c60a", title: "A REPL and a standard library", threads: ["tools"],
        text: "`syma-repl` and `syma-compile` arrived at 18:38. At 21:10 comes the standard library, starting with keys and values as rewrite rules. Before two the next night there is a tree-sitter grammar for editors.",
        code: [{ file: "src/stdlib/core-kv.syma", from: "{R \"Get/Here\"", lines: 8, say: "The first module of the standard library" }] },
      { id: "rulerules", at: "syma:b45cc25", title: "RuleRules in the new syntax", threads: ["meta"],
        text: "Rules about rules move into modules and the new syntax. On September 23 they become scoped: a module's RuleRules reach only the modules that import it with `macro`. The book written a month later says that RuleRules were the moment Syma “stopped being a rewrite engine and became a language”. They had been there since 03:00 on the first night.",
        code: [{ file: "src/demos/counter.syma", from: "{RuleRules", lines: 12 }] },
    ],
  },
  {
    name: "A notebook in one night", when: "September 23–29, 2025",
    text: "Fourteen commits between half past three and a quarter past nine in the morning, and then a week of polishing.",
    steps: [
      { id: "notebook", at: "syma:f8dcb48", title: "“The notebook is beautiful”", big: true, threads: ["tools"],
        text: "At 03:26 the commit says “Syma notebook”. Six hours later there are code cells and Markdown cells, live screens inside the page, cells that watch each other and modules defined in the notebook itself. The last commit of the night is called “The notebook is beautiful”. All it does is rename one variable, from `rules` to `rules_`.",
        code: [{ file: "src/notebook/notebook-commands.js", from: "const rules_ = engine.extractRules", lines: 4, say: "The whole of the last commit, after the change" }] },
      { id: "vdom", at: "syma:1bcf553", title: "Virtual DOM", threads: ["effects"],
        text: "The screen stops being built from nothing on every change: the projector compares the new tree with the old one and changes only what differs. Then sixteen days without a commit." },
    ],
  },
  {
    name: "Second wind", when: "October 15–24, 2025",
    text: "After the quiet days Syma gets a README. Within ten days it has new ways for a rule to look around, packages on npm, a book and a debugger.",
    steps: [
      { id: "readme", at: "syma:ceb0d62", title: "A README", threads: ["tools"],
        text: "“A symbolic programming language and multiplatform runtime based on pattern matching and rewrite rules.” It says to install it with `npm install -g syma`.",
        code: [{ file: "README.md", from: "## Key Features", lines: 11 }] },
      { id: "vm", at: "syma:1452ad1", title: "Towards a VM", threads: ["match"],
        text: "Bitwise operations, and the first files of a virtual machine written in Syma: registers, memory and the rules of the machine. It is still among the examples, and it went to Riplix a year later." },
      { id: "rests", at: "syma:72a511e", title: "Put the rest back where it was", big: true, threads: ["match", "later"],
        text: "`xs..` becomes the short spelling of `xs...`, and output always uses it. The sentence after it matters more. An unnamed rest that appears on both sides of a rule is matched by position. So a rule can change one thing in the middle of a list, and the `..` around it put everything else back as it was. RFL learned exactly this on November 20, 2026, and the same day it too went from three dots to two.",
        code: [{ file: "LANGUAGE.md", from: "xs..         ; Also equivalent", lines: 4 }, { file: "LANGUAGE.md", from: "Like single wildcards, rest wildcards", lines: 1 }] },
      { id: "scope", at: "syma:98687ae", title: ":scope, :with and :innermost", big: true, threads: ["match"],
        text: "In two hours and sixteen minutes, three ways for a rule to look around. `:scope` (01:26) lets a rule fire only inside a given parent. `:with` (02:07) matches a second pattern against that parent and adds its variables. `:innermost` (03:42) lets one rule work from the leaves up, against the default. The book of October 22 tells this the other way round: “Early Syma used innermost-first normalization”, until switching to outermost-first changed everything. Git disagrees. The first runtime, at 02:15 on September 18, was outermost-first already, and innermost arrives only here, as an exception.",
        code: [{ file: "LANGUAGE.md", at: "5398d0b", from: ":rule General {Some ..}", lines: 6, say: "`:with`, from 02:07" }, { file: "LANGUAGE.md", from: "### Innermost-First Evaluation", lines: 9 }] },
      { id: "greedy", at: "syma:1d86498", title: "Greedy anchors", threads: ["match"],
        text: "A rest takes as little as it can. A greedy anchor makes it reach for the last occurrence of a symbol instead of the first, which is what nested brackets need. The JSON reader in the standard library was rewritten with it the same night.",
        code: [{ file: "LANGUAGE.md", at: "280b7e4", from: "By default, rest variables use", lines: 6 }] },
      { id: "monorepo", at: "syma:13e5331", title: "Packages", threads: ["tools"],
        text: "One repository becomes a family of packages: the core, the command line, the standard library, the notebook, Node and browser platforms, projectors, a Vite plugin, a VS Code extension and a project generator. `npm create syma@latest` makes a new app.",
        code: [{ file: "CLI.md", from: "## Overview", lines: 8 }] },
      { id: "book", at: "syma:812b4fd", title: "The Book of Syma", big: true,
        text: "Twelve chapters, numbered up to 13 because there is no chapter 9, from “The Symbolic Mind” to “Design Notes & Origins”. The last one explains the name: SYMbolic MAtter, as in “matter patching”. It names Mathematica, Pure and Maude among the influences, lists the ideas that failed, and ends with plans: a debugger, a language server, types as a library, a JIT, a node editor, Syma across machines. “The plan” has what became of them.",
        code: [{ file: B + "12-design-and-origins.md", from: "Early Syma used", lines: 3 }, { file: B + "12-design-and-origins.md", from: "**Syma** comes from:", lines: 3, say: "The name" }] },
      { id: "debugger", at: "syma:3c7b66a", title: "A debugger that goes back in time", big: true, threads: ["tools"],
        text: "Two days after the book called it future work, `syma debug` opens a debugger in the browser: every rewrite in a trace, the rules and RuleRules in a sidebar, and a panel that shows why a pattern matched. Then it learns to step back in time (16:19), to stop at breakpoints (17:36) and to watch values (18:49). From its first commit to watches took six hours and thirty-eight minutes.",
        code: [{ file: "docs/debugger-implementation-plan.md", from: "## 1. Executive Summary", lines: 4 }] },
    ],
  },
  {
    name: "Patterns with teeth", when: "October 25 – November 13, 2025",
    text: "The matcher gets alternatives, regular expressions and negation. Notebooks fill up with unary arithmetic, a maze solver, an archiver and an optimizing Brainfuck. Syma gets a website, written in Syma, and learns that somebody had been here before.",
    steps: [
      { id: "alternation", at: "syma:e8b24de", title: "One of these, one or more", threads: ["match"],
        text: "`{/| a b c}` matches any of its alternatives and can bind which one it was (03:55). `/+` is a rest that must take at least one (04:36). In the afternoon of the same day `/r/` puts a regular expression inside a structural pattern.",
        code: [{ file: "LANGUAGE.md", from: "### Pattern Alternation with", lines: 10 }] },
      { id: "bfopt", at: "syma:3e44800", title: "Brainfuck, optimized", big: true, threads: ["bf", "match", "later"],
        text: "Six weeks after the first one, a second Brainfuck. This one turns the program into symbols, optimizes it with rules in an `Optimize` phase, and then runs it. `FoldMath` joins two neighbouring additions or subtractions. `/|` binds which of the two the first one was, and the same variable asks for the same kind next door. The notebook “Optimizing Brainfuck” has the same date. A year later RFL's Project Simulacra quoted this very rule to show what Syma could do.",
        code: [{ file: D + "experiments/bf.syma", from: "Brainfuck/FoldMath", lines: 13 }],
        ran: "Today's Syma runs today's version of the file to “Hello, World!” in 897 rewrites and a fifth of a second. The C port in Braintease prints the same." },
      { id: "refactor", at: "syma:8008528", title: "Rules for your source code", threads: ["tools", "meta"],
        text: "`syma refactor` applies rules to source files. The matcher that runs programs now edits them too.",
        code: [{ file: "CLI.md", from: "syma refactor", lines: 6 }] },
      { id: "website", at: "website:9d41398", title: "syma-lang.org, in Syma", big: true, threads: ["effects"],
        text: "The website is a Syma program: 36 files, with pages, layouts and a documentation sidebar as modules. Even the highlighting of its code examples is a set of rules, with `:scope` and `:innermost`. Its first page calls Syma “a symbolic term-rewriting language based on pattern matching and outermost-first evaluation”. A router package followed on November 9. It has no git history, only a source file with that date.",
        code: [{ file: "src/tokenize.syma", from: "{R Tokenize", lines: 6, say: "The highlighter's first rule" }] },
      { id: "inert", at: "syma:75e061a", title: "Inert", threads: ["meta"],
        text: "Rules that write rules need a way to say “leave this alone”. The wrapper had been called `Frozen` since September 27. Now it is `Inert`: whatever is inside is not normalized. `MetaSafe`, from October 28, does the same for pattern syntax inside rules that generate rules.",
        code: [{ file: "LANGUAGE.md", from: "### The Inert Wrapper", lines: 8 }] },
      { id: "let", at: "syma:865145b", title: ":let", threads: ["match"],
        text: "`:with` binds from the context after the main pattern has matched. `:let` binds before, so the main pattern can already use those values. The website explains the difference in capitals: BEFORE and AFTER.",
        code: [{ file: "LANGUAGE.md", from: "### Context Binding with `:let`", lines: 10 }] },
      { id: "rho", at: "website:fdf004b", title: "Somebody had been here before", big: true,
        text: "The commit message promises “a notice about pho-calculus”. The notice is about the ρ-calculus, the rewriting calculus that Horatiu Cirstea and Claude Kirchner introduced in the late 1990s. Syma “was designed independently from first principles, but it turns out to coincide closely” with it.",
        code: [{ file: "src/pages/docs.syma", from: "Syma was designed independently", lines: 1 }] },
      { id: "last", at: "syma:bc9e915", title: "The last commit", big: true, threads: ["match"],
        text: "`/!` used to mean “don't look inside this”. That moves to a single `/`, and `/!` becomes negation: anything except this. It is the last commit in the repository, and the core is at version 0.5.2. Ten days later Syma Puzzles began beside it: a site where you solve challenges by writing rewrite rules, with GitHub sign-in and a database. Its files are dated up to November 25, and it was never committed.",
        code: [{ file: "LANGUAGE.md", from: "### Pattern Negation with", lines: 10 }] },
    ],
  },
  {
    name: "Afterwards", when: "October – November 2026",
    text: "Syma itself stopped in November 2025. Eleven months later it came back twice: as a program in C inside Braintease's operating systems, and as the matcher RFL wanted.",
    steps: [
      { id: "port", at: "braintease:f1a55c3b", title: "Syma in C, for Fuse-X and Riplix", big: true, threads: ["later"],
        text: "Ported on October 20, 2026, from `bc9e915`, Syma's last commit: term rewriting, modules, effects, a REPL and a worksheet, in 5,792 lines of C16 for both of Braintease's guest systems. JavaScript is used only to make the reference tests: the original engine's own test calls, extra edge cases, and every evaluation in seven saved notebooks. Regular expressions and Unicode come from the QuickJS libraries already in the tree. It arrived in Braintease's big commit of October 21.",
        code: [{ file: "ports/syma/README.md", from: "A shared C16 implementation", lines: 3 }, { file: "ports/syma/PROVENANCE.txt", from: "Reference: Syma", lines: 4 }],
        ran: "Built for the Mac today, it runs `bf.syma` to “Hello, World!”, the same as the JavaScript engine." },
      { id: "simulacra", at: "rfl:1eec0d5", title: "RFL borrows the matcher", big: true, threads: ["later", "match"],
        text: "Kaki Papi's Brainfuck needed a pattern with several rests and a name that has to repeat: `[LoopStart(id), ...body, LoopEnd(^id), ...after]`. Syma could do both from its first night. On November 20 RFL writes down what to borrow, feature by feature, from Syma's last commit, its book, the Brainfuck notebook and the C port. The same day brings `..` that puts things back (13:07), `with` clauses (13:36), and, at 15:13, patterns as values: `mfn`. The book had listed first-class patterns among Syma's failed ideas, because they blurred the line between compile time and run time. With types, RFL could have them.",
        code: [{ file: "docs/simulacra-matching.md", from: "A reference for deciding what to borrow", lines: 1 }, { file: "docs/project-simulacra.md", at: "d606d3c", from: "{Optimize {Ops .. {{/| c_ Add Sub}", lines: 2, say: "Syma's FoldMath, as RFL quoted it that evening" }] },
    ],
  },
];

/** What Syma can do, and the steps that brought it. `now` is a heading in today's LANGUAGE.md. */
export type Feature = { id: string; name: string; group: string; since: string; also?: string[]; now?: string; say: string };
export const features: Feature[] = [
  { id: "rules", name: "Rewrite rules", group: "Rules", since: "first", also: ["braces"], now: "Basic Rule Structure", say: "`{R \"Name\" pattern replacement}`, applied until nothing matches." },
  { id: "outer", name: "Outermost first", group: "Rules", since: "first", also: ["scope"], now: "Normalization Strategy", say: "The biggest match wins, so arguments are rewritten only when a rule needs them. `:innermost` is the exception." },
  { id: "meta", name: "Rules about rules", group: "Rules", since: "meta", also: ["rulerules", "inert", "refactor"], now: "Meta-Rules (RuleRules)", say: "RuleRules rewrite the rule set before the program runs." },
  { id: "inert", name: "Inert and MetaSafe", group: "Rules", since: "inert", now: "The Inert Wrapper", say: "Keep a term, or a pattern, from being touched." },
  { id: "vars", name: "Variables and wildcards", group: "Patterns", since: "first", also: ["bf"], now: "Basic Variables", say: "`x_` binds one term, `_` skips one. A name used twice must match the same thing." },
  { id: "rests", name: "Runs", group: "Patterns", since: "todo", also: ["braces", "rests", "greedy", "alternation"], now: "Rest Variables (Variadics)", say: "`xs..` takes a run of terms, and an unnamed `..` on both sides puts the run back where it was." },
  { id: "greedy", name: "Greedy anchors", group: "Patterns", since: "greedy", now: "Greedy Anchors for Rest Patterns", say: "Reach for the last occurrence of a symbol instead of the first." },
  { id: "alt", name: "Alternatives, one or more, regex", group: "Patterns", since: "alternation", also: ["bfopt"], now: "Pattern Alternation with `/|`", say: "`{/| a b}`, `/+` and `/r/`, inside ordinary patterns." },
  { id: "neg", name: "Negation and suppression", group: "Patterns", since: "last", now: "Pattern Negation with `/!`", say: "`/!` is anything except this, `/` is don't look inside." },
  { id: "context", name: ":scope, :with and :let", group: "Patterns", since: "scope", also: ["let"], now: "Context Binding with `:with`", say: "A rule can require a parent and take values from it, before or after its own match." },
  { id: "innermost", name: ":innermost", group: "Patterns", since: "scope", now: "Innermost-First Evaluation with `:innermost`", say: "One rule that works from the leaves up." },
  { id: "syntax", name: "Braces and calls", group: "Writing it", since: "braces", also: ["calls"], now: "Brace Syntax (Original)", say: "`{Add 1 2}` and `Add(1, 2)` are the same tree." },
  { id: "modules", name: "Modules", group: "Writing it", since: "modules", also: ["rulerules", "monorepo"], now: "Module Structure", say: "Exports, imports, qualified names, and RuleRules only where they are asked for." },
  { id: "effects", name: "Effects as data", group: "The world", since: "effects", also: ["bf"], now: "Symbolic Effects System", say: "Requests go out through `Pending`, answers come back through `Inbox`." },
  { id: "ui", name: "Screens", group: "The world", since: "first", also: ["vdom", "website"], now: "UI DSL and Rendering", say: "The screen is part of the term, and rules fill it in." },
  { id: "repl", name: "REPL and command line", group: "Tools", since: "repl", also: ["monorepo", "refactor"], say: "`syma run`, `syma repl`, `syma refactor` and a package manager." },
  { id: "notebook", name: "Notebook", group: "Tools", since: "notebook", say: "Cells of code and Markdown, with live screens." },
  { id: "debugger", name: "Debugger", group: "Tools", since: "debugger", say: "Every rewrite, why it matched, breakpoints, watches, and back in time." },
];

/** What the Book of Syma said, against the record. */
export type Promise = { what: string; said: string; where: string; then: string; step?: string; outcome: "done" | "partly" | "never" | "wrong" | "stayed" };
const CH = "The Book of Syma, chapter 12";
export const promises: Promise[] = [
  { what: "A debugger", said: "Step through transformations visually", where: CH, then: "Two days later, with going back in time, breakpoints and watches", step: "debugger", outcome: "done" },
  { what: "Faster rule lookup", said: "Rule indexing improvements", where: CH, then: "`rule-index.js` came on October 26, four days later", outcome: "done" },
  { what: "A language server", said: "IDE integration (LSP for VS Code)", where: CH, then: "A VS Code extension with highlighting and snippets, but no language server", step: "monorepo", outcome: "partly" },
  { what: "A pattern playground", said: "Test patterns interactively", where: CH, then: "Syma Puzzles, worked on until November 25, 2025, and never committed", step: "last", outcome: "partly" },
  { what: "A profiler", said: "Which rules fire most often?", where: CH, then: "Not built", outcome: "never" },
  { what: "Compiling rules", said: "Partial evaluation and a JIT", where: CH, then: "Not built", outcome: "never" },
  { what: "Types", said: "A type system as a library, written with RuleRules", where: CH, then: "Not built. RFL went the other way: types first, patterns borrowed", step: "simulacra", outcome: "never" },
  { what: "Syma across machines", said: "Remote rule application and CRDTs", where: CH, then: "Not built", outcome: "never" },
  { what: "A node editor", said: "Like Blender's node system", where: CH, then: "Not built", outcome: "never" },
  { what: "Innermost first, at first", said: "“Early Syma used innermost-first normalization”", where: CH, then: "The first runtime was outermost-first. `:innermost` came on October 18, as an exception", step: "scope", outcome: "wrong" },
  { what: "First-class patterns", said: "A failed idea: patterns are compile-time constructs", where: CH, then: "Never in Syma. RFL made patterns values, with types, on November 20, 2026", step: "simulacra", outcome: "stayed" },
  { what: "Parallel rule application", said: "A failed idea: determinism matters more than speed", where: CH, then: "There is no trace of it in the code", outcome: "stayed" },
];

/** Old programs on old and new runtimes. */
export const runs: [program: string, results: [runtime: string, outcome: string][]][] = [
  ["counter.lisp, the first program (September 18, 02:15)", [["465e379", "Inc, three times: 1, 2, 3"], ["73fe7dc", "With the first rule about rules: 2, 4, 6"]]],
  ["bf.lisp, the first Brainfuck (September 18, 10:01)", [["f3b8c33", "The loop in the file prints A after 127 steps. The Hello World from its comments prints “Hello World![10]” after 969"]]],
  ["experiments/bf.syma, the optimizing Brainfuck (October 29)", [["bc9e915", "Today's version: “Hello, World!” in 897 rewrites, 0.2 seconds"], ["C port", "Braintease's `ports/syma`, built on the Mac: “Hello, World!”"]]],
];
