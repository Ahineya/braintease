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
