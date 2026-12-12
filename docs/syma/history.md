# How Syma grew

Syma is a programming language in which a program is a term and rules rewrite it until nothing matches any more. It began at 02:15 on September 18, 2025, twenty days after Braintease went quiet, and its last commit is from November 13, 2025. In between it got a counter, a todo list, rules that rewrite rules, effects as data, two Brainfuck interpreters, modules, a REPL, a notebook, a book, a debugger and a website written in Syma itself. A year later it came back twice: as a C program inside Braintease's guest systems, and as the matcher that RFL borrowed.

This file is made by `build.ts` from the git history of four repositories: `SymaLang/syma` (in `~/projects/syma-fe`), `SymaLang/syma-website`, `braintease` and `rfl`. `index.html` beside it shows the same story with the code of each step.

**How to read this file.** The timeline, the book against the record, the features and the reruns come first and are short. The story follows, one step per commit, with code quoted from that commit. Times are commit times, so the work itself is somewhat older than its date.

**What the words mean.**

- A **term** is a tree: a symbol, a number, a string, or a compound like `{Add 1 2}`, which can also be written `Add(1, 2)`.
- A **rule** is `{R "Name" pattern replacement}`. The **universe** holds the program and its rules. **Normalizing** means applying rules until none matches.
- **Outermost first** means the biggest matching term is rewritten first, so arguments are touched only when a rule needs them.
- `x_` matches one term, `xs..` matches a run of them, and `_` and `..` do the same without a name.
- **RuleRules** are rules whose subject is the other rules. They run before the program does.
- **Effects** are requests written into the term. The host carries them out and writes the answers back.

**What was checked.** In December 2026 the first counter and the first Brainfuck ran again on the runtimes of their own commits, in Node with a stand-in for the browser. The optimizing Brainfuck ran on today's Syma and on the C port. Every claim the Book of Syma makes about Syma's beginnings was compared with git. Where they differ, this file says so.

**What is not here.** No conversation logs survive from 2025, so everything comes from the commits, the files in them, and running them. Syma Puzzles, begun after the last commit, was never committed. It is mentioned but not quoted. The `syma-simple-router` folder has no git history.

## Timeline

| # | Date | Commit | What happened | JavaScript (lines) | Tests | Lines of Syma |
| --- | --- | --- | --- | ---: | ---: | ---: |
| 1 | 2025-09-18 02:15 | syma `465e379` | A universe of rules | 591 | 0 | 21 |
| 2 | 2025-09-18 03:00 | syma `73fe7dc` | Rules about rules | 758 | 0 | 27 |
| 3 | 2025-09-18 04:14 | syma `cafbd83` | A todo list, and a page for Claude | 936 | 0 | 223 |
| 4 | 2025-09-18 05:29 | syma `1ce44cc` | Effects are data | 1,905 | 0 | 290 |
| 5 | 2025-09-18 10:01 | syma `f3b8c33` | “It works”: Brainfuck | 2,646 | 0 | 622 |
| 6 | 2025-09-18 19:03 | syma `9007f91` | Modules | 4,801 | 0 | 1,227 |
| 7 | 2025-09-18 20:45 | syma `5090919` | Braces | 4,938 | 0 | 1,223 |
| 8 | 2025-09-19 16:18 | syma `ec14a27` | Head(arg1, arg2) | 5,050 | 0 | 1,584 |
| 9 | 2025-09-19 21:10 | syma `154c60a` | A REPL and a standard library | 8,912 | 0 | 1,623 |
| 10 | 2025-09-20 04:49 | syma `b45cc25` | RuleRules in the new syntax | 10,017 | 0 | 1,769 |
| 11 | 2025-09-23 09:17 | syma `f8dcb48` | “The notebook is beautiful” | 15,765 | 0 | 2,574 |
| 12 | 2025-09-29 01:34 | syma `1bcf553` | Virtual DOM | 21,878 | 0 | 3,786 |
| 13 | 2025-10-15 19:50 | syma `ceb0d62` | A README | 22,161 | 0 | 3,731 |
| 14 | 2025-10-17 00:20 | syma `1452ad1` | Towards a VM | 23,692 | 0 | 4,251 |
| 15 | 2025-10-17 22:31 | syma `72a511e` | Put the rest back where it was | 23,766 | 0 | 4,274 |
| 16 | 2025-10-18 03:42 | syma `98687ae` | :scope, :with and :innermost | 24,072 | 0 | 4,274 |
| 17 | 2025-10-19 00:36 | syma `1d86498` | Greedy anchors | 24,142 | 0 | 4,274 |
| 18 | 2025-10-21 02:27 | syma `13e5331` | Packages | 28,519 | 0 | 4,475 |
| 19 | 2025-10-22 01:46 | syma `812b4fd` | The Book of Syma | 28,910 | 0 | 4,475 |
| 20 | 2025-10-24 18:49 | syma `3c7b66a` | A debugger that goes back in time | 33,226 | 0 | 2,992 |
| 21 | 2025-10-27 04:36 | syma `e8b24de` | One of these, one or more | 33,779 | 76 | 3,470 |
| 22 | 2025-10-29 23:11 | syma `3e44800` | Brainfuck, optimized | 35,975 | 143 | 4,021 |
| 23 | 2025-10-30 18:50 | syma `8008528` | Rules for your source code | 36,002 | 143 | 3,872 |
| 24 | 2025-11-05 23:55 | website `9d41398` | syma-lang.org, in Syma | – | – | – |
| 25 | 2025-11-06 23:06 | syma `75e061a` | Inert | 37,147 | 182 | 4,024 |
| 26 | 2025-11-11 23:24 | syma `865145b` | :let | 37,890 | 189 | 4,024 |
| 27 | 2025-11-12 00:42 | website `fdf004b` | Somebody had been here before | – | – | – |
| 28 | 2025-11-13 01:55 | syma `bc9e915` | The last commit | 38,031 | 204 | 4,087 |
| 29 | 2026-10-21 19:44 | braintease `f1a55c3` | Syma in C, for Fuse-X and Riplix | – | – | – |
| 30 | 2026-11-20 12:25 | rfl `1eec0d5` | RFL borrows the matcher | – | – | – |

## What the book said

The Book of Syma was written on October 22, 2025. Its last chapter tells how Syma began and what was to come. Here it is against the record.

| What | The book | What happened | |
| --- | --- | --- | --- |
| A debugger | Step through transformations visually | Two days later, with going back in time, breakpoints and watches | it happened, see 20. A debugger that goes back in time |
| Faster rule lookup | Rule indexing improvements | `rule-index.js` came on October 26, four days later | it happened |
| A language server | IDE integration (LSP for VS Code) | A VS Code extension with highlighting and snippets, but no language server | partly, see 18. Packages |
| A pattern playground | Test patterns interactively | Syma Puzzles, worked on until November 25, 2025, and never committed | partly, see 28. The last commit |
| A profiler | Which rules fire most often? | Not built | not built |
| Compiling rules | Partial evaluation and a JIT | Not built | not built |
| Types | A type system as a library, written with RuleRules | Not built. RFL went the other way: types first, patterns borrowed | not built, see 30. RFL borrows the matcher |
| Syma across machines | Remote rule application and CRDTs | Not built | not built |
| A node editor | Like Blender's node system | Not built | not built |
| Innermost first, at first | “Early Syma used innermost-first normalization” | The first runtime was outermost-first. `:innermost` came on October 18, as an exception | git remembers it differently, see 16. :scope, :with and :innermost |
| First-class patterns | A failed idea: patterns are compile-time constructs | Never in Syma. RFL made patterns values, with types, on November 20, 2026 | never in Syma, see 30. RFL borrows the matcher |
| Parallel rule application | A failed idea: determinism matters more than speed | There is no trace of it in the code | never in Syma |

## What Syma can do

| Feature | Since | Changed in | In a sentence | Section of `LANGUAGE.md` |
| --- | --- | --- | --- | --- |
| Rewrite rules | 2025-09-18, 1. A universe of rules | 7. Braces | `{R "Name" pattern replacement}`, applied until nothing matches. | Basic Rule Structure |
| Outermost first | 2025-09-18, 1. A universe of rules | 16. :scope, :with and :innermost | The biggest match wins, so arguments are rewritten only when a rule needs them. `:innermost` is the exception. | Normalization Strategy |
| Rules about rules | 2025-09-18, 2. Rules about rules | 10. RuleRules in the new syntax; 25. Inert; 23. Rules for your source code | RuleRules rewrite the rule set before the program runs. | Meta-Rules (RuleRules) |
| Inert and MetaSafe | 2025-11-06, 25. Inert | – | Keep a term, or a pattern, from being touched. | The Inert Wrapper |
| Variables and wildcards | 2025-09-18, 1. A universe of rules | 5. “It works”: Brainfuck | `x_` binds one term, `_` skips one. A name used twice must match the same thing. | Basic Variables |
| Runs | 2025-09-18, 3. A todo list, and a page for Claude | 7. Braces; 15. Put the rest back where it was; 17. Greedy anchors; 21. One of these, one or more | `xs..` takes a run of terms, and an unnamed `..` on both sides puts the run back where it was. | Rest Variables (Variadics) |
| Greedy anchors | 2025-10-19, 17. Greedy anchors | – | Reach for the last occurrence of a symbol instead of the first. | Greedy Anchors for Rest Patterns |
| Alternatives, one or more, regex | 2025-10-27, 21. One of these, one or more | 22. Brainfuck, optimized | `{/\| a b}`, `/+` and `/r/`, inside ordinary patterns. | Pattern Alternation with `/\|` |
| Negation and suppression | 2025-11-13, 28. The last commit | – | `/!` is anything except this, `/` is don't look inside. | Pattern Negation with `/!` |
| :scope, :with and :let | 2025-10-18, 16. :scope, :with and :innermost | 26. :let | A rule can require a parent and take values from it, before or after its own match. | Context Binding with `:with` |
| :innermost | 2025-10-18, 16. :scope, :with and :innermost | – | One rule that works from the leaves up. | Innermost-First Evaluation with `:innermost` |
| Braces and calls | 2025-09-18, 7. Braces | 8. Head(arg1, arg2) | `{Add 1 2}` and `Add(1, 2)` are the same tree. | Brace Syntax (Original) |
| Modules | 2025-09-18, 6. Modules | 10. RuleRules in the new syntax; 18. Packages | Exports, imports, qualified names, and RuleRules only where they are asked for. | Module Structure |
| Effects as data | 2025-09-18, 4. Effects are data | 5. “It works”: Brainfuck | Requests go out through `Pending`, answers come back through `Inbox`. | Symbolic Effects System |
| Screens | 2025-09-18, 1. A universe of rules | 12. Virtual DOM; 24. syma-lang.org, in Syma | The screen is part of the term, and rules fill it in. | UI DSL and Rendering |
| REPL and command line | 2025-09-19, 9. A REPL and a standard library | 18. Packages; 23. Rules for your source code | `syma run`, `syma repl`, `syma refactor` and a package manager. | – |
| Notebook | 2025-09-23, 11. “The notebook is beautiful” | – | Cells of code and Markdown, with live screens. | – |
| Debugger | 2025-10-24, 20. A debugger that goes back in time | – | Every rewrite, why it matched, breakpoints, watches, and back in time. | – |

## Old programs, run again

Each ran in December 2026 on the runtime of the commit named, in Node on an ARM64 Mac. The first runtimes expect a browser, so they got a stand-in for the page, and the buttons were pressed from a script.

**counter.lisp, the first program (September 18, 02:15)**

- `465e379`: Inc, three times: 1, 2, 3
- `73fe7dc`: With the first rule about rules: 2, 4, 6

**bf.lisp, the first Brainfuck (September 18, 10:01)**

- `f3b8c33`: The loop in the file prints A after 127 steps. The Hello World from its comments prints “Hello World![10]” after 969

**experiments/bf.syma, the optimizing Brainfuck (October 29)**

- `bc9e915`: Today's version: “Hello, World!” in 897 rewrites, 0.2 seconds
- C port: Braintease's `ports/syma`, built on the Mac: “Hello, World!”

## The story

### One night (September 18, 2025, 02:15–10:01)

Braintease went quiet on August 29, 2025. Twenty days later, at a quarter past two in the morning, a new repository begins with a commit called “Some mind-boggling stuff here”. By ten o'clock it has a counter, a todo list, rules that rewrite rules, effects as data and a Brainfuck interpreter, and each of them is made of rewrite rules.

#### 1. A universe of rules

2025-09-18 02:15 · Syma `465e379` “Some mind-boggling stuff here” · Patterns, Effects and screens

`LANGUAGE.md` is 148 lines long and calls the thing “a new symbolic language based on S-expressions”. A `Universe` holds a `Program` and its `Rules`. A rule says: when you see this pattern, put that in its place. The runtime keeps doing it until nothing matches any more, and its first comment already names the order: outermost-first. A variable is still written `(Var n)`, and `/@` lets the screen ask the state for a value. The first program is a counter with a button, in a file called `counter.lisp`.

The first program. `src/counter.lisp`, from line 1:

````syma
(Universe
  (Program
    (App
      (State (Count 0))
      (UI
        (VStack
          (Text "Value: " (Show Count))
          (Button "Increment" (OnClick Inc))))))
  (Rules
    (R "LiftApplyThroughApp"
       (Apply (Var act) (App (Var st) (Var ui)))
       (App (Apply (Var act) (Var st)) (Var ui)))

    (R "Inc"
       (Apply Inc (State (Count (Var n))))
       (State (Count (Add (Var n) 1))))

    (R "ShowCount"
       (/@ (Show Count)
           (App (State (Count (Var n))) _))
       (Var n))))
````

`LANGUAGE.md`, from line 104:

````markdown
Normalization is the process by which the runtime repeatedly applies rewrite rules to the program until a stable form is reached — that is, no further rules apply.

The runtime:

1. Scans the program for sub-expressions matching any rule's pattern.
2. Applies the corresponding replacement.
3. Repeats the process until no rule matches.
````

*Run again in 2026:* On the runtime of this commit, three presses of Inc count 1, 2, 3.

#### 2. Rules about rules

2025-09-18 03:00 · Syma `73fe7dc` “Meta rules” · Rules about rules

Forty-five minutes later the universe gets a third part, `RuleRules`. Their subject is the other rules: before the program runs, they rewrite its rule set. The first one finds the rule `Inc` and makes it add 2 instead of 1. From now on the language can change its own definition with the same matching it uses for everything else.

`src/counter.lisp`, from line 20:

````syma
(RuleRules
  ;; Meta-rule: patch Inc to add 2 instead of 1
  (R "PatchIncAdd"
     (R "Inc" (Var lhs)
        (State (Count (Add (Var n) 1))))
     (R "Inc" (Var lhs)
        (State (Count (Add (Var n) 2)))))
````

*Run again in 2026:* The same counter on this commit's runtime counts 2, 4, 6.

#### 3. A todo list, and a page for Claude

2025-09-18 04:14 · Syma `cafbd83` “Fix todolist” · Patterns, Tools

A todo list arrived at 03:51: add, toggle, remove, filters and a count of what is left. Toggling finds one item in the middle of a list with two runs around it, `before___` and `after___`, and puts it back changed. At 04:14 comes `CLAUDE.md`, the page that tells Claude Code how the project works, so an agent was helping in the second hour. It describes the runtime as outermost-first too.

`src/todo.lisp`, from line 68:

````syma
(R "Toggle"
   (Apply (Toggle (Var id))
     (TodoState (NextId (Var n)) (Items (Var before___) (Item (Id (Var id)) (Title (Var t)) (Done (Var d))) (Var after___)) (Filter (Var f))))
   (TodoState
     (NextId (Var n))
     (Items (Var before___)
            (Item (Id (Var id)) (Title (Var t)) (Done (Flip (Var d))))
            (Var after___))
     (Filter (Var f))))
````

From the page for Claude. `CLAUDE.md`, from line 21:

````markdown
2. **Runtime Engine (`src/runtime.js`)**: The core runtime that:
   - Loads Universe AST from JSON
   - Compiles rules with pattern matching (including `Var` patterns)
   - Normalizes programs via rewrite rules using outermost-first strategy
   - Renders UI to DOM
   - Handles events via `Apply[action, Program]` + normalization
````

#### 4. Effects are data

2025-09-18 05:29 · Syma `1ce44cc` “Add symbolic effects” · Effects and screens

A Syma program can't do anything to the world, so it asks. It puts requests into `(Effects (Pending …) (Inbox …))`, the host carries them out, and the answers come back into the inbox, where ordinary rules pick them up. Timers, storage and HTTP all work this way later. `docs/effects.md` is not a manual. It is a reply from a conversation, kept as it was. It begins with “🔥 That reaction tells me you’re feeling the elegance”, and it writes terms with square brackets and `rest___`, as Mathematica does.

From docs/effects.md. `docs/effects.md`, from line 18:

````markdown
Yes — you just make events themselves nodes in the AST.

Example:

EventQueue[
Click[TargetID["btn1"]],
KeyPress[TargetID["input1"], Char["a"]],
...
]

Then add a rule:

R["HandleButton",
App[state_, ui_] & EventQueue[ Click[TargetID["btn1"]], rest___ ],
App[ NewState[state, Inc[Count]], ui_ ] & EventQueue[rest] ]

Now events are just terms, processed by rules like any other rewrite.
Your host runtime does nothing except append events to the EventQueue node. That’s the only effect boundary.
````

#### 5. “It works”: Brainfuck

2025-09-18 10:01 · Syma `f3b8c33` “It works” · Brainfuck, Effects and screens

At 09:31 the commit says “Brainfuck nearly works”, and at 10:01 “It works”. The tape is a zipper: the cells on the left, the current one, and the cells on the right. Step runs one instruction. Run asks for a timer, takes one step per tick, and stops at the end of the program or after 10,000 steps. Variables are written `act_` by now. A program with a loop is still commented “This should also print 'A', now it prints”, and the sentence stops there. Printing turns a number into a character with one rule per letter, and there are rules only for the letters of “Hello World!”, plus A and B. Every other code comes out as a number in brackets.

The state. `src/bf.lisp`, from line 6:

````syma
(BFState      ; Zipper over the tape
  Nil         ; Left of the current cell (empty)
  0           ; Current cell value
  Nil         ; Right of the current cell (empty)
  0           ; Instruction Pointer
````

`src/bf.lisp`, from line 109:

````syma
(R "BFExec/Right/Empty"
   (BFExec ">" left_ curr_ Nil ip_ code_ out_)
   (BFState (Cons curr_ left_) 0 Nil (Add ip_ 1) code_ out_))

(R "BFExec/Right/Cons"
   (BFExec ">" left_ curr_ (Cons first_ rest_) ip_ code_ out_)
   (BFState (Cons curr_ left_) first_ rest_ (Add ip_ 1) code_ out_))
````

The whole alphabet. `src/bf.lisp`, from line 236:

````syma
(R "CharFromCode/Space" (CharFromCode 32) " ")
(R "CharFromCode/Exclaim" (CharFromCode 33) "!")
(R "CharFromCode/Comma" (CharFromCode 44) ",")
(R "CharFromCode/Period" (CharFromCode 46) ".")
(R "CharFromCode/H" (CharFromCode 72) "H")
(R "CharFromCode/W" (CharFromCode 87) "W")
(R "CharFromCode/d" (CharFromCode 100) "d")
(R "CharFromCode/e" (CharFromCode 101) "e")
(R "CharFromCode/l" (CharFromCode 108) "l")
(R "CharFromCode/o" (CharFromCode 111) "o")
(R "CharFromCode/r" (CharFromCode 114) "r")
(R "CharFromCode/A" (CharFromCode 65) "A")
(R "CharFromCode/B" (CharFromCode 66) "B")
(R "CharFromCode/Other" (CharFromCode code_) (Concat "[" (Concat (ToString code_) "]")) -100)
````

*Run again in 2026:* On this commit's own runtime, 127 presses of Step run the loop and print A. With the Hello World line from the comments put in its place, 969 presses print “Hello World![10]”: the newline at the end had no rule.

### A language (September 18–23, 2025)

The same evening the experiment gets modules and a new look. The next days bring a second way to write calls, a REPL, a standard library, an editor grammar, and rules about rules that stay inside their module.

#### 6. Modules

2025-09-18 19:03 · Syma `9007f91` “Modular compiler” · Tools

A file becomes a `Module`, with exports, imports and rules of its own. Names are qualified with the module's name, so two modules can both have an `Inc`. The compiler is rewritten for this, and the old `sym-2-json.js` goes.

`LANGUAGE.md`, from line 122:

````syma
(Module Module/Name
  (Export Symbol1 Symbol2 ...)           ; What this module provides
  (Import Other/Module as Alias [open])  ; Dependencies
  (Defs (Name value) ...)                ; Constants/definitions
  (Program ...)                           ; Main program (entry modules only)
  (Rules ...)                             ; Transformation rules
  (RuleRules ...))                        ; Meta-rules (optional)
````

#### 7. Braces

2025-09-18 20:45 · Syma `5090919` “Syntax change” · Patterns

Parentheses become braces, files end in `.syma` instead of `.lisp`, and a run is written `xs...` instead of `xs___`. Here is the counter from the night before, in its new clothes.

`src/demos/counter.syma`, from line 1:

````syma
{Module Demo/Counter
  {Export}

  {Program
    {App
      {State {Count 0}}
      {UI
        {Div :class "card"
          {H1 "Counter"}
          {P "Value: " {Show Count}}
          {Button :onClick Inc :class "btn" "Increment"}}}}}

  {Rules
    {R "LiftApplyThroughProgramAndApp"
       {Apply act_ {Program {App st_ ui_} eff_}}
       {Program {App {Apply act_ st_} ui_} eff_}}
    {R "Inc"
       {Apply Inc {State {Count n_}}}
       {State {Count {Add n_ 1}}}}
    {R "ShowCount"
       {/@ {Show Count} {App {State {Count n_}} _}}
       n_}}}
````

#### 8. Head(arg1, arg2)

2025-09-19 16:18 · Syma `ec14a27` “Math example” · Patterns

A second way to write the same tree: `Add(1, 2)` is `{Add 1 2}`. The two can be mixed in one file. Later programs mostly use calls for operations and braces for data.

`LANGUAGE.md`, from line 33:

````markdown
### Function Call Syntax (Alternative)
````

#### 9. A REPL and a standard library

2025-09-19 21:10 · Syma `154c60a` “Improve bundling, introduce stdlib” · Tools

`syma-repl` and `syma-compile` arrived at 18:38. At 21:10 comes the standard library, starting with keys and values as rewrite rules. Before two the next night there is a tree-sitter grammar for editors.

The first module of the standard library. `src/stdlib/core-kv.syma`, from line 7:

````syma
{R "Get/Here"
   {Get tag_ key_ {tag_ before... {KV key_ v_} after...}}
   v_}

{R "Get/Skip"
   {Get tag_ key_ {tag_ {KV k_ _} rest...}}
   {Get tag_ key_ {tag_ rest...}}
   -100}
````

#### 10. RuleRules in the new syntax

2025-09-20 04:49 · Syma `b45cc25` “RuleRules” · Rules about rules

Rules about rules move into modules and the new syntax. On September 23 they become scoped: a module's RuleRules reach only the modules that import it with `macro`. The book written a month later says that RuleRules were the moment Syma “stopped being a rewrite engine and became a language”. They had been there since 03:00 on the first night.

`src/demos/counter.syma`, from line 38:

````syma
{RuleRules
  R("RewriteInc",
    R("Inc",
      Apply(Inc, State({Count n_})),
      State({Count Add(n_, 1)})
    ),
  R("Inc",
      Apply(Inc, State({Count n_})),
      State({Count Add(n_, 2)})
  )
  )
}
````

### A notebook in one night (September 23–29, 2025)

Fourteen commits between half past three and a quarter past nine in the morning, and then a week of polishing.

#### 11. “The notebook is beautiful”

2025-09-23 09:17 · Syma `f8dcb48` “The notebook is beautiful” · Tools

At 03:26 the commit says “Syma notebook”. Six hours later there are code cells and Markdown cells, live screens inside the page, cells that watch each other and modules defined in the notebook itself. The last commit of the night is called “The notebook is beautiful”. All it does is rename one variable, from `rules` to `rules_`.

The whole of the last commit, after the change. `src/notebook/notebook-commands.js`, from line 668:

````
const rules_ = engine.extractRules(this.repl.universe);
const program = engine.getProgram(this.repl.universe);
if (program) {
    const normalized = engine.normalize(program, rules_, this.repl.maxSteps || 10000, false, foldPrims);
````

#### 12. Virtual DOM

2025-09-29 01:34 · Syma `1bcf553` “Virtual DOM” · Effects and screens

The screen stops being built from nothing on every change: the projector compares the new tree with the old one and changes only what differs. Then sixteen days without a commit.

### Second wind (October 15–24, 2025)

After the quiet days Syma gets a README. Within ten days it has new ways for a rule to look around, packages on npm, a book and a debugger.

#### 13. A README

2025-10-15 19:50 · Syma `ceb0d62` “Readme” · Tools

“A symbolic programming language and multiplatform runtime based on pattern matching and rewrite rules.” It says to install it with `npm install -g syma`.

`README.md`, from line 5:

````markdown
## Key Features

- **Symbolic Computation**: Everything is a symbolic expression: code, data, and rules are all the same
- **Pattern Matching**: Powerful pattern-based transformations with variables, wildcards, and rest patterns
- **Multiplatform Runtime**: Write once, run in Node.js, browsers, notebook, and REPL
- **Module System**: Organize code with imports, exports, and symbol qualification
- **Meta-Programming**: RuleRules transform your rules before runtime: build DSLs and syntactic sugar
- **Reactive UI**: Declarative UI components that update through symbolic transformations
- **Pure Effects**: All I/O is symbolic: HTTP, storage, timers, and more are just data structures
- **Interactive Development**: Full-featured REPL and browser-based notebook for exploration
- **Literate Programming**: Jupyter-style notebooks mixing code, documentation, and interactive UI
````

#### 14. Towards a VM

2025-10-17 00:20 · Syma `1452ad1` “Moving towards vm impl” · Patterns

Bitwise operations, and the first files of a virtual machine written in Syma: registers, memory and the rules of the machine. It is still among the examples, and it went to Riplix a year later.

#### 15. Put the rest back where it was

2025-10-17 22:31 · Syma `72a511e` “Thingies” · Patterns, After Syma

`xs..` becomes the short spelling of `xs...`, and output always uses it. The sentence after it matters more. An unnamed rest that appears on both sides of a rule is matched by position. So a rule can change one thing in the middle of a list, and the `..` around it put everything else back as it was. RFL learned exactly this on November 20, 2026, and the same day it too went from three dots to two.

`LANGUAGE.md`, from line 143:

````syma
xs..         ; Also equivalent (shorter form)
...          ; Wildcard rest - equivalent to {VarRest "_"}
..           ; Also equivalent (shorter form)
````

`LANGUAGE.md`, from line 152:

````markdown
Like single wildcards, rest wildcards (`...` or `..`) are matched by position when they appear in both pattern and replacement:
````

#### 16. :scope, :with and :innermost

2025-10-18 03:42 · Syma `98687ae` “:innermost strategy” · Patterns

In two hours and sixteen minutes, three ways for a rule to look around. `:scope` (01:26) lets a rule fire only inside a given parent. `:with` (02:07) matches a second pattern against that parent and adds its variables. `:innermost` (03:42) lets one rule work from the leaves up, against the default. The book of October 22 tells this the other way round: “Early Syma used innermost-first normalization”, until switching to outermost-first changed everything. Git disagrees. The first runtime, at 02:15 on September 18, was outermost-first already, and innermost arrives only here, as an exception.

`:with`, from 02:07. `LANGUAGE.md` at `5398d0b`, from line 522:

````syma
:rule General {Some ..} -> {Matched bind_} :scope Foo :with {Foo bind_ ..}

; Expression: {Foo "Something" {Some moo}}
; Step 1: {Some moo} matches main pattern (inside Foo)
; Step 2: :with {Foo bind_ ..} matches Foo compound, binds bind_ = "Something"
; Result: {Foo "Something" {Matched "Something"}}
````

`LANGUAGE.md`, from line 571:

````markdown
### Innermost-First Evaluation with `:innermost`

By default, Syma uses **outermost-first** evaluation, where rules try to match parent nodes before their children. The `:innermost` flag reverses this for specific rules, enabling **bottom-up** evaluation.
````

#### 17. Greedy anchors

2025-10-19 00:36 · Syma `1d86498` “Greedy Anchors” · Patterns

A rest takes as little as it can. A greedy anchor makes it reach for the last occurrence of a symbol instead of the first, which is what nested brackets need. The JSON reader in the standard library was rewritten with it the same night.

`LANGUAGE.md` at `280b7e4`, from line 209:

````markdown
By default, rest variables use **non-greedy matching** - they match the shortest possible sequence. Greedy anchors allow you to match to the **last** occurrence of a symbol instead of the first.

**Syntax:**
````

#### 18. Packages

2025-10-21 02:27 · Syma `13e5331` “Monorepo setup” · Tools

One repository becomes a family of packages: the core, the command line, the standard library, the notebook, Node and browser platforms, projectors, a Vite plugin, a VS Code extension and a project generator. `npm create syma@latest` makes a new app.

`CLI.md`, from line 17:

````markdown
## Overview

The main `syma` command provides access to all CLI tools:
````

#### 19. The Book of Syma

2025-10-22 01:46 · Syma `812b4fd` “Savepoint”

Twelve chapters, numbered up to 13 because there is no chapter 9, from “The Symbolic Mind” to “Design Notes & Origins”. The last one explains the name: SYMbolic MAtter, as in “matter patching”. It names Mathematica, Pure and Maude among the influences, lists the ideas that failed, and ends with plans: a debugger, a language server, types as a library, a JIT, a node editor, Syma across machines. “The plan” has what became of them.

`docs/the-book-of-syma/12-design-and-origins.md`, from line 33:

````markdown
Early Syma used **innermost-first** normalization, like most term rewriting systems.

It made sense. It was standard. It worked.
````

The name. `docs/the-book-of-syma/12-design-and-origins.md`, from line 336:

````markdown
**Syma** comes from:
- **SYM**bolic
- **MA**tter (as in "matter patching")
````

#### 20. A debugger that goes back in time

2025-10-24 18:49 · Syma `3c7b66a` “Watches” · Tools

Two days after the book called it future work, `syma debug` opens a debugger in the browser: every rewrite in a trace, the rules and RuleRules in a sidebar, and a panel that shows why a pattern matched. Then it learns to step back in time (16:19), to stop at breakpoints (17:36) and to watch values (18:49). From its first commit to watches took six hours and thirty-eight minutes.

`docs/debugger-implementation-plan.md`, from line 3:

````markdown
## 1. Executive Summary

This document outlines the implementation plan for a debugging host for Syma programs. The debugger will provide a browser-based UI for inspecting universes, tracing normalization, and controlling program execution, similar to how Chrome DevTools works for JavaScript.
````

### Patterns with teeth (October 25 – November 13, 2025)

The matcher gets alternatives, regular expressions and negation. Notebooks fill up with unary arithmetic, a maze solver, an archiver and an optimizing Brainfuck. Syma gets a website, written in Syma, and learns that somebody had been here before.

#### 21. One of these, one or more

2025-10-27 04:36 · Syma `e8b24de` “OneOrMore” · Patterns

`{/| a b c}` matches any of its alternatives and can bind which one it was (03:55). `/+` is a rest that must take at least one (04:36). In the afternoon of the same day `/r/` puts a regular expression inside a structural pattern.

`LANGUAGE.md`, from line 327:

````markdown
### Pattern Alternation with `/|`

The `/|` operator enables matching one of several alternative patterns:

**Basic syntax:**
````

#### 22. Brainfuck, optimized

2025-10-29 23:11 · Syma `3e44800` “Refactors” · Brainfuck, Patterns, After Syma

Six weeks after the first one, a second Brainfuck. This one turns the program into symbols, optimizes it with rules in an `Optimize` phase, and then runs it. `FoldMath` joins two neighbouring additions or subtractions. `/|` binds which of the two the first one was, and the same variable asks for the same kind next door. The notebook “Optimizing Brainfuck” has the same date. A year later RFL's Project Simulacra quoted this very rule to show what Syma could do.

`packages/demos/syma/experiments/bf.syma`, from line 101:

````syma
  Brainfuck/FoldMath
  {Optimize
    {Ops
      ..
      {{/| c_ Add Sub} a_}
      {{/| c_ Add Sub} b_}
      ..
    }
  }
  {Optimize
    {Ops .. {c_ Add(a_, b_)} ..}
  }
}
````

*Run again in 2026:* Today's Syma runs today's version of the file to “Hello, World!” in 897 rewrites and a fifth of a second. The C port in Braintease prints the same.

#### 23. Rules for your source code

2025-10-30 18:50 · Syma `8008528` “Experiments” · Tools, Rules about rules

`syma refactor` applies rules to source files. The matcher that runs programs now edits them too.

`CLI.md`, from line 317:

````bash
syma refactor file.syma --rule "{R \"MyRule\" pattern replacement}"

# Apply multiple rules
syma refactor file.syma --rules "{Rules {R \"Rule1\" ...} {R \"Rule2\" ...}}"

# Preview changes without modifying
````

#### 24. syma-lang.org, in Syma

2025-11-05 23:55 · syma-lang.org `9d41398` “Website” · Effects and screens

The website is a Syma program: 36 files, with pages, layouts and a documentation sidebar as modules. Even the highlighting of its code examples is a set of rules, with `:scope` and `:innermost`. Its first page calls Syma “a symbolic term-rewriting language based on pattern matching and outermost-first evaluation”. A router package followed on November 9. It has no git history, only a source file with that date.

The highlighter's first rule. `src/tokenize.syma`, from line 4:

````syma
{R Tokenize
  {.. {.. thing_ ..} ..}
  {.. [ .. thing_ .. ] ..}
  :scope Tokenize
  :innermost
}
````

#### 25. Inert

2025-11-06 23:06 · Syma `75e061a` “Rename frozen to inert” · Rules about rules

Rules that write rules need a way to say “leave this alone”. The wrapper had been called `Frozen` since September 27. Now it is `Inert`: whatever is inside is not normalized. `MetaSafe`, from October 28, does the same for pattern syntax inside rules that generate rules.

`LANGUAGE.md`, from line 905:

````markdown
### The Inert Wrapper

The `Inert` wrapper prevents normalization (rule matching and primitive folding) of its contents. Any expression wrapped in `{Inert ...}` will not be transformed during normalization, regardless of where it appears in the program.

**Syntax:**
````

#### 26. :let

2025-11-11 23:24 · Syma `865145b` “Introduce :let” · Patterns

`:with` binds from the context after the main pattern has matched. `:let` binds before, so the main pattern can already use those values. The website explains the difference in capitals: BEFORE and AFTER.

`LANGUAGE.md`, from line 1220:

````markdown
### Context Binding with `:let`

The `:let` modifier provides an alternative way to bind variables from context, with a key difference from `:with`: **`:let` binds variables first, then the main pattern validates them**.
````

#### 27. Somebody had been here before

2025-11-12 00:42 · syma-lang.org `fdf004b` “Update syntax and add notice about pho-calculus”

The commit message promises “a notice about pho-calculus”. The notice is about the ρ-calculus, the rewriting calculus that Horatiu Cirstea and Claude Kirchner introduced in the late 1990s. Syma “was designed independently from first principles, but it turns out to coincide closely” with it.

`src/pages/docs.syma`, from line 51:

````syma
"Syma was designed independently from first principles, but it turns out to coincide closely with the rewriting calculus (ρ-calculus) introduced by Horatiu Cirstea and Claude Kirchner in the late 1990s. Both systems treat computation as rule-based rewriting where abstraction applies not only to variables (as in λ-calculus) but also to patterns."
````

#### 28. The last commit

2025-11-13 01:55 · Syma `bc9e915` “/! -> /” · Patterns

`/!` used to mean “don't look inside this”. That moves to a single `/`, and `/!` becomes negation: anything except this. It is the last commit in the repository, and the core is at version 0.5.2. Ten days later Syma Puzzles began beside it: a site where you solve challenges by writing rewrite rules, with GitHub sign-in and a database. Its files are dated up to November 25, and it was never committed.

`LANGUAGE.md`, from line 454:

````markdown
### Pattern Negation with `/!`

The `/!` operator enables **negation matching** - matching anything **except** the specified patterns:

**Basic syntax:**
````

### Afterwards (October – November 2026)

Syma itself stopped in November 2025. Eleven months later it came back twice: as a program in C inside Braintease's operating systems, and as the matcher RFL wanted.

#### 29. Syma in C, for Fuse-X and Riplix

2026-10-21 19:44 · Braintease `f1a55c3` “Working SSH on x64; SDL 1.2 port; LVGL -> Graphite for FuseDE” · After Syma

Ported on October 20, 2026, from `bc9e915`, Syma's last commit: term rewriting, modules, effects, a REPL and a worksheet, in 5,792 lines of C16 for both of Braintease's guest systems. JavaScript is used only to make the reference tests: the original engine's own test calls, extra edge cases, and every evaluation in seven saved notebooks. Regular expressions and Unicode come from the QuickJS libraries already in the tree. It arrived in Braintease's big commit of October 21.

`ports/syma/README.md`, from line 3:

````markdown
A shared C16 implementation of Syma's term-rewriting runtime, source loader, terminal REPL and symbolic worksheet.
It runs as a guest application on both execution targets. JavaScript is used only to generate
reference tests; no JavaScript interpreter is involved in running Syma.
````

`ports/syma/PROVENANCE.txt`, from line 4:

````
Reference: Syma, packages/core version 0.5.2
Git revision: bc9e915d4ade5d8beb3991aa18748dd388293dfe
Audit / C16 port date: 2026-10-20
Original author: Pavlo Yevsehnieiev
````

*Run again in 2026:* Built for the Mac today, it runs `bf.syma` to “Hello, World!”, the same as the JavaScript engine.

#### 30. RFL borrows the matcher

2026-11-20 12:25 · RFL `1eec0d5` “Document Syma matching and Simulacra priorities” · After Syma, Patterns

Kaki Papi's Brainfuck needed a pattern with several rests and a name that has to repeat: `[LoopStart(id), ...body, LoopEnd(^id), ...after]`. Syma could do both from its first night. On November 20 RFL writes down what to borrow, feature by feature, from Syma's last commit, its book, the Brainfuck notebook and the C port. The same day brings `..` that puts things back (13:07), `with` clauses (13:36), and, at 15:13, patterns as values: `mfn`. The book had listed first-class patterns among Syma's failed ideas, because they blurred the line between compile time and run time. With types, RFL could have them.

`docs/simulacra-matching.md`, from line 3:

````markdown
A reference for deciding what to borrow from Syma. [Simulacra-1](../apps/macos-todo/README.md)
````

Syma's FoldMath, as RFL quoted it that evening. `docs/project-simulacra.md` at `d606d3c`, from line 48:

````syma
{Optimize {Ops .. {{/| c_ Add Sub} a_} {{/| c_ Add Sub} b_} ..}}
{Optimize {Ops .. {c_ Add(a_, b_)} ..}}
````
