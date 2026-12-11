# The Braintease historical archive

On July 23, 2025, the repository contained a React editor and a keybinding service. Its first three commit subjects were “basic stuff,” “Editor works,” and “Interpreter works.” On October 22, 2026, the last Braintease commit brought a graphical desktop up on x64. Between those endpoints someone had to decide what a C byte meant on a Brainfuck tape, how a Unix process would fork there, and whether a cockroach ought to be a separate graphical client. All three decisions left source code. [9506bc48](https://github.com/Ahineya/braintease/commit/9506bc48e643cdaba62a153fc393b5dc5157dfc2) · [268756f5](https://github.com/Ahineya/braintease/commit/268756f5f47841eaea64fc31a01d4dae32596aed) · [ports/fuzix/rbf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/rbf) · [ports/nanox](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/nanox) · [b4b1c7db](https://github.com/Ahineya/braintease/commit/b4b1c7db512ff905a1971f166802a0713ee4974f)

**Reading routes** — [Chronology](#chronology) · [Commit culture](#reading-the-commit-messages) · [Workbench and machine](#workbench-and-machine) · [Compilers](#compilers-and-languages) · [Operating systems](#operating-systems-and-hardware) · [Applications](#applications-and-ports) · [The Riplix extraction](#the-riplix-extraction) · [Independent Riplix](#independent-riplix) · [Program collections](#program-collections) · [Directory concordance](#directory-concordance) · [Commit register](#commit-register).

**Continued.** The standalone RFL repository, the museum and the Ripple I are covered in the [continuation](#continuation-november-18-to-december-10-2026) at the end of this file. The counts, snapshots and limits stated below belong to the first part.

**Extent.** The two local, non-shallow repositories contain 515 reachable Braintease commits and 883 reachable Riplix commits. All 515 Braintease commits and 746 Riplix commits are ancestors of their respective local `main` tips. The other 137 Riplix commits include development candidates and pre-squash versions of work delivered on main. The snapshots are Braintease [b4b1c7db](https://github.com/Ahineya/braintease/commit/b4b1c7db512ff905a1971f166802a0713ee4974f) and Riplix [075eb02f](https://github.com/Ahineya/riplix/commit/075eb02f50e9eab4018831dfc612d3b912cb6f13). The directory and commit registers include all available local refs. Uncommitted worktree edits, ignored build products, reflogs and unreachable objects are outside that record. Imported dependencies are attributed to their project; individual translation units, tests, and data files appear as separate entries when they form a program, tool or identifiable experiment. Dates are Git author dates with the recorded offset. A first appearance dates the committed evidence, which can be much later than the work itself. The archive describes source, records of runs, and proposals in their own terms. Both checkouts agree with their locally recorded origin/main. Live remote refs could not be refreshed during the audit. GitHub links use immutable revisions; local-only candidates can also be inspected by hash in the named checkout. No programs were run to reconstruct the historical results.

## Chronology

| Period | What changed | Milestones |
| --- | --- | --- |
| July 23–26, 2025 | An editor became an instrument for inspecting BF programs. Tape lanes, multiple editors, macro expansion, breakpoints, turbo execution and a first Rust interpreter appeared. The Rust experiment was removed the following day. Tape save/load and run-from-cursor survived that cut. | [0f09437f](https://github.com/Ahineya/braintease/commit/0f09437fc754b8238df0a5b500ff39612bedaaae) · [5b4b6e0b](https://github.com/Ahineya/braintease/commit/5b4b6e0b3a827a54b95b8a49f4c6090215a3dbb9) · [0853ba9b](https://github.com/Ahineya/braintease/commit/0853ba9b3c086b624cb8562cd3fa968e69907802) · [ba15858b](https://github.com/Ahineya/braintease/commit/ba15858b0cbadc3f874f26f491b492d0f4b9fdba) |
| August 1–7, 2025 | A file browser and successive macro expanders made a program-sized CPU practical to edit. The ALU, branches and VM output accumulated alongside the work needed to see them: source maps, marks, virtual scrolling and a canvas tape. The author marked the CPU’s Turing-completeness on August 7. Assembly programs followed that day. | [e4f8d2e0](https://github.com/Ahineya/braintease/commit/e4f8d2e01952ef75e999f704cf4e83208bbe5608) · [e4f3caff](https://github.com/Ahineya/braintease/commit/e4f3caff7be7c3e7f62de58a5f0467ca6eb818e6) · [8f7f9214](https://github.com/Ahineya/braintease/commit/8f7f9214733e89cebeb707d10e84e1e939ee8949) · [820933f8](https://github.com/Ahineya/braintease/commit/820933f84de34a879c69279e655a93e39ac71a83) |
| August 8–10 | A TS assembler/disassembler, a Rust replacement for it, a Rust/Wasm BF engine and a Rust macro expander met inside the IDE. Separately invocable assembly, object, link and BF stages made room for a C compiler. By August 10 the history records C pointers, structs, inline assembly, regression tests, a runtime and library archives. | [866f9b1a](https://github.com/Ahineya/braintease/commit/866f9b1a1ce3bfe88c67ece08dc3454ff7988ab3) · [7136f85c](https://github.com/Ahineya/braintease/commit/7136f85cd074beb554435cf3806d614d2c04c29b) · [d24fee00](https://github.com/Ahineya/braintease/commit/d24fee00dc15fd6dd19e136fd79408de8e927e81) · [72efacc1](https://github.com/Ahineya/braintease/commit/72efacc12370f4a488d31db59c5db1bd5b0c5624) · [02ead207](https://github.com/Ahineya/braintease/commit/02ead2077acde8fd14b2e17365859b533e898cf4) |
| August 11–16 | The “golden” implementation turned into RVM, an independent executor for the same instruction set. Its terminal debugger acquired breakpoints and C debug information. Compiler work shifted to a second backend, 32 registers, pointer arithmetic, spilling and a test runner that could take the author straight into Vim. | [c687bc6a](https://github.com/Ahineya/braintease/commit/c687bc6a1877dfee6988dbc56a588c75af94131c) · [38daedb0](https://github.com/Ahineya/braintease/commit/38daedb0dda5acdea9289409382240a6ef184c87) · [985bf8bb](https://github.com/Ahineya/braintease/commit/985bf8bba28c384bf4e7edc18a1110e9026cdae7) · [4802e08e](https://github.com/Ahineya/braintease/commit/4802e08ee844ffa0392660e6996719be991709f3) · [5c6e7195](https://github.com/Ahineya/braintease/commit/5c6e719584a9e8a5273268908640d126ca92298d) · [fcc3cf2a](https://github.com/Ahineya/braintease/commit/fcc3cf2a5693cdea245836d5c74f63dceaea423f) |
| August 17–29 | Interactive Tetris exercised display and keyboard MMIO. Storage, malloc, a WAD reader, syntax bundles and tutorials extended the machine in different directions. Electron packaged the original IDE. The final August commit fixed its in-IDE assembler. | [e0b514c8](https://github.com/Ahineya/braintease/commit/e0b514c8e5c14932d7a88f68007566eb36f909e8) · [865e363e](https://github.com/Ahineya/braintease/commit/865e363e66fd88b2a3896ef146c65115063c8db7) · [3b2544e8](https://github.com/Ahineya/braintease/commit/3b2544e84a2522ccefcba4851f87f00e7c8c9230) · [3053c724](https://github.com/Ahineya/braintease/commit/3053c724acbe46fed86bb1061a0a9d8774cc2a23) · [b9075561](https://github.com/Ahineya/braintease/commit/b90755612cbaa060cbdc96999a6313296f1821e2) · [890f2cd9](https://github.com/Ahineya/braintease/commit/890f2cd93001ec22241416732b1a83eff19929b7) |
| August 17–19, 2026 | After the break in the recorded history, Doom and the C test suite drove compiler work on wide integers, floats, variadics, bank crossings and formatted I/O. Writable instruction memory and interrupts enabled rOS to boot and load separate RXE executables. | [6b376e13](https://github.com/Ahineya/braintease/commit/6b376e133b414a01e8a375c2a72c61e9a6a44a57) · [7e1729c3](https://github.com/Ahineya/braintease/commit/7e1729c3c2c98c2638e35ef7e55749fa4d792704) · [9e00ebfb](https://github.com/Ahineya/braintease/commit/9e00ebfbc7445058b08d61ac96629ccee2506b1e) · [070310b3](https://github.com/Ahineya/braintease/commit/070310b312ec78b6503c6e42de80eb6b29d1059a) · [3bd55263](https://github.com/Ahineya/braintease/commit/3bd55263a471c2bbd81dc7b8fd883a44f6013982) · [c7852cc1](https://github.com/Ahineya/braintease/commit/c7852cc14b8ac6be882ea53969090cdc97af0cf2) |
| October 12–14 | The Doom engine reached E1M1 on RVM. A separate campaign tried to carry the same program through the BF CPU, tracking tape traversal, WAD reads, instruction counts, checkpoints and reduced resolution. Extracting RCC IR then gave the new RFL frontend an existing machine to target. | [74424130](https://github.com/Ahineya/braintease/commit/74424130f0f0f2cac8289789dffbb79f686d5e5e) · [4ad26c63](https://github.com/Ahineya/braintease/commit/4ad26c63ed0b3ce75b17d25da2b47ee9bb6a1e89) · [30068037](https://github.com/Ahineya/braintease/commit/3006803739a55d3981a7bdca478be0731613d392) · [b53e4d02](https://github.com/Ahineya/braintease/commit/b53e4d029a00582e983874f0d470fa066f30d7c8) · [83835703](https://github.com/Ahineya/braintease/commit/8383570323cc5237cbed2a5dfcf73ae001899744) · [ed9958cb](https://github.com/Ahineya/braintease/commit/ed9958cbbd4932dd1617ce7c1aa2fb5df8f8c83a) |
| October 15–17 | RFL gained an LSP, native output, traits and async work. RVM and RBF acquired distinct JITs. Networking, interrupts, a FUZIX port, memory management, Fuse-X, NanoWM and graphical clients arrived in overlapping changes. | [57224201](https://github.com/Ahineya/braintease/commit/57224201de9131f478bcd4c8c9c738df9617003c) · [a812758b](https://github.com/Ahineya/braintease/commit/a812758b26f41b557971e35370e495433e67cbe4) · [3e562f87](https://github.com/Ahineya/braintease/commit/3e562f87287f06d1f061277bc1c00952fb4757be) · [ae95d8a6](https://github.com/Ahineya/braintease/commit/ae95d8a6e00e1d9512d37bd6b3bf9c4defd7b848) · [0c7a90a0](https://github.com/Ahineya/braintease/commit/0c7a90a0fc90dc98bb497490a278d955832626de) · [518229eb](https://github.com/Ahineya/braintease/commit/518229ebaee9e3a41b1eb84906ca3f7021a93854) · [9215727e](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| October 19–22 | Large imports hide several independent undertakings: browser RVM, guest C tools, a Rust frontend, operating-system applications, games, service management and eventually a physical x64 desktop. The FUZIX-derived kernel took the name Riplix; its source paths retained the earlier name. | [8946e6d1](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) · [90c2eb97](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) · [f1a55c3b](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) · [c8852c00](https://github.com/Ahineya/braintease/commit/c8852c00499372ccc352e3c6baa8f3b62c400b72) · [b4b1c7db](https://github.com/Ahineya/braintease/commit/b4b1c7db512ff905a1971f166802a0713ee4974f) |
| October 22–24, Riplix | The independent repository imported selected files, chose LP64 and booted protected ELF64 `init`. Fork/exec, dash, sbase, ext4, networking, Wi-Fi, the RFL native compiler and a Wayland desktop followed. QEMU and the HP have different acceptance records. | [ac344ceb](https://github.com/Ahineya/riplix/commit/ac344cebb47dcff8c63f4071bd9ea962824e4493) · [7fea64b6](https://github.com/Ahineya/riplix/commit/7fea64b65d0718a3a229988a93fb0f42783ca1dd) · [347381eb](https://github.com/Ahineya/riplix/commit/347381eb02d849d369d63ce2a0802e4ce4d66205) · [b514dd19](https://github.com/Ahineya/riplix/commit/b514dd192acdb415fe1dc48dd07709c7edbd7b22) · [421cd7e6](https://github.com/Ahineya/riplix/commit/421cd7e6ce037cef35b177ae94229e3004e8412f) · [docs/today.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/today.md) |
| October 25–27 and November 18 | Klotski, Kolf and Portable Puzzles became native Mac applications. Follow-ups addressed scrolling and the manuals for all 40 puzzles. In November, Riplix froze its in-tree RFL after the standalone extraction. | [8c53e942](https://github.com/Ahineya/riplix/commit/8c53e9426cedbaa3e5a8bda12549d5fcffc637dd) · [8172bab5](https://github.com/Ahineya/riplix/commit/8172bab5fb1cfdc06cacad2409833a125943b855) · [892acb3d](https://github.com/Ahineya/riplix/commit/892acb3d4084c9913cd2b737db1107b70e9c3edc) · [075eb02f](https://github.com/Ahineya/riplix/commit/075eb02f50e9eab4018831dfc612d3b912cb6f13) |

### How the machine acquired descendants

```mermaid
flowchart TD
  BF["Brainfuck editor and macros"] --> CPU["Ripple CPU on tape"]
  CPU --> ASM["Ripple assembler and linker"]
  ASM --> RBF["BF export and RBF device host"]
  ASM --> RVM["Ripple images and RVM"]
  RFL["RFL frontend"] --> IR["Shared RCC IR"]
  C["Ripple C compiler"] --> IR
  IR --> ASM
  IR --> N["Native C16 code"]
  IR --> W["Browser Wasm"]
  RVM --> ROS["DOS-like rOS"]
  RVM --> UNIX["FUZIX-derived Riplix"]
  RBF --> MIN["Minimal Riplix shell on tape"]
  N --> FX["Hosted Fuse-X"]
  N --> X["Freestanding C16 on x64"]
  X --> R["Independent LP64 Riplix"]
  RFL --> RF["Native RFL in Riplix"]
  RF --> SOLO["Standalone RFL and Commander"]
```

The early circularity is literal. A BF program implements the processor; the assembler emits a program for that processor; the Rust VM independently implements its instructions. Later a C BF interpreter runs *on* that machine, as does an RFL BF interpreter. The browser also appears in three different roles: host of the original IDE, host of an entire RVM operating system, and host of an application compiled directly to Wasm. [docs/repository-map/repository-map.dot](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/repository-map/repository-map.dot) · [c-test/examples/brainfuck.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/brainfuck.c) · [rfl/examples/bf-fn.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/bf-fn.rfl) · [rvm/web](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm/web) · [rcc-wasm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm)

## Reading the commit messages

“Things” occurs eleven times verbatim, “Fixes” twelve times and “Savepoint” nine. There are two commits called “Rust interpreter,” separated by the removal of the first implementation. Reading the messages as release notes would erase a false start and a return to the same idea. [0853ba9b](https://github.com/Ahineya/braintease/commit/0853ba9b3c086b624cb8562cd3fa968e69907802) · [ba15858b](https://github.com/Ahineya/braintease/commit/ba15858b0cbadc3f874f26f491b492d0f4b9fdba) · [cd3e63a6](https://github.com/Ahineya/braintease/commit/cd3e63a641bf15d29b193c21aa91cecab48d142c)

| What the author wrote | What the change preserves |
| --- | --- |
| “Fiiingeeeers” | A small, mechanical change to explicit TS import extensions across the editor and macro frontend. The diff gives the joke its scale. [c4c3c028](https://github.com/Ahineya/braintease/commit/c4c3c028cc56d314ccf560d8df4e3558dc2fb4ad) |
| “Feature-chan works ^_^” | A worker-facing interpreter facade, VM output view and CPU macro program changed together. A visible result had needed work on both sides of the editor. [f592815c](https://github.com/Ahineya/braintease/commit/f592815c79365d2e54b5b2439b6aded7d6c4d416) |
| “asm -> obj -> bfm -> bf -> run peepeeline works” | A genuinely useful architectural sentence hiding in plain sight. The subject names the intermediate representations in execution order. [d24fee00](https://github.com/Ahineya/braintease/commit/d24fee00dc15fd6dd19e136fd79408de8e927e81) |
| “Pazaak” | The diff works on the Doom demo, unsigned-value and heap tests, allocator, graphics and runtime assembly. The subject alone is insufficient evidence of a Pazaak game. [39dc0709](https://github.com/Ahineya/braintease/commit/39dc07099a1d743d5b786983afee48cb46d82002) |
| “One more perf improvement. Probably. Hard to say at 6am.” / “1235” | Neighboring checkpoints in the BF performance campaign. The second touches SSA optimization, a mutable-pointer regression, and tape scanning and search. [122a0881](https://github.com/Ahineya/braintease/commit/122a0881a817de19f4105f632df47199cbc61f54) · [9d091248](https://github.com/Ahineya/braintease/commit/9d09124817516651f6993107f960760ea8fc9257) |
| “I don't know even where to start ahahah. So many many things happened since the last commit. Everywhere. The doc is somewhere in the repo.” | Git reports 4,133 files changed. The guest compiler, Rust-to-RCC, Wasm backend and application trees justify reading the actual tree. The number includes imported source. [8946e6d1](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| “Bring up graphics desktop to x64 (slow)” | The hardware receipt records the part the parenthesis leaves out: a booted desktop, unstable hover/clicks and roughly fifteen seconds to launch Calculator. That precise source state became Riplix’s founding snapshot. [b4b1c7db](https://github.com/Ahineya/braintease/commit/b4b1c7db512ff905a1971f166802a0713ee4974f) · [tools/x86\_64/hardware/receipts/2026-10-22/README.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/hardware/receipts/2026-10-22/README.md) |

The IDE’s About dialog gives the stack its period names. **BALLS** expands to “Brainfuck Advanced Language Layer System.” The Ripple VM implements a **PENIS**, a “Perfectly Engineered Non-standard Instruction Set,” in that macro system. The joke records the dependency direction exactly. The same dialog credits Claude Code and ends its attribution with “Praise be to robot.” The original repository also kept compiler-architect, systems-compiler-engineer and reviewer role descriptions. [src/components/sidebar/about-modal.tsx](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/components/sidebar/about-modal.tsx) · [.claude/agents](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/.claude/agents)

Braintease has a linear main history with no merge commits. Riplix main has 166. That change in working style is audible in the subjects as well as visible in the graph. Named branches, agent mail, handoffs, source-bound receipts and explicit distinctions between a host check, a QEMU run and a physical observation accompanied the kernel work. That system itself had a lifecycle. Raw receipts moved to an indexed archive; a later commit retired the crew workflow in favor of direct tasks. A surviving handoff or README can describe an earlier policy. [.ai](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/.ai) · [docs/evidence-archives](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/evidence-archives) · [493c39be](https://github.com/Ahineya/riplix/commit/493c39be8bbb172f372ccfa89323945e4bf341db)

## Workbench and machine

Each catalogue entry links to the source tree or file and to its earliest observed commit at that path. A historical link opens a revision that still contains the source. The same project can have more than one address over its lifetime.

### The editor, its languages and the first CPU

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Braintease editor** | Hand-built React editor with its own rendering, keyboard handling, virtual scrolling, minimap and navigation. Large expanded programs made rendering strategy part of the language tooling. | [src/components/editor](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/components/editor) · [2025-07-23](https://github.com/Ahineya/braintease/commit/9506bc48e643cdaba62a153fc393b5dc5157dfc2) |
| **Tape debugger** | Step/run/turbo, breakpoints, watch cells, lanes, labels and a canvas view made the state of a BF machine inspectable at speed. | [src/components/debugger](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/components/debugger) · [2025-07-23](https://github.com/Ahineya/braintease/commit/268756f5f47841eaea64fc31a01d4dae32596aed) |
| **Assembly workbench** | A separate source editor with live assembly and disassembly put a higher-level view beside the tape. | [src/components/assembly-editor](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/components/assembly-editor) · [2025-08-07](https://github.com/Ahineya/braintease/commit/9cb34a31fc4a982502056a0dc2d44d656b5cede4) |
| **Files, snapshots, settings and learning** | Browser-local documents and saved machine/editor states, named marks, tape labels, interactive lessons and desktop distribution lived in one workbench. | [src/components/sidebar](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/components/sidebar) · [2025-07-24](https://github.com/Ahineya/braintease/commit/706c0ed3f97084119df74167eba27ba43eae1be1) |
| **Worker interpreter** | Execution and state delivery moved off the UI thread. SharedArrayBuffer and a separate non-shared store preserve two browser transports. | [src/services/interpreter](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/interpreter) · [2025-08-07](https://github.com/Ahineya/braintease/commit/4327bc1a9f326b064f5278e82d2dbfce5dd0779b) |
| **First Rust interpreter, July 2025** | An early top-level crate. The removal is explicit in [ba15858b](https://github.com/Ahineya/braintease/commit/ba15858b0cbadc3f874f26f491b492d0f4b9fdba). The later engine has its own history under `src/rust-bf`. | [rust-bf](https://github.com/Ahineya/braintease/tree/680711250f65d2ce6fe22d4487ab57d48f3bea88/rust-bf) · [2025-07-25](https://github.com/Ahineya/braintease/commit/0853ba9b3c086b624cb8562cd3fa968e69907802) · historical |
| **Second Rust interpreter** | A BF engine used natively and through Wasm. Its later job included accelerating real tape operations for the BF CPU. The JIT, checkpoint, replay, scan, routed transfer and tape-model work sit below `src/engine`. | [src/rust-bf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/rust-bf) · [2025-08-09](https://github.com/Ahineya/braintease/commit/cd3e63a641bf15d29b193c21aa91cecab48d142c) |
| **BF macro language** | Successive TS expanders, a lexer/parser, source maps, character and hex literals, workers and a Wasm client. These macros express the hardware routines on the BF tape. | [src/services/macro-expander](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/macro-expander) · [2025-08-02](https://github.com/Ahineya/braintease/commit/55a999228f2f4ccc0cc5e8cea5cf8d23b8d8cc38) |
| **Rust BFM expander** | Native CLI and Wasm library for the macro language, with preprocessing, AST expansion, source mapping and tests. The linker could use this implementation outside the IDE. | [src/bf-macro-expander](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/bf-macro-expander) · [2025-08-09](https://github.com/Ahineya/braintease/commit/c2269480c421091f9d53e80deef5ade8b334727e) |
| **Background tokenization** | Worker and editor adapter keep syntax work off the editing thread. Independent of the execution worker. | [src/services/tokenizer](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/tokenizer) · [2025-08-04](https://github.com/Ahineya/braintease/commit/93945d2e6d9cc9c457e68f91dc667fbc91631628) |
| **Generalized macro expander** | An R&D project inside the IDE: reuse the V3 expander, preserve syntax nodes and emit assembly through a replaceable backend. Separate V4 design, prototypes and edge-case fixtures record the experiment. | [src/rnd/generalized-macro-expander](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/rnd/generalized-macro-expander) · [2025-08-08](https://github.com/Ahineya/braintease/commit/903126fee499945dd26661c096fb68a7e3959cce) |
| **Tape laboratory** | Moving/copying values, conditionals, a primitive interpreter block, binary/decimal conversion and a register-machine add/subtract experiment lead into `cpu.bfm`. Some files are sketches, including the empty early carry artifact. | [src/experiments](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments) · [2025-07-24](https://github.com/Ahineya/braintease/commit/706c0ed3f97084119df74167eba27ba43eae1be1) |
| **CPU written in macros** | Registers, instruction dispatch and RAM are represented on the BF tape. The material aimed at hand experimentation survives alongside the emitter used for toolchain exports. | [src/experiments/cpu.bfm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/cpu.bfm) · [2025-08-03](https://github.com/Ahineya/braintease/commit/25bf7afba006fcf7931b277272cc590caefcd50e) |
| **IDE CPU template** | Embeds the CPU definition for assembly-to-macro use in the editor. The linker later acquired its own BF CPU generation. | [src/cpu/template.ts](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/cpu/template.ts) · [2025-08-08](https://github.com/Ahineya/braintease/commit/f7edb48018c36dbb1884e10d70b2d2399e4a329d) |
| **Multi-object assembly experiment** | Two assembly units, object files and a build script demonstrate assembling and linking separately before expanding the result. | [src/experiments/asm-link](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/asm-link) · [2025-08-09](https://github.com/Ahineya/braintease/commit/c2269480c421091f9d53e80deef5ade8b334727e) |
| **TypeScript Ripple assembler** | Parser, encoder, macro formatter, disassembler, CLI and worked programs. The Rust tools took over assembly in the UI in [becffc04](https://github.com/Ahineya/braintease/commit/becffc04e4579c40ee7f00d7630736345848ad50). Historical TS and deprecated files remain useful witnesses. | [src/services/ripple-assembler](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/ripple-assembler) · [2025-08-07](https://github.com/Ahineya/braintease/commit/2348a8fcf4e999fe0bef9ada59742431dcb49967) |
| **In-IDE course** | Runnable lessons cover BF commands, loops, IDE execution and snapshots, macro Ripple and an assembly introduction. The example shelf contains Mandelbrot, Sierpinski, character output and YAPI, Felix Nawothnig’s pi calculation. | [src/learning-content](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/learning-content) · [2025-08-26](https://github.com/Ahineya/braintease/commit/44156ab5bd894550ccb89b60f3d8e5712484dff2) |
| **TextMate grammar** | Editor bundle for BF macros. The root JSON grammar and the VS Code extension are parallel distribution formats. | [BrainfuckMacro.tmbundle](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/BrainfuckMacro.tmbundle) · [2025-08-22](https://github.com/Ahineya/braintease/commit/2a86290639d7b41c76ee518138f04001fcf250c7) |
| **VS Code BF macro support** | Syntax contribution and language configuration for editing BFM outside Braintease. | [vscode-bfmacro](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/vscode-bfmacro) · [2025-08-22](https://github.com/Ahineya/braintease/commit/2a86290639d7b41c76ee518138f04001fcf250c7) |
| **Braintease desktop** | Electron main and preload scripts wrap the web workbench. Icon generation, packaged resources, build configuration and download infrastructure complete the desktop distribution. | [electron](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/electron) · [2025-08-27](https://github.com/Ahineya/braintease/commit/1cf92d12d885009f01dee63dc505d46b87b3cac0) |

### Ripple and its different executors

Ripple separates instruction and data memory. A C byte occupies one 16-bit cell. The mature machine has 32 16-bit registers and banked addresses. Cross-bank calls, fat pointers and conversions between packed octets and cells affected nearly everything downstream, including Doom assets, Internet protocols and C ports. Older documents preserve earlier register counts and layouts. [docs/arch/registers.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/arch/registers.md) · [docs/arch/abi.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/arch/abi.md) · [docs/arch/code-banks.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/arch/code-banks.md)

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Rust assembly toolchain** | RASM assembles and disassembles Ripple instructions. RLINK resolves modules, selects archive members and lays out linked code/data. Native and Wasm interfaces support the CLI and the IDE. | [src/ripple-asm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/ripple-asm) · [2025-08-09](https://github.com/Ahineya/braintease/commit/748b474aefbbf90d2d6070c4b726535b586efa1f) |
| **Linker internals** | Layout helpers in this nested directory support the main link implementation, symbol resolution and generation of executable images and BF representations. Startup code and a runtime can be linked with independently written programs. | [src/ripple-asm/src/linker](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/ripple-asm/src/linker) · [2026-10-16](https://github.com/Ahineya/braintease/commit/518229ebaee9e3a41b1eb84906ca3f7021a93854) |
| **CPU inside the assembler** | Generates ordinary BF routines for arithmetic, memory, code access and interrupts. The Rust engine can optimize their tape behavior without interpreting Ripple opcodes. [docs/arch/bf-cpu-performance.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/arch/bf-cpu-performance.md) | [src/ripple-asm/src/bf\_cpu](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/ripple-asm/src/bf_cpu) · [2026-10-16](https://github.com/Ahineya/braintease/commit/3b46ec15b4dbfa7edeb3a4641020f449c4419728) |
| **Ripple Build Tool** | A standalone Rust frontend orchestrates assembly, linking, macro expansion and optional execution. Earlier than both the C test driver and the later general OS build scripts. | [rbt](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rbt) · [2025-08-09](https://github.com/Ahineya/braintease/commit/db7dfe299113a369e630f35439cbfafb95b3f758) |
| **Golden VM seed** | The short-lived August 11 reference crate preceded the named RVM by one commit. Git records the manifest move and the replacement of the seed with a real executor and instruction tests. [c687bc6a](https://github.com/Ahineya/braintease/commit/c687bc6a1877dfee6988dbc56a588c75af94131c) | [golden-impl](https://github.com/Ahineya/braintease/tree/0f7bf028562e44c629f0b4577edfb2daee26b1b1/golden-impl) · [2025-08-11](https://github.com/Ahineya/braintease/commit/0f7bf028562e44c629f0b4577edfb2daee26b1b1) · historical |
| **Ripple Virtual Machine** | Runs linked Ripple instructions directly. Instruction/ABI oracle, OS host and game platform with MMU, interrupt handling, input, network, audio, display, capture and headless modes. | [rvm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm) · [2025-08-11](https://github.com/Ahineya/braintease/commit/c687bc6a1877dfee6988dbc56a588c75af94131c) |
| **RVM terminal debugger** | Register/memory displays, disassembly, stepping, breakpoints and source debug data. This was a user-facing tool in its own right before the OS existed. | [rvm/src/debugger\_ui](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm/src/debugger_ui) · [2025-08-11](https://github.com/Ahineya/braintease/commit/08f49815a80829ffb129627bc5719a61cceafe77) |
| **Ripple execution and JIT** | Interpreter and compiled execution provide comparable routes through the ISA. RVM’s JIT made Doom practical as a game workload. [a812758b](https://github.com/Ahineya/braintease/commit/a812758b26f41b557971e35370e495433e67cbe4) · [95ac58b2](https://github.com/Ahineya/braintease/commit/95ac58b2020738e941cb7e12b8e9a1dde840d81b) | [rvm/src/vm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm/src/vm) · [2025-08-20](https://github.com/Ahineya/braintease/commit/f6e97c738b63dae8fca4687d1886afcbeeb04d17) |
| **PCM and synthesis** | Device and host audio work supports sampled effects and OPL3 music, with capture/headless paths for validation. | [rvm/src/audio](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm/src/audio) · [2026-10-16](https://github.com/Ahineya/braintease/commit/a19fa39c55c51c8e9302b9d712b1a8384206b74a) |
| **Virtual network hardware** | Supplies the machine-facing packet device and host networking adapters. The guest stack above it lives in the C runtime. | [rvm/src/network](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm/src/network) · [2026-10-16](https://github.com/Ahineya/braintease/commit/04c808b4067d72b262980988039a036e3722ba2a) |
| **RVM inside a browser** | Wasm build of the interpreter and MMU, worker-owned machine, RAM disk and framebuffer, terminal frontend and a constructed boot image. The recorded deployment boots Riplix and can start Nano-X, save a disk and reimport it. | [rvm/web](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm/web) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Brainfuck host with devices** | Executes the exported BF CPU using the Rust BF engine. It provides terminal, graphics, clock and storage services plus telemetry and checkpoints. Distinct from direct Ripple instruction dispatch. | [rbf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rbf) · [2026-10-12](https://github.com/Ahineya/braintease/commit/4ad26c63ed0b3ce75b17d25da2b47ee9bb6a1e89) |
| **BF performance laboratory** | Repeatable CPU/tape workloads, a separate JIT suite and replay/checkpoint tooling track the expense of running compiled programs through BF. | [rbf/benchmarks](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rbf/benchmarks) · [2026-10-12](https://github.com/Ahineya/braintease/commit/fef436ea23ec6cbaf92f1cb68f6fae30e09b3b8c) |
| **ISA conformance collection** | Small assembly programs and expected results furnished a second way to debug the compiler or BF CPU. Some early revisions also committed assembled binaries. | [rvm/tests](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm/tests) · [2025-08-11](https://github.com/Ahineya/braintease/commit/c687bc6a1877dfee6988dbc56a588c75af94131c) |

## Compilers and languages

### RCC, the Ripple C compiler

The original compiler could emit assembly for inspection at each step. As the C language implementation grew, pointer provenance, a two-cell bank/address representation, stack discipline and register pressure became recurring failures with their own design notes and regressions. A second frontend eventually needed the same IR. Its extraction is dated October 14, 2026; the earlier `rcc-ir` path also held backend code during the 2025 reorganizations. [27ed9b7e](https://github.com/Ahineya/braintease/commit/27ed9b7e8d2f7f9390c0de5f4e0830bee7b4eeea) · [4f635440](https://github.com/Ahineya/braintease/commit/4f6354409bd0c5378f485b95eeeda76aeaced69b) · [4802e08e](https://github.com/Ahineya/braintease/commit/4802e08ee844ffa0392660e6996719be991709f3) · [83835703](https://github.com/Ahineya/braintease/commit/8383570323cc5237cbed2a5dfcf73ae001899744)

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Shared compiler definitions** | Common IDs, errors and types used across the Rust compiler crates. | [rcc-common](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-common) · [2025-08-09](https://github.com/Ahineya/braintease/commit/72efacc12370f4a488d31db59c5db1bd5b0c5624) |
| **RCPP** | A separately usable C preprocessor supplies include and macro handling to the C compiler and tools. | [rcc-preprocessor](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-preprocessor) · [2025-08-17](https://github.com/Ahineya/braintease/commit/6841418348c33501704c7883cb8bbcc8153dc049) |
| **Ripple C frontend** | Tokenizes and parses C, builds typed syntax, checks declarations/types and emits IR. Its C formatter and inline-assembly handling have distinct implementations. | [rcc-frontend](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-frontend) · [2025-08-09](https://github.com/Ahineya/braintease/commit/72efacc12370f4a488d31db59c5db1bd5b0c5624) |
| **Shared intermediate representation** | Typed modules, instructions, verification, data layout and linking form the interchange between frontends and backends. Early lowering code survives in past revisions of this same path. | [rcc-ir](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-ir) · [2025-08-09](https://github.com/Ahineya/braintease/commit/72efacc12370f4a488d31db59c5db1bd5b0c5624) |
| **Ripple lowering** | Translates IR into machine-oriented code. Function frames, calling conventions, register management, global allocation and optimizations became separate bodies of work. | [rcc-backend](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-backend) · [2025-08-13](https://github.com/Ahineya/braintease/commit/7138328baa18ed3e7f158689d0dc69452ac5045d) |
| **Register allocator and spill management** | Handles live values, pressure and register/bank state. The historical V2 directory, 32-register migration and spill tracing explain its boundaries. [985bf8bb](https://github.com/Ahineya/braintease/commit/985bf8bba28c384bf4e7edc18a1110e9026cdae7) · [ca03744a](https://github.com/Ahineya/braintease/commit/ca03744aa0208e83bd0fc988c2e60bdcdaa5dc4e) | [rcc-backend/src/regmgmt](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-backend/src/regmgmt) · [2025-08-18](https://github.com/Ahineya/braintease/commit/04a1879a182ea69ae1a36245347eb9ad614ebf67) |
| **Compiler optimization passes** | SSA and machine-oriented simplification reduce generated work. Doom and the BF CPU supplied concrete workloads and regressions. | [rcc-backend/src/optimize](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-backend/src/optimize) · [2026-10-12](https://github.com/Ahineya/braintease/commit/b3eca016dcd44c74e4f6b4e798b77a7c4281da67) |
| **Assembly representation and emission** | Common ABI and assembly structures plus final emission tie compiler output to the Ripple assembler. | [rcc-codegen](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-codegen) · [2025-08-09](https://github.com/Ahineya/braintease/commit/72efacc12370f4a488d31db59c5db1bd5b0c5624) |
| **RCC driver** | Command-line frontend selects preprocessing, compilation and output target, including Ripple assembly, native and Wasm routes as these became available. | [rcc-driver](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-driver) · [2025-08-09](https://github.com/Ahineya/braintease/commit/72efacc12370f4a488d31db59c5db1bd5b0c5624) |
| **Cranelift native C16 backend** | Compiles RCC IR to host machine code while retaining Ripple’s C data/pointer model. Its process, kernel-state and benchmark examples explore hosted execution. | [rcc-native](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native) · [2026-10-15](https://github.com/Ahineya/braintease/commit/ae95d8a6e00e1d9512d37bd6b3bf9c4defd7b848) |
| **C16 native runtime** | Supplies memory, devices and runtime calls to native-generated programs. Reuses RVM device behavior. This dependency helps explain why RVM crossed the later repository boundary. | [rcc-native-runtime](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native-runtime) · [2026-10-15](https://github.com/Ahineya/braintease/commit/ae95d8a6e00e1d9512d37bd6b3bf9c4defd7b848) |
| **C16 Wasm backend** | Emits Wasm directly from RCC IR. A small IR sum, C examples, a JS/browser bridge and an RFL application each exercise a different layer. | [rcc-wasm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Browser runtime** | DOM protocol, effect dispatch, platform adapter and task pump for Wasm apps. Its standalone tests exercise browser-visible behavior. | [rcc-wasm/browser](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm/browser) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **TodoMVC browser shell** | HTML, styling, JS entry and browser test surround a functional application whose actual state, view and update modules live in `rfl/apps/todomvc`. | [rcc-wasm/examples/todomvc](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm/examples/todomvc) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Freestanding C runtime** | Startup assembly and archives, heap, strings, formatted I/O, wide and floating arithmetic, stacks, graphics, interrupts and devices lend high-level programs a C environment. | [runtime](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/runtime) · [2025-08-10](https://github.com/Ahineya/braintease/commit/aa970db2cbeaaaedcb081674e3833d58a9f01f21) |
| **Guest Ethernet and Internet stack** | ARP, IPv4, ICMP, UDP, DHCP, DNS, TCP and HTTP request/server handling. C examples and RFL bindings are independent consumers. | [runtime/net](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/runtime/net) · [2026-10-16](https://github.com/Ahineya/braintease/commit/7b3ca8e8c10aa65380d1b1368539dc0e7b00603d) |
| **RCT** | Parallel C/BFM test runner, a TUI with tree navigation and source editing, output comparison and RVM/BF backend selection. It also became an example launcher. | [rcc-test](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-test) · [2025-08-16](https://github.com/Ahineya/braintease/commit/5ef5df44cacc8080978c26abf198176a4ec8344b) |
| **Original compiler bench** | Early C, assembly, expanded BF and output artifacts let the author follow a miscompile across stages. The maintained corpus moved into `c-test`. | [c-code](https://github.com/Ahineya/braintease/tree/aa970db2cbeaaaedcb081674e3833d58a9f01f21/c-code) · [2025-08-09](https://github.com/Ahineya/braintease/commit/72efacc12370f4a488d31db59c5db1bd5b0c5624) · historical |
| **Compiler suite and demonstration shelf** | Local semantic tests, known failures, fixtures, examples, external suite and a BF macro WAD regression. The source shelf below names the runnable projects. | [c-test](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test) · [2025-08-10](https://github.com/Ahineya/braintease/commit/135dc1fba638bdce0b4cd202e9305f451cad6728) |
| **Upstream C conformance corpus** | Includes a Ripple-specific single-exec runner. A preserved snapshot reports 162 passes, 55 failures and 3 skips out of 220; the result belongs to that run. [docs/c-testsuite.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/c-testsuite.md) | [c-test/vendor/c-testsuite](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/vendor/c-testsuite) · [2026-08-18](https://github.com/Ahineya/braintease/commit/ecae3314f958f71047c16feaea213f6d30a3cdf2) |

### The compiler that ran inside the OS

`rcc-portable` is a toolchain distribution inside the compiler project. One Ripple compiler generation rebuilt from raw C inside Fuse-X; the resulting RXE tools subsequently built and ran interoperability fixtures inside Riplix/RVM. The x64 effort has distinct milestones: an in-guest frontend compiled 71 C16 translation units, host tools produced a boot-tested kernel, and a full boot image from the final in-guest tool sequence remained outstanding at the recorded checkpoint. [rcc-portable/README.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/README.md) · [rcc-portable/native-sdk/OS\_BOOTSTRAP.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/native-sdk/OS_BOOTSTRAP.md)

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Portable C frontend** | Pinned cproc source is adapted to the C16 target and emits RCC IR directly. Seed tools, SDK objects and upstream projects are separately identifiable. | [rcc-portable/src](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/src) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Portable preprocessor** | C implementation handles raw sources on guest systems so a host Rust preprocessor is unnecessary on that route. | [rcc-portable/preprocessor.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/preprocessor.c) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Portable Ripple backend** | Turns the frontend’s IR subset into Ripple assembly using stack homes for SSA values and the guest calling convention. | [rcc-portable/ripple](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/ripple) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Guest assembler and linker** | Portable `rcc-as` and `rcc-ld` finish RXE or bare image builds. The linker streams its inputs under guest memory limits. | [rcc-portable/asm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/asm) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Guest cc** | Single-command Ripple compilation. Running it inside Fuse-X can produce an RXE for Riplix/RVM. | [rcc-portable/driver](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/driver) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Guest build support** | Headers, compatibility facilities and metrics let the portable tools themselves run in the guest environment. | [rcc-portable/guest](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/guest) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **RCC IR to QBE** | Portable lowerer for native applications/modules and the C16 kernel route, including linkage, services and validation. | [rcc-portable/native](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/native) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **QBE port** | Adapts a pinned QBE to run under guest constraints, including allocation, register selection, spills and parallel moves. | [rcc-portable/qbe](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/qbe) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **x64 assembler** | Parses and encodes native assembly and writes ELF objects in the guest pipeline. | [rcc-portable/x64](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/x64) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **x64 linker and image builder** | Links app objects and the scoped kernel, EFI loader and boot-media formats used by the bootstrap experiments. | [rcc-portable/x64-link](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/x64-link) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Native archiver** | Builds static archives for selective object reuse in the portable x64 chain. | [rcc-portable/native-archive](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/native-archive) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Native cc** | Drives the x64 application stages, with support for separate objects and archives. | [rcc-portable/native-driver](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/native-driver) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **SDK and OS bootstrap project** | Builds seeds, extracts guest results, generates Make rules, imports the platform capsule and compares generations. Records host-assisted, guest-run and unfinished stages individually. | [rcc-portable/native-sdk](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/native-sdk) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Guest build orchestration** | Tcl drives the guest bootstrap alongside Make. The language/OS port thus became a tool for rebuilding its own C development environment. | [rcc-portable/bootstrap.tcl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/bootstrap.tcl) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |

### Other language implementations

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Rust-to-RCC** | An experimental rustc-private driver lowers typed Rust MIR to RCC IR for RXE and FXE. Its target data legalization, target specification and standalone Cargo workspace are independent of the RFL compiler. | [rust-rcc](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Rust guest library** | Minimal `env`, `fs` and `io` interfaces give guest Rust programs access to arguments, files and blocking I/O. | [rust-rcc/runtime/rustcell](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/runtime/rustcell) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Cargo integration experiment** | Three actual packages: a guest app, a math library and a host procedural macro. Build scripts and feature selection test the boundary between what runs on the build host and the guest. | [rust-rcc/examples/cargo](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/cargo) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Rust crate integration fixtures** | Multi-module dependency and dynamic-dispatch probes exercise lowering beyond a single source file. | [rust-rcc/examples/crates](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/crates) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Rust inspection application** | A separate Cargo binary exercises the Rust guest interface. The sibling `upper.rs`, `guest.rs`, `files.rs`, heap and value probes cover file filters, blocking reads, fork and owned values. | [rust-rcc/examples/inspect](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/inspect) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Ripple Functional Language** | A second source language atop the compiler stack. Typed algebraic data, patterns, ownership, traits, associated types, effects, iterators and async execution grew in the same repository as the programs that used them. | [rfl](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl) · [2026-10-14](https://github.com/Ahineya/braintease/commit/8383570323cc5237cbed2a5dfcf73ae001899744) |
| **Procedural macro subsystem** | A compile-time namespace and token protocol allows user modules to produce syntax. The HTML expansion is itself RFL. Formatter support has its own parser. [docs/rfl/macros.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/rfl/macros.md) | [rfl/src/macros](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/src/macros) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Macro authors’ example project** | `html_macro.rfl`, a syntax tree module and invoking program show how the compiler extension and its consumer fit together. | [rfl/examples/macros](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/macros) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Standard library** | Functional combinators, effects, ownership-aware futures/tasks, polling, a reactor/executor, console and POSIX interfaces. Browser HTML, event, storage, routing and rendering modules underpin TodoMVC. | [rfl/std](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/std) · [2026-10-15](https://github.com/Ahineya/braintease/commit/88889556a8752bbbf50c5f4ef3b4329d2bea08bb) |
| **Networking library** | RFL network abstractions sit above the guest socket interfaces. HTTP client/server examples are separate executable programs. | [rfl/std/net](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/std/net) · [2026-10-17](https://github.com/Ahineya/braintease/commit/b94ea2a809f85038a00ad0fcb59aadc215018e8b) |
| **Companion libraries** | Reusable file panels, selection, dialogs, text, Unicode, INI, theme, QR, image, music and Telegram bindings. Commander, Rift and other applications share these policies. | [rfl/lib](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/lib) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Guest OS adapters** | C and RFL interfaces for files, polling, curses, DNS, sockets and crypto let applications target the related Unix execution environments. | [rfl/os](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/os) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Host adapters** | Native-side helpers for cells, signals and text support hosted builds. | [rfl/host](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/host) · [2026-10-19](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) |
| **Language server** | Editor-facing navigation, checking and language queries. The compiler also contains distinct IDE, completion, rename and formatter subsystems. | [rfl/src/lsp](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/src/lsp) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **RFL VS Code extension** | Editor packaging and syntax support for the language. | [rfl/editors/vscode](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/editors/vscode) · [2026-10-15](https://github.com/Ahineya/braintease/commit/57224201de9131f478bcd4c8c9c738df9617003c) |
| **IntelliJ integration** | A separate Gradle/plugin project with its own implementation, build and tests. | [rfl/editors/intellij](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/editors/intellij) · [2026-10-16](https://github.com/Ahineya/braintease/commit/7b3ca8e8c10aa65380d1b1368539dc0e7b00603d) |
| **Language benchmarks** | Scalar and string fixtures plus tools for effects, the BF interpreters, the editor and terminal redraw costs expose performance in real language consumers. | [rfl/benchmarks](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/benchmarks) · [2026-10-15](https://github.com/Ahineya/braintease/commit/c563c4be4ca8ff27a31343df2ba66715b333c469) |
| **BF in RFL** | An interpreter written in the new language. Its functional sibling models instructions as an algebraic type and the tape as left list, current cell and right list. [rfl/examples/bf-fn.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/bf-fn.rfl) | [rfl/examples/bf.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/bf.rfl) · [2026-10-15](https://github.com/Ahineya/braintease/commit/88889556a8752bbbf50c5f4ef3b4329d2bea08bb) |
| **TodoMVC in RFL** | A browser application with pure updates, messages, typed view, hash routing and persistent state. It uses the Wasm/browser target, not the RVM browser boot image. | [rfl/apps/todomvc](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/todomvc) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |

## Operating systems and hardware

The name *Riplix* has two lives. In Braintease it names a Unix derived from FUZIX that could run on Ripple, in hosted Fuse-X and in a small BF configuration. The first freestanding x64 work also carried the C16 application model. In the independent repository it names an OS with ordinary eight-bit bytes, native pointers and protected ELF64 processes. The old and new HP boot records belong on opposite sides of this boundary. [ports/fuzix/README.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/README.md) · [tools/x86\_64](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64) · [docs/migration/README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/migration/README.md)

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **rOS, the DOS-like OS hidden in C examples** | BIOS, `IO.SYS`, `KERNEL.SYS`, `COMMAND.COM`, FAT16 and the RXE loader. The prompt could load HELLO, the Sierpinski example or a BF interpreter as separate executables. Its INT21 interface and writable instruction memory distinguish it from the Unix line. [docs/arch/ros.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/arch/ros.md) | [c-test/examples/rOS](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rOS) · [2026-08-19](https://github.com/Ahineya/braintease/commit/e5ec161e9d60eebd8e81fce0d8822681542c4cfd) |
| **rOS program runtime** | Assembly entry and syscall support build ordinary programs against the DOS-like OS. Image construction, FAT helpers and shell sources live beside its C example. | [runtime/ros](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/runtime/ros) · [2026-08-19](https://github.com/Ahineya/braintease/commit/3bd55263a471c2bbd81dc7b8fd883a44f6013982) |
| **FUZIX-derived Unix, renamed Riplix** | Pinned upstream kernel, libc and tools adapted to Ripple. A FAT boot path and C16 root filesystem lead to init and a V7 Bourne shell. Old names such as `FUZIX.SYS` survive the October 19 rename. | [ports/fuzix](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix) · [2026-10-16](https://github.com/Ahineya/braintease/commit/0c7a90a0fc90dc98bb497490a278d955832626de) |
| **Ripple kernel port** | Interrupt/boot glue, memory mappings, fork/exec, PTYs, local sockets, device drivers and userspace support. The custom scheduler uses run and wait queues. [ports/fuzix/ripple/scheduler.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/ripple/scheduler.c) | [ports/fuzix/ripple](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/ripple) · [2026-10-16](https://github.com/Ahineya/braintease/commit/0c7a90a0fc90dc98bb497490a278d955832626de) |
| **C16 Unix libc** | File and process calls, heap, formatting, resolver/socket functions and time services adapt application code to both guests. | [ports/fuzix/ripple/libc](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/ripple/libc) · [2026-10-16](https://github.com/Ahineya/braintease/commit/0f6cf5c65c6bdb6d42379ea9678118060e143f48) |
| **Shared curses** | Window, color, characters, input and rendering support the terminal editors, games and other guest applications. | [ports/fuzix/ripple/curses](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/ripple/curses) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Mux** | A terminal multiplexer tucked into the kernel port’s tree. PTY-backed sessions, windows, floating panes, mouse input, render state and saved snapshots have their own implementation and tests. | [ports/fuzix/ripple/mux](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/ripple/mux) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **C16 filesystem and image workshop** | Formatter/reader, FAT and root builders, installers, fsck, backup handling, application packaging and migration fixtures. A gzip-compressed V2 image is kept to exercise a historical disk format. [ports/fuzix/tools/fixtures](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/tools/fixtures) | [ports/fuzix/tools](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/tools) · [2026-10-16](https://github.com/Ahineya/braintease/commit/0c7a90a0fc90dc98bb497490a278d955832626de) |
| **Shared-library tooling** | Guest library/linking experiments and their fixtures accompany the dedicated host-side shared-link tools and ABI notes. [docs/arch/shared-libraries.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/arch/shared-libraries.md) | [ports/fuzix/tools/shared](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/tools/shared) · [2026-10-19](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) |
| **Hosted process precursor** | A standalone C program demonstrated process suspension and resumption for a future hosted kernel. Fuse-X became the full hosted system. | [ports/fuzix/native](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/native) · [2026-10-16](https://github.com/Ahineya/braintease/commit/518229ebaee9e3a41b1eb84906ca3f7021a93854) |
| **Unix shell running on the BF CPU** | A separately built, physical-memory kernel profile boots from disk, loads init and runs a shell that forks, execs and waits. The child’s instructions run through BF too. | [ports/fuzix/rbf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/rbf) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Fuse-X hosted Unix** | Compiles guest kernel and applications to native machine code under the C16 ABI. FXE loading, process contexts, disk/host-share adapters, terminal and graphics make it an alternative to running the Ripple instruction VM. | [fuse-x](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/fuse-x) · [2026-10-17](https://github.com/Ahineya/braintease/commit/b94ea2a809f85038a00ad0fcb59aadc215018e8b) |
| **Hosted window integration** | Bridges guest Nano-X clients to native windows. Nested desktop mode later offered one host window containing the desktop; the applications and shell have their own source under ports. | [fuse-x/nanox](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/fuse-x/nanox) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Host network helper** | The VM network helper and tests connect guest packets to a host interface. Protocol implementations also exist inside the guest. | [tools/network](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/network) · [2026-10-16](https://github.com/Ahineya/braintease/commit/04c808b4067d72b262980988039a036e3722ba2a) |
| **Freestanding x64 Riplix inside Braintease** | UEFI loader, kernel image, RAM/partition builders, machine boot tests and physical HP work. Machine instructions were x64 already; the old userspace ABI was C16. | [tools/x86\_64](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Platform and firmware-facing code** | UEFI, ACPI/PCI, interrupts/timers, storage, DMA, keyboard, touchpad, framebuffer/GX, radio and network device integration. | [tools/x86\_64/boot](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/boot) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Process memory design and fixture** | Scoped C model and tests for memory ownership in the freestanding port. | [tools/x86\_64/process-memory](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/process-memory) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Freestanding native math crate** | A nested no-std Rust library combining native floating arithmetic and pinned libm behind the C16 service interface. | [tools/x86\_64/math](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/math) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **x64 kernel integration** | Bootstrap, commands, execution, root image and system configuration tie the older userland to this platform. | [tools/x86\_64/riplix](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/riplix) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Hardware utilities** | Keyboard/touchpad checks, network readiness, radio utility/daemon and reboot client for the older x64 system. | [tools/x86\_64/userland](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/userland) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Input bring-up** | Linux capture and checking tools document the path from HP input hardware to the guest. | [tools/x86\_64/input](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/input) · [2026-10-22](https://github.com/Ahineya/braintease/commit/c8852c00499372ccc352e3c6baa8f3b62c400b72) |
| **x64 desktop experiment** | Builds and stages display fixtures, a desktop core, screenshot tool and packages, with separate QEMU and physical observations. | [tools/x86\_64/graphics](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/graphics) · [2026-10-22](https://github.com/Ahineya/braintease/commit/c8852c00499372ccc352e3c6baa8f3b62c400b72) |
| **Terminal application port wave** | Packages mux, Commander, Rift and a separately accepted Levee for the x64 C16 target. An executable built for this wave is still tied to its SDK/loader. | [tools/x86\_64/tui-wave](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/tui-wave) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **HP Envy hardware notebook** | Recovery, firmware/boot, input, storage and network findings. The terminal and Graphite trials have separate receipts, limitations and human observations. | [tools/x86\_64/hardware](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/hardware) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **DualSense research** | A side project committed with x64 graphics work. An offline corpus of 17 firmware containers, updater provenance, protocol observations and tests document the controller independently of the OS build. It was included in the Riplix export. | [research/dualsense](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/research/dualsense) · [2026-10-22](https://github.com/Ahineya/braintease/commit/c8852c00499372ccc352e3c6baa8f3b62c400b72) |

## Applications and ports

### Guest languages, tools and communication

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **V7 Bourne shell** | The guest shell uses upstream sources plus Ripple input, prompt and job-control adaptations. The independent native Riplix chose dash for its first production shell. | [ports/fuzix/upstream/Applications/V7/cmd/sh](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Applications/V7/cmd/sh) · [2026-10-16](https://github.com/Ahineya/braintease/commit/3b46ec15b4dbfa7edeb3a4641020f449c4419728) |
| **MWC utilities** | Sources for find, test, expr, make and m4 join the Unix tool shelf. Guest Make is also a toolchain bootstrap dependency. | [ports/fuzix/upstream/Applications/MWC](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Applications/MWC) · [2026-10-16](https://github.com/Ahineya/braintease/commit/0f6cf5c65c6bdb6d42379ea9678118060e143f48) |
| **Levee** | A small vi-style editor port with terminal/key adaptations. Related names include the separate line editor `ed`, `vile` and the original RFL editor Rift. | [ports/fuzix/upstream/Applications/levee](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Applications/levee) · [2026-10-16](https://github.com/Ahineya/braintease/commit/3b46ec15b4dbfa7edeb3a4641020f449c4419728) |
| **Picol and Tcl shell** | Small Tcl interpreter with guest extensions and shell aliases. Guest build tooling uses the little language directly. | [ports/fuzix/upstream/Applications/TCL](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Applications/TCL) · [2026-10-16](https://github.com/Ahineya/braintease/commit/3b46ec15b4dbfa7edeb3a4641020f449c4419728) |
| **One True Awk** | The upstream AWK implementation and Ripple support code, including guest formatting, add a substantial language to shell pipelines. | [ports/fuzix/awk](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/awk) · [2026-10-16](https://github.com/Ahineya/braintease/commit/a19fa39c55c51c8e9302b9d712b1a8384206b74a) |
| **Unix BF interpreter** | Runs BF as a guest command. This is another route back to the repository’s first language. | [ports/fuzix/ripple/bf.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/ripple/bf.c) · [2026-10-17](https://github.com/Ahineya/braintease/commit/b94ea2a809f85038a00ad0fcb59aadc215018e8b) |
| **Unix networking utilities** | Source family for HTTP get, DNS query, echo and NTP date tools. Separate Ripple programs supply ping, interface configuration, Telnet and Telnet service. | [ports/fuzix/upstream/Applications/netd](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Applications/netd) · [2026-10-17](https://github.com/Ahineya/braintease/commit/b94ea2a809f85038a00ad0fcb59aadc215018e8b) |
| **System BASIC** | Original terminal-first C interpreter with QBasic-style syntax. Its first substantial application, Phillip Gervais’s **Granny Bingo**, makes a 99-year-old manage money and health until age 100; it also exercises file saves. [ports/basic/examples/granny.bas](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/basic/examples/granny.bas) | [ports/basic](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/basic) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Syma** | A C16 implementation of term rewriting, module loading, evaluation, effects, terminal REPL and a symbolic worksheet. Reference tests use JS on the host. The shipped examples are projects within this port. | [ports/syma](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Syma module library** | Core pattern/sequence/string operations, JSON lexing and round-trip encoding, algebraic simplification, effects, zippers and object-system desugaring. | [ports/syma/library](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/library) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Languages written in Syma** | BF, a Prolog-like rule language, a Syma parser, small DSLs, RPN translation and evaluation, HTML output and unary arithmetic. The binary experiment is an empty tracked file. The project shelf below gives each a source address. | [ports/syma/examples/experiments](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **VM in Syma** | Register file, RAM and machine rules in three modules. A separate family under `todo` implements a Todo model/filter/list, and `oop` preserves worked object examples. | [ports/syma/examples/vm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/vm) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Syma notebooks** | Saved notebooks on BF optimization, a maze solver, an archiver, big-integer Fibonacci, group cancellation, functional programming and unary arithmetic. Filename dates predate the October 2026 import. | [ports/syma/examples/notebooks](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/notebooks) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Syma worksheet** | Editable symbolic cells, evaluation/display and a terminal UI, with saved worksheets. Code cells from older notebooks can be fed to the REPL; the port records no direct notebook runner. A frontend built on the rewriting environment. | [ports/syma/WORKSHEET.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/WORKSHEET.md) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **QuickJS C16** | Adapts JS representation, Unicode/regexp, numeric conversion and embedding interfaces to 16-bit C bytes. Terminal `js`, a REPL, modules and Promise examples ran on both guest targets; integration as a NetSurf JS engine remained separate. | [ports/quickjs](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/quickjs) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **JavaScript data pipelines** | A QuickJS-embedding executable provides jlines, jobj, jmap, jfilter, jreduce, jsort and jtext. The aliases expose different transformations within ordinary shell pipelines. | [ports/jpipe](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/jpipe) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **RFL Commander** | A two-panel terminal file manager with operations, dialogs, keyboard/mouse handling, listings and switchable themes. Later ported to native macOS and exported with RFL. | [rfl/apps/commander](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/commander) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Rift** | A programmer’s terminal editor with tabs, Turbo-style menus, vi commands and a shared C gap-buffer/text engine. Its graphical cousin `lvedit` uses the same text core. | [rfl/apps/rift](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/rift) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Telegram guest client** | C MTProto, networking, account state, QR sign-in and message handling plus RFL bindings and a themed curses client. The application supports chat lists, history and text messages. [rfl/apps/telegram](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/telegram) | [ports/telegram](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/telegram) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Fuse Chat** | A terminal ChatGPT client with its own conversation history, composer, streaming and tools. Guest networking carries the session; a Mac helper handles initial browser sign-in. [ports/fuzix/manual/man1/chat.1](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/manual/man1/chat.1) | [ports/chat](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/chat) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Music and wavplay** | A guest WAV streaming/playback engine supports an RFL playlist/file-browser UI and a separate command-line player. [rfl/apps/music](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/music) | [ports/music](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/music) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **pkg** | Portable archive engine, repository metadata, dependency checks, install/remove transactions and an RFL command frontend. The x64 bootstrap can use the C CLI directly. [rfl/apps/pkg](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/pkg) | [ports/pkg](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/pkg) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Package production and repository** | Catalog preparation, bootstrapping, publishing and a nested Caddy/launchd repository service for the mini. Packages combine binaries with shared data, themes and notices. | [tools/packages](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/packages) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Service supervisor** | `svcd`, `svc` and `console-session`: supervise services, control them locally and apply login/startup policy. INI profiles also distinguish installed services from activated ones. | [ports/services](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/services) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Lynx terminal browser** | Real Lynx/libwww and guest curses, DNS, TCP and verified TLS. Links, GET forms and remote terminal browsing have guest acceptance records. | [ports/lynx](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lynx) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **NetSurf graphical browser** | Real HTML/CSS engine behind a Nano-X frontend. Locally adapted HTTP, cache, image and font subsystems support links, forms, scrolling and bounded image formats. JS integration remained open. | [ports/netsurf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/netsurf) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Ripple Web fonts** | Derived Liberation bitmap strikes, generator, source provenance and the bundled font asset let the C16 browser draw text offline. | [ports/netsurf/fonts](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/netsurf/fonts) · [2026-10-19](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) |
| **TLS and trust roots** | Guest wolfSSL client, a curated root set, adaptation/audit tools and HTTP integration serve multiple applications. | [ports/tls](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/tls) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **SSH and SFTP** | Experimental guest wolfSSH client/server and stateless crypto support. The port records OpenSSH interoperability and file-transfer checks, including x64 work under the inherited ABI. The later native LP64 network milestones have their own evidence. | [ports/ssh](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/ssh) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **YouTube Music feasibility** | A pinned player fixture, QuickJS and two extraction backends compare guest transformations to host expectations. The October checkpoint records tested fixture gates and a cold preparation timeout; the proposed player had not shipped. | [ports/ytmusic/extraction](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/ytmusic/extraction) · [2026-10-22](https://github.com/Ahineya/braintease/commit/b4b1c7db512ff905a1971f166802a0713ee4974f) |
| **Opus codec audit** | Compile matrix for representative libopus decoder units under C16. A prerequisite investigated for the proposed media client. | [ports/opus](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/opus) · [2026-10-22](https://github.com/Ahineya/braintease/commit/b4b1c7db512ff905a1971f166802a0713ee4974f) |

### Graphics and games

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **GX and graphical terminal** | Shared window/panel/session interfaces, raster tests, terminal model, keyboard/pointer handling and bitmap font underneath graphical clients. | [ports/graphics](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/graphics) · [2026-10-17](https://github.com/Ahineya/braintease/commit/b94ea2a809f85038a00ad0fcb59aadc215018e8b) |
| **Microwindows / Nano-X** | Guest display server, client library, NanoWM and NXDSKTOP. On RVM a guest desktop occupies a host window. Fuse-X can surface native windows separately. | [ports/nanox](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/nanox) · [2026-10-17](https://github.com/Ahineya/braintease/commit/b94ea2a809f85038a00ad0fcb59aadc215018e8b) |
| **Nano-X clients and extensions** | nxterm connects to a real PTY; nxdraw tests drawing; nxview is an image viewer. Dialog, file selector, calculator, eyes, clock, Tetris and **Roaches** populate the desktop. Clipboard, workspace and image operations have their own client/server protocols. | [ports/nanox/ripple](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/nanox/ripple) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **First FuseDE and Slate** | Nano-X desktop experiments include workspace controls, skin showcase, pinned Lucide raster masks, the original Slate theme and a theme-generation pipeline. Assets and policy survived the shift to Graphite. | [ports/fusede](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fusede) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Application catalog** | Declarative entries describe launchable GUI and terminal apps. Pins, application identity and grouping influenced the Graphite dock and later native desktop. | [ports/fusede/catalog](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fusede/catalog) · [2026-10-22](https://github.com/Ahineya/braintease/commit/c8852c00499372ccc352e3c6baa8f3b62c400b72) |
| **Graphite on LVGL** | A C16 GX adapter, shared Graphite controls, plots, tabs, forms, typography and shell. **lvcalc** calculates, **lvselect** selects files, **lvgallery** demonstrates controls, **lvdata** explores CSV/TSV and plots, **lvedit** edits documents. The separate **fusedeshell** supplies catalog, menus and dock. | [ports/lvgl](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lvgl) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Desktop renderer and policy** | Shared Rust desktop/session, dock, drawing, text, icon and font resources support the hosted/single-window desktop and the x64 work. | [libraries/graphics](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/graphics) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **SDL 1.2 software port** | Software surfaces, GX windows, input and bounded PCM for gameplay. Includes graphics and audio demos. Serves LGeneral without a Nano-X server. | [ports/sdl](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/sdl) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **SDL_mixer-compatible effects** | Small original implementation of the PCM/effects portion of the SDL_mixer API. The LGeneral port consumes it. | [ports/sdl/mixer](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/sdl/mixer) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **LGeneral** | The original strategy engine with free K.u.k. General content, 22 WWI scenarios and a branching campaign in a Fuse-X window. | [ports/lgeneral](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lgeneral) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **NetHack** | RCC build of the game with guest data-generation tools, terminal interface and a distinct Nano-X tile frontend. [ports/nethack/nx](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/nethack/nx) | [ports/nethack](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/nethack) · [2026-10-19](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) |
| **Klotski** | GNOME’s 28 sliding-block puzzles and artwork adapted to portable C and Nano-X, then carried to a standalone Mac application. | [ports/klotski](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/klotski) · [2026-10-19](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) |
| **Kolf** | Reimplemented minigolf simulation, course loader and Nano-X frontend with eight courses and 128 holes. The later Mac app reuses the game. | [ports/kolf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/kolf) · [2026-10-19](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) |
| **Shikaku** | Original rectangle-partition game with authored, uniquely solvable boards, selection logic and a Slate/gold Nano-X UI. | [ports/shikaku](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/shikaku) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Simon Tatham’s Portable Puzzles** | Forty upstream games, generators, solvers and the midend share one Nano-X frontend and searchable launcher. All forty are indexed below. | [ports/puzzles](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Unix games** | Tiny Sokoban and level data, Hamurabi and cowsay. V7 supplies Hunt the Wumpus separately. The port has game-specific manuals and a Sokoban image/level builder. | [ports/fuzix/upstream/Applications/games](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Applications/games) · [2026-10-16](https://github.com/Ahineya/braintease/commit/3b46ec15b4dbfa7edeb3a4641020f449c4419728) |
| **First Doom graphics project** | WAD reading, palette/TITLEPIC decoding, equivalent C/BFM experiments and BFM startup, graphics, MMIO and stdio macros. This historical directory was removed; the shareware WAD continued under `ports/doom/assets`. | [c-test/examples/doom](https://github.com/Ahineya/braintease/tree/2e9990f014bfa83c9b53a95b655055b673d790bd/c-test/examples/doom) · [2025-08-21](https://github.com/Ahineya/braintease/commit/ef896273eaf87a53f80740eb2e29d1f102a915f0) · historical |
| **DoomGeneric on Ripple C** | The complete engine is a different milestone from the early picture loader and the TEXT40 Doom-style demo. RVM reached E1M1, RCC produced a native build, and guest OS builds followed. The port records a user-confirmed first title frame on the BF host; full BF gameplay remained unverified. [ports/doom/README.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/README.md) | [ports/doom](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom) · [2026-10-12](https://github.com/Ahineya/braintease/commit/74424130f0f0f2cac8289789dffbb79f686d5e5e) |
| **Unix Doom port** | Guest platform/audio adapters and build tests for Fuse-X and Riplix. Related pieces include PCM effects, OPL3 music, a saved demo state and scene replay. | [ports/doom/guest](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/guest) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Doom asset and regression workshop** | Repacking and validating WAD data, independent renderer/texture/sprite fixtures, numeric and pixel comparisons, input replay, native comparison and profiling. These tools isolated compiler, VM and port changes from one another. | [ports/doom/tools](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/tools) · [2026-10-12](https://github.com/Ahineya/braintease/commit/74424130f0f0f2cac8289789dffbb79f686d5e5e) |
| **Preserved title-picture milestone** | A separate fixture inside the full port preserves the earlier graphics test even after the original C-example directory disappeared. | [ports/doom/tests/titlepic](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/tests/titlepic) · [2026-10-12](https://github.com/Ahineya/braintease/commit/6042045446332ff4b8ed68c8bc3a2e37d7ee7bba) |
| **DVUS** | Domino falling-block game. A Luau source identifies its earlier Odinis/Phaser lineage; the C port maps its playfield onto the Ripple RGB565 display. [c-test/examples/dvus.luau](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/dvus.luau) | [c-test/examples/rgb565\_dvus.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rgb565_dvus.c) · [2026-08-18](https://github.com/Ahineya/braintease/commit/aca27800d065f27df744e5b8d781bb74aaba07a4) |

One file records a particularly good round trip through the project. In 2025 the generalized BFM expander tested whether macros could emit assembly. The later BFM Doom title-picture demo actually uses that route: it expands to Ripple assembly, supplies its own startup, links without a C runtime and reads an IWAD from block storage. The neighboring C title-picture demo exists to match its output. The complete Doom engine and the exported BF CPU add two further layers to a story that a search for “Doom in Brainfuck” collapses into one claim. [src/rnd/generalized-macro-expander/SUMMARY.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/rnd/generalized-macro-expander/SUMMARY.md) · [scripts/run-bfm-doom.sh](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/scripts/run-bfm-doom.sh) · [ports/doom/tests/titlepic](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/tests/titlepic) · [ports/doom/README.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/README.md)

### Libraries beneath the applications

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Text engine** | Gap buffer, undo, wrapping, Unicode and syntax cells used by Rift and the graphical editor; includes JavaScript and Syma syntax rules. | [libraries/text](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/text) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Unicode** | UTF-8, grapheme boundaries, terminal widths and bitmap glyphs for text-mode rendering. | [libraries/unicode](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/unicode) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **INI** | Ordered configuration reader used by themes, apps and service profiles. | [libraries/ini](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/ini) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Terminal theming** | Semantic roles and color styles can be loaded separately from their installation into curses. | [libraries/tui-theme](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/tui-theme) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Image codecs** | Bounded PNG/GIF/JPEG/BMP decoding and RGBA/RGB565 conversion serve viewers and the browser. | [libraries/image](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/image) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **QR** | A bounded encoder and packed-row representation produce QR output suitable for a guest terminal. | [libraries/qr](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/qr) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Deflate and gzip** | Shared decompression infrastructure for archives and guest applications. | [libraries/deflate](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/deflate) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |

## The Riplix extraction

October 22, 2026 has two firsts. Braintease’s final x64 commit was already running a desktop. Riplix’s first commit exported 11,287 files from that exact revision into a repository with **no Git parent**. All 11,287 paths, Git blob IDs and modes match the source tree. The archived SHA-256 digest for each file was also checked against the original Braintease blob. The two other files in the import tree are its provenance records. The *next* commit established the independent architecture and checks. [b4b1c7db](https://github.com/Ahineya/braintease/commit/b4b1c7db512ff905a1971f166802a0713ee4974f) · [ac344ceb](https://github.com/Ahineya/riplix/commit/ac344cebb47dcff8c63f4071bd9ea962824e4493) · [9a1f9fd2](https://github.com/Ahineya/riplix/commit/9a1f9fd227c3b647cbb70c21d2e0d35f076ad95a) · [PROVENANCE.json](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/PROVENANCE.json) · [provenance/braintease-files.json](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/provenance/braintease-files.json)

| Braintease lineage | What crossed the boundary | What the successor did with it |
| --- | --- | --- |
| Web IDE, BFM, Ripple tools | Selected Rust assembler and macro expander crossed. The IDE/Electron, standalone Rust BF interpreter, RBF and RBT stayed behind. | Imported RVM/device dependencies kept needing the assembler, which in turn depended on the expander. Their presence in Riplix was a build dependency, not a promise to develop a new BF IDE. [docs/migration/README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/migration/README.md) |
| Ripple VM and Unix profiles | RVM core, FUZIX sources and Fuse-X crossed. The RVM browser distribution and minimal BF shell were explicit exclusions. | C16 remained an inherited/reference boot option. Hosted Fuse-X was later explicitly deferred. [PROVENANCE.json](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/PROVENANCE.json) · [9e3b3fa3](https://github.com/Ahineya/riplix/commit/9e3b3fa32b198d644be92413bdd70abaab53a7f0) |
| C compilers | RCC, RCC IR, native/Wasm support, portable toolchain and fixtures crossed. Experimental rust-rcc stayed in Braintease. | Native kernel/app work chose conventional C tools, ELF64 and a new SDK. Older source remained available for bootstrap, behavior and regression work. [README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/README.md) |
| RFL and applications | Compiler, editor services, libraries, Commander, Rift, music, pkg, Telegram and TodoMVC source crossed. | Native RFL shed the RCC/BF/RVM/Wasm dependency chain. Commander gained a native Mac route; the existence of another app’s inherited source does not certify a native LP64 port. [rfl/README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/README.md) · [rfl/apps/commander/README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/commander/README.md) |
| Kernel and HP | UEFI, hardware, graphics, radio, storage and package work crossed. | The new protected native kernel reused platform knowledge and components. The earlier C16 SSH/desktop trial and the later native Wi-Fi/Telnet trial are separate observations. [kernel/README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/README.md) · [docs/today.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/today.md) |
| Unix ports, games and artwork | Application, upstream and resource trees largely kept their paths. | Some remained reference ports, others became native consumers. Calculator/Gallery joined the native desktop. Klotski, Kolf and Portable Puzzles became native Mac bundles via SDL and Nano-X. [ports/fusede/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/fusede/native) · [ports/macos](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/macos) |
| DualSense | Committed research and provenance crossed with the selected tree. | The corpus remained a separate research line. No kernel dependency follows from its presence in the export. [research/dualsense](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/research/dualsense) |

### Import ledger

Counts compare Braintease’s final tree, the manifest of files actually exported, and Riplix’s final main tree. The last column counts original paths whose blob **and mode** still match Braintease at the Riplix tip. New files in a directory contribute only to its Riplix total; a smaller identical count can mean deletion or modification. Each row covers a top-level directory; root files are combined.

| Path | Braintease | Exported | Riplix tip | Still identical |
| --- | ---: | ---: | ---: | ---: |
| `(root files)` | 28 | 8 | 13 | 4 |
| `.ai` | 0 | 0 | 39 | 0 |
| `.claude` | 3 | 0 | 0 | 0 |
| `.cursor` | 1 | 0 | 0 | 0 |
| `.github` | 0 | 0 | 5 | 0 |
| `BrainfuckMacro.tmbundle` | 3 | 0 | 0 | 0 |
| `build-resources` | 13 | 0 | 0 | 0 |
| `c-test` | 2,082 | 2,082 | 2,082 | 2,082 |
| `docs` | 135 | 135 | 288 | 122 |
| `electron` | 2 | 0 | 0 | 0 |
| `fuse-x` | 104 | 104 | 104 | 103 |
| `include` | 0 | 0 | 52 | 0 |
| `kernel` | 0 | 0 | 275 | 0 |
| `libraries` | 98 | 98 | 109 | 96 |
| `net` | 0 | 0 | 134 | 0 |
| `ports` | 6,883 | 6,852 | 6,970 | 6,817 |
| `provenance` | 0 | 0 | 2 | 0 |
| `public` | 17 | 0 | 0 | 0 |
| `rbf` | 48 | 0 | 0 | 0 |
| `rbt` | 4 | 0 | 0 | 0 |
| `rcc-backend` | 88 | 88 | 88 | 88 |
| `rcc-codegen` | 6 | 6 | 6 | 6 |
| `rcc-common` | 6 | 6 | 6 | 6 |
| `rcc-driver` | 10 | 10 | 10 | 10 |
| `rcc-frontend` | 88 | 88 | 88 | 88 |
| `rcc-ir` | 23 | 23 | 23 | 23 |
| `rcc-native` | 29 | 29 | 29 | 28 |
| `rcc-native-runtime` | 30 | 30 | 30 | 30 |
| `rcc-portable` | 377 | 377 | 377 | 377 |
| `rcc-preprocessor` | 14 | 14 | 14 | 14 |
| `rcc-test` | 40 | 40 | 40 | 40 |
| `rcc-wasm` | 61 | 61 | 61 | 61 |
| `research` | 60 | 60 | 60 | 60 |
| `rfl` | 479 | 479 | 456 | 272 |
| `runtime` | 128 | 128 | 128 | 128 |
| `rust-rcc` | 64 | 0 | 0 | 0 |
| `rvm` | 148 | 131 | 131 | 131 |
| `scripts` | 61 | 47 | 181 | 46 |
| `src` | 320 | 80 | 80 | 80 |
| `tests` | 0 | 0 | 168 | 0 |
| `tools` | 311 | 311 | 339 | 289 |
| `userspace` | 0 | 0 | 342 | 0 |
| `vscode-bfmacro` | 4 | 0 | 0 | 0 |
| **Total** | **11,768** | **11,287** | **12,730** | **11,001** |

### Cross-repository project concordance

The ledger above counts directories at the top level. This concordance follows individual projects, including the ones most easily mistaken for active native ports. It compares the exact founding Riplix tree with the audited Riplix main tip, covering changes to file contents, modes and membership. A row that says “same tree” can still have gained a new consumer elsewhere. The Mac games are a good example. A “no source at import” entry marks the split point for a project left in Braintease. Overlapping parent/child rows are intentional.

<details>
<summary>Open the project-by-project comparison</summary>

| Project path at extraction | At founding import | At Riplix main tip |
| --- | ---: | --- |
| [src/components](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/components) | 0 | Stayed in Braintease |
| [src/services/ripple-assembler](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/ripple-assembler) | 0 | Stayed in Braintease |
| [src/ripple-asm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/ripple-asm) | 42 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/src/ripple-asm) |
| [src/bf-macro-expander](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/bf-macro-expander) | 38 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/src/bf-macro-expander) |
| [src/rust-bf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/rust-bf) | 0 | Stayed in Braintease |
| [electron](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/electron) | 0 | Stayed in Braintease |
| [rbt](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rbt) | 0 | Stayed in Braintease |
| [rbf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rbf) | 0 | Stayed in Braintease |
| [rvm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm) | 131 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rvm) |
| [rvm/web](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm/web) | 0 | Stayed in Braintease |
| [c-test/examples/rOS](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rOS) | 35 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/c-test/examples/rOS) |
| [rcc-frontend](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-frontend) | 88 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-frontend) |
| [rcc-ir](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-ir) | 23 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-ir) |
| [rcc-backend](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-backend) | 88 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-backend) |
| [rcc-native](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native) | 29 | [1 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-native) |
| [rcc-native-runtime](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native-runtime) | 30 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-native-runtime) |
| [rcc-portable](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable) | 377 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-portable) |
| [rcc-wasm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm) | 61 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-wasm) |
| [rust-rcc](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc) | 0 | Stayed in Braintease |
| [runtime/net](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/runtime/net) | 43 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/runtime/net) |
| [rfl](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl) | 479 | [78 added, 106 changed, 101 removed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl) |
| [rfl/src/lower](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/src/lower) | 35 | 35 removed |
| [rfl/src/macros](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/src/macros) | 12 | [6 changed, 6 removed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/src/macros) |
| [rfl/std](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/std) | 65 | [13 changed, 1 removed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/std) |
| [rfl/lib](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/lib) | 19 | [5 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/lib) |
| [rfl/benchmarks](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/benchmarks) | 2 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/benchmarks) |
| [rfl/editors/intellij](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/editors/intellij) | 47 | [7 changed, 1 removed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/editors/intellij) |
| [rfl/editors/vscode](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/editors/vscode) | 4 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/editors/vscode) |
| [rfl/apps/commander](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/commander) | 13 | [2 added, 6 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/commander) |
| [rfl/apps/music](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/music) | 3 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/music) |
| [rfl/apps/pkg](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/pkg) | 1 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/pkg) |
| [rfl/apps/rift](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/rift) | 17 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/rift) |
| [rfl/apps/telegram](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/telegram) | 1 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/telegram) |
| [rfl/apps/todomvc](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/todomvc) | 7 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/todomvc) |
| [ports/basic](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/basic) | 12 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/basic) |
| [ports/chat](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/chat) | 30 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/chat) |
| [ports/doom](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom) | 342 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/doom) |
| [ports/fusede](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fusede) | 65 | [5 added, 13 changed, 1 removed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/fusede) |
| [ports/fuzix](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix) | 1056 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/fuzix) |
| [ports/graphics](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/graphics) | 19 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/graphics) |
| [ports/jpipe](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/jpipe) | 10 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/jpipe) |
| [ports/klotski](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/klotski) | 25 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/klotski) |
| [ports/kolf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/kolf) | 25 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/kolf) |
| [ports/lgeneral](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lgeneral) | 25 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/lgeneral) |
| [ports/lvgl](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lvgl) | 138 | [15 added, 9 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/lvgl) |
| [ports/lynx](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lynx) | 25 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/lynx) |
| [ports/music](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/music) | 20 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/music) |
| [ports/nanox](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/nanox) | 878 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/nanox) |
| [ports/nethack](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/nethack) | 1010 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/nethack) |
| [ports/netsurf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/netsurf) | 2209 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/netsurf) |
| [ports/opus](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/opus) | 3 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/opus) |
| [ports/pkg](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/pkg) | 18 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/pkg) |
| [ports/puzzles](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles) | 101 | [2 added, 4 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/puzzles) |
| [ports/quickjs](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/quickjs) | 130 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/quickjs) |
| [ports/sdl](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/sdl) | 51 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/sdl) |
| [ports/services](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/services) | 17 | [18 added, 8 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/services) |
| [ports/shikaku](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/shikaku) | 14 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/shikaku) |
| [ports/ssh](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/ssh) | 73 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/ssh) |
| [ports/syma](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma) | 111 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/syma) |
| [ports/telegram](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/telegram) | 49 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/telegram) |
| [ports/tls](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/tls) | 381 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/tls) |
| [ports/ytmusic](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/ytmusic) | 15 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/ytmusic) |
| [ports/fuzix/rbf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/rbf) | 0 | Stayed in Braintease |
| [fuse-x](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/fuse-x) | 104 | [1 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/fuse-x) |
| [tools/x86\_64](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64) | 292 | [28 added, 22 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tools/x86_64) |
| [tools/packages](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/packages) | 16 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tools/packages) |
| [research/dualsense](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/research/dualsense) | 60 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/research/dualsense) |
| [libraries/deflate](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/deflate) | 4 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/deflate) |
| [libraries/graphics](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/graphics) | 19 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/graphics) |
| [libraries/image](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/image) | 22 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/image) |
| [libraries/ini](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/ini) | 2 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/ini) |
| [libraries/qr](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/qr) | 6 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/qr) |
| [libraries/text](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/text) | 7 | [1 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/text) |
| [libraries/tui-theme](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/tui-theme) | 4 | [Same tree at both endpoints](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/tui-theme) |
| [libraries/unicode](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries/unicode) | 12 | [1 added, 1 changed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/unicode) |

</details>

## Independent Riplix

Riplix’s native sequence is unusually legible on its first-parent history. On October 22 one can follow ELF init → preemption → descriptors → launching children → pipes → console → fork/exec → dash. A day later the question had changed from “can we run a shell?” to which storage and network services could survive a real machine’s lifecycle. By October 24 the native graphical QEMU launcher could start a composed desktop. The recorded HP observation is narrower: the native machine booted, brought up Wi-Fi and accepted Telnet, then lost connectivity and needed manual recovery. [7fea64b6](https://github.com/Ahineya/riplix/commit/7fea64b65d0718a3a229988a93fb0f42783ca1dd) · [6ecd4a89](https://github.com/Ahineya/riplix/commit/6ecd4a89290c9ce0ce2895e9eb2bf8a3c4b49744) · [061bb0ca](https://github.com/Ahineya/riplix/commit/061bb0cad2c4b8a4ca097b973e33dc08412b8704) · [b76c93a3](https://github.com/Ahineya/riplix/commit/b76c93a32ecc352f3777dacaee9b440b3139ace5) · [e98dc863](https://github.com/Ahineya/riplix/commit/e98dc8639d2a3442d3eaa0bf7757333d8aadae8d) · [347381eb](https://github.com/Ahineya/riplix/commit/347381eb02d849d369d63ce2a0802e4ce4d66205) · [e494030b](https://github.com/Ahineya/riplix/commit/e494030be04087c972b57d873ec935441bd0354c) · [docs/today.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/today.md)

### Kernel, storage and the native SDK

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Native x86-64 kernel** | Independent execution and integration authority for protected ELF64 processes. Scheduling, private address spaces, signals, files, pipes, local sockets, event sources and GUI resources became identifiable subsystems. | [kernel](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel) · [2026-10-22](https://github.com/Ahineya/riplix/commit/9a1f9fd227c3b647cbb70c21d2e0d35f076ad95a) |
| **Public native ABI and SDK headers** | Syscall, process, descriptor, storage, network and graphics contracts use ordinary native byte/pointer layout. Statically linked native applications consume the SDK. | [include/riplix](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/include/riplix) · [2026-10-22](https://github.com/Ahineya/riplix/commit/9a1f9fd227c3b647cbb70c21d2e0d35f076ad95a) |
| **Executable loader** | Validates and maps protected ELF64 images. Early init and launch fixtures demonstrate the transition from inherited C16 images to independent processes. | [kernel/elf.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/elf.c) · [2026-10-22](https://github.com/Ahineya/riplix/commit/7fea64b65d0718a3a229988a93fb0f42783ca1dd) |
| **Process lifecycle** | CPU contexts, preemption, fork/exec/wait, process groups, signals, descriptor ownership and reaping underpin dash and independently launched apps. | [kernel/process.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/process.c) · [2026-10-22](https://github.com/Ahineya/riplix/commit/7fea64b65d0718a3a229988a93fb0f42783ca1dd) |
| **Native VM and shared memory** | Backing objects, aliases with restricted rights and per-process mappings underlie both private memory and shared graphics buffers. | [kernel/vm-backing.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/vm-backing.c) · [2026-10-24](https://github.com/Ahineya/riplix/commit/ede88c4e8073549c2706e17d4474816f1a970b79) |
| **Unix-domain streams** | Local IPC and descriptor passing let independent processes exchange capabilities, including display buffers. Waits, teardown and readiness have focused tests. | [kernel/local.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/local.c) · [2026-10-24](https://github.com/Ahineya/riplix/commit/4d7d711deaaf3be7201f74ed1d82dd54c74fdf69) |
| **Pollable events** | Native event, timer and signal sources and fd-wait integration support applications and the Wayland event loop. | [kernel/event-source.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/event-source.c) · [2026-10-24](https://github.com/Ahineya/riplix/commit/ac1ed87b9549ba93b76a4116c11c964ce2216aa7) |
| **Native filesystem integration** | Mounts immutable and writable volumes, handles block/partition mapping, file metadata and durability. The development image uses immutable `/vol` and journaled `/data`. | [kernel/fs](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/fs) · [2026-10-22](https://github.com/Ahineya/riplix/commit/f40d42f302baa17ee0552ae30215b7cdec369e7b) |
| **lwext4 port** | Pinned library, local patches, fixture images and crash/replay tests. The sequence proceeds through read-only ext4, writable integration and durable development storage. [a618f3dc](https://github.com/Ahineya/riplix/commit/a618f3dc71bfc2a9d0c1f3a2b142633bfc8fd89b) · [c1a9b752](https://github.com/Ahineya/riplix/commit/c1a9b752c6ebf50d9ae04d4b4655ab2add1ea0b0) · [1c1a0bab](https://github.com/Ahineya/riplix/commit/1c1a0bab35eea697c675e1e241f8582798698cc1) | [kernel/fs/lwext4](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/fs/lwext4) · [2026-10-22](https://github.com/Ahineya/riplix/commit/384bf5a989f681291c9870c9d4d549ddca3faf8e) |
| **Virtio transports** | PCI, split queues, block I/O/flush and network driver support QEMU development. Its storage and network paths have separate validation. | [kernel/drivers/virtio](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/drivers/virtio) · [2026-10-23](https://github.com/Ahineya/riplix/commit/1c1a0bab35eea697c675e1e241f8582798698cc1) |
| **NVMe** | Read-only and disposable write/recovery work, partition checks and HP preflight. QEMU validation, physical read-only observation and installation on a real disk have different evidence requirements. [410a2b56](https://github.com/Ahineya/riplix/commit/410a2b56ceffab8f4087220b9a090bb406ffa0a3) · [8a540f48](https://github.com/Ahineya/riplix/commit/8a540f488385b408f1180c0d096f56f7aa827c6c) | [kernel/drivers/nvme](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/drivers/nvme) · [2026-10-24](https://github.com/Ahineya/riplix/commit/ae9d586da567dcaf9f7b160d66c92e27bae1edf5) |
| **PS/2 input** | Native keyboard/mouse handling supplies the QEMU graphics path. Input observation and seat policy are distinct from the device transport. | [kernel/drivers/ps2](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/drivers/ps2) · [2026-10-23](https://github.com/Ahineya/riplix/commit/d19db7d081f5172b16823d4f3d0c4d791a24f87a) |
| **Native libc and startup** | LP64 allocations, strings, stdio, directory, signals, time, polling, mmap and socket wrappers. Startup assembly and the native linker script sit one level up in userspace. | [userspace/libc](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/libc) · [2026-10-22](https://github.com/Ahineya/riplix/commit/c219732e99ec497e5cbeacea0ca73e4d84329818) |
| **Allocator** | The TLSF integration supplies native userspace allocations; the libc subtree separately carries nanoprintf and selected musl routines for core, floating math, setjmp and temporary files. | [userspace/libc/tlsf](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/libc/tlsf) · [2026-10-22](https://github.com/Ahineya/riplix/commit/cd5702840783643593e9332f2352902fc9d0015c) |
| **Native Bourne-family shell** | Builds upstream dash 0.5.13.5 against the public SDK. Signals, pipes, terminal ownership and job control made it a real interactive shell. Early in-tree command runners and probes preserve the earlier stages. | [userspace/dash](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/dash) · [2026-10-22](https://github.com/Ahineya/riplix/commit/347381eb02d849d369d63ce2a0802e4ce4d66205) |
| **Native Unix utilities** | Selected upstream sbase programs and manuals. The first native shelf included ls, cat, head, wc, cut, uniq, tee, cmp, cksum, basename, dirname, printenv, unlink and date. [docs/native-utilities.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/native-utilities.md) | [userspace/sbase](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/sbase) · [2026-10-23](https://github.com/Ahineya/riplix/commit/6e6f9b74abf6faa76fb2b60a58565b97173440ed) |
| **Orderly reboot client** | Exercises a defined reboot syscall and admission/drain behavior with native storage and services; shares the wider power-management history with shutdown. | [userspace/reboot](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/reboot) · [2026-10-23](https://github.com/Ahineya/riplix/commit/b1d34d131c67e88b88ef4537fbaea6e6127d7c90) |
| **Shutdown client** | Native utility for service stop, filesystem drain and a safe-to-power-off state; independent of whether physical reboot recovery has been accepted. | [userspace/shutdown](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/shutdown) · [2026-10-23](https://github.com/Ahineya/riplix/commit/066eda0b6d7ba7096ce25ab2f25dee2a48331131) |

### Network, radio and service management

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Native lwIP** | Pinned IPv4/ARP/ICMP/UDP/TCP core, port layer and ICMP extensions. Wire fixtures and transport tests preceded kernel socket and NIC integration. | [net/lwip](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/net/lwip) · [2026-10-23](https://github.com/Ahineya/riplix/commit/0f84763b93dcd21a9a1cff5865647e24066b06e3) |
| **Kernel networking** | Address/configuration, native transport ownership, provider selection, datagrams, echo and readiness expose the stack to native processes. | [kernel/net](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/net) · [2026-10-23](https://github.com/Ahineya/riplix/commit/385b3c40e18f81edbb08d913b5a3fc906ab035b9) |
| **Network crypto support** | Source-attributed primitives and secret handling used at the native network boundary. | [kernel/net/crypto](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/net/crypto) · [2026-10-23](https://github.com/Ahineya/riplix/commit/17ee6fb4a75d1edaf795d803135d23e6c786f409) |
| **Reusable DNS resolver** | Wire codec, result contracts, engine, native transport and fixed configuration. It serves actual libc and diagnostic consumers. | [libraries/dns](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries/dns) · [2026-10-24](https://github.com/Ahineya/riplix/commit/a2d1165dc59fb08b92362946bc5d51cd9073bf56) |
| **libc name resolution** | Native address lookup and clock interfaces bind applications to the resolver. DNS lookup followed by a diagnostic echo is recorded separately from the wider ping utility goal. | [userspace/libc/address](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/libc/address) · [2026-10-24](https://github.com/Ahineya/riplix/commit/d13cba390b8105797ab0c51e3086cdb1256f2249) |
| **AX211 wireless bring-up** | Firmware preparation, DMA ownership, initialization, station attachment, packet processing, start/stop and lifecycle. Retained radio code and separated kernel/OS integration record a partial port to the actual HP. | [kernel/drivers/wifi](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/drivers/wifi) · [2026-10-23](https://github.com/Ahineya/riplix/commit/61693fd20af27c11c1b5fbefe0824115c9998b12) |
| **Runtime Wi-Fi management candidate** | Branch-only userland daemon, client, volatile profile and service definitions for native radio control. The all-refs register keeps these experiments traceable; their path is absent at the audited main tip. [8314d72e](https://github.com/Ahineya/riplix/commit/8314d72ea596e05d6539cf2a41f19412b373532d) · [92feb5db](https://github.com/Ahineya/riplix/commit/92feb5db0257b43823e4f9a750c803f7a9860f1d) | [ports/wifi](https://github.com/Ahineya/riplix/tree/608158698202c875575aaf0e34998eca9199d964/ports/wifi) · [2026-10-24](https://github.com/Ahineya/riplix/commit/2b5be0e26ab264cc5433e39060732b5c0b4f6e1c) · off-main |
| **Native Telnet service** | Reuses the line-shell consumer with native listener, session, I/O waits and cleanup. Remote boot, managed startup and console recovery had independent tests. | [userspace/remote](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/remote) · [2026-10-23](https://github.com/Ahineya/riplix/commit/18cf3100e2c7b42dafd57dc102f9733eec5fc0ec) |
| **Native service supervision** | Actual ELF64 svcd, svc and service-start with managed Telnet, restart and reverse-stop policy. This is a concrete native continuation of Braintease’s portable service manager. [docs/native-services.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/native-services.md) | [ports/services/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/services/native) · [2026-10-24](https://github.com/Ahineya/riplix/commit/282f063bdb1841a1ab3539ab948753ff6633d62e) |
| **Native HP trials** | Preserves the earlier C16 record and later native observations, rollback/fallback work and candidate identity. QEMU/virtio reachability and a real AX211 run are documented separately. | [tools/x86\_64/hardware](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tools/x86_64/hardware) · [2026-10-22](https://github.com/Ahineya/riplix/commit/ac344cebb47dcff8c63f4071bd9ea962824e4493) |
| **Hardware trial tooling** | Binds candidate images, records observations and preserves recovery context for a particular physical trial. | [scripts/hp-trial.py](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/scripts/hp-trial.py) · [2026-10-23](https://github.com/Ahineya/riplix/commit/0fd4e0c97cda085c834389c29461ec9fcd1791fd) |
| **Storage acceptance** | Device/partition behavior, writable storage and recovery are tested separately from normal boot. | [tests/storage](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tests/storage) · [2026-10-22](https://github.com/Ahineya/riplix/commit/384bf5a989f681291c9870c9d4d549ddca3faf8e) |
| **Network acceptance** | Consumer, resolver, wire and transport checks accompany the native host/QEMU campaigns. | [tests/network](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tests/network) · [2026-10-23](https://github.com/Ahineya/riplix/commit/0f84763b93dcd21a9a1cff5865647e24066b06e3) |
| **Reboot acceptance** | Dedicated tests for the orderly-power lifecycle. | [tests/reboot](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tests/reboot) · [2026-10-23](https://github.com/Ahineya/riplix/commit/b1d34d131c67e88b88ef4537fbaea6e6127d7c90) |
| **Remote-session acceptance** | Network-facing application behavior, session ownership and cleanup make up a separate test project. | [tests/remote](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tests/remote) · [2026-10-23](https://github.com/Ahineya/riplix/commit/18cf3100e2c7b42dafd57dc102f9733eec5fc0ec) |

### Desktop, games and the language handoff

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Kernel GUI services** | Provides native display/input resource ownership and surface access. Window placement and desktop policy live in userspace. | [kernel/gui.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/gui.c) · [2026-10-23](https://github.com/Ahineya/riplix/commit/e92dab950b16733d01ca5079aa99d8d31cb084bd) |
| **Retained-surface candidate** | Early off-main experiment with frame storage and composition. The later main desktop evidence is in the FuseDE native tree. [418a5c3f](https://github.com/Ahineya/riplix/commit/418a5c3f4fafc6fc55ece500b9728fe5c99a4eea) | [kernel/graphics](https://github.com/Ahineya/riplix/tree/418a5c3f4fafc6fc55ece500b9728fe5c99a4eea/kernel/graphics) · [2026-10-24](https://github.com/Ahineya/riplix/commit/418a5c3f4fafc6fc55ece500b9728fe5c99a4eea) · off-main |
| **libwayland** | Started with the host scanner and protocol generation. Later native adapters handled waits, events, wakeups, shared memory and connection lifetimes. Native desktop integration records the resulting clients/server. | [ports/wayland/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/wayland/native) · [2026-10-24](https://github.com/Ahineya/riplix/commit/fc262f51f9d9912b55bea70e48d61cce687dc751) |
| **libffi for Wayland** | Prepared a native calling interface for protocol dispatch; a separately identified dependency of the Wayland port. | [ports/wayland/native/ffi](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/wayland/native/ffi) · [2026-10-24](https://github.com/Ahineya/riplix/commit/29b406f6326de408b8db8c12fe5bf19b5074d8d9) |
| **wlroots compositor foundation** | Adapts software output, scene/surfaces, seat, buffer backing and teardown. The native FuseDE manager uses this engine and tinywl-derived window policy. | [ports/wlroots/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/wlroots/native) · [2026-10-24](https://github.com/Ahineya/riplix/commit/78afbace5ff196ddd51955c46897d2d8b70ebdc5) |
| **Pixman** | Authenticated upstream software renderer and native composition diagnostic. This is the raster path in the native desktop. | [ports/pixman/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/pixman/native) · [2026-10-24](https://github.com/Ahineya/riplix/commit/b7f146b08edf9a4d02ac72b1399abe7c5c88fe76) |
| **libxkbcommon** | Host layout compilation plus a native keyboard consumer and keymap handling for the desktop. | [ports/xkbcommon/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/xkbcommon/native) · [2026-10-24](https://github.com/Ahineya/riplix/commit/966f570feb5aa750c682e0ff766ece7e0c46eebc) |
| **FuseDE compositor and shell** | Independent Calculator and Gallery windows, focus, move/resize, dock, menus, app launch/exit and recovery to dash. Pinned Wayland, wlroots, Pixman and xkbcommon power it. Server-side Graphite frames followed in [567656f5](https://github.com/Ahineya/riplix/commit/567656f56194c0e2d8c02b2f7d9239c38acac4ef). | [ports/fusede/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/fusede/native) · [2026-10-24](https://github.com/Ahineya/riplix/commit/56044256c66e2263c39a7840ece5b770c03efc0e) |
| **Graphite native clients** | Calculator and Gallery acquired native SDK/Wayland paths. The same images can also use the exclusive GUI path. Native desktop acceptance applies to those two applications. [ports/fusede/native/README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/fusede/native/README.md) | [ports/lvgl](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/lvgl) · [2026-10-22](https://github.com/Ahineya/riplix/commit/ac344cebb47dcff8c63f4071bd9ea962824e4493) |
| **Desktop entry** | User-facing native launcher/integration for entering the desktop from the shell. Graphical QEMU launches start FuseDE by default at [e494030b](https://github.com/Ahineya/riplix/commit/e494030be04087c972b57d873ec935441bd0354c). | [userspace/desktop.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/desktop.c) · [2026-10-24](https://github.com/Ahineya/riplix/commit/3db09d4ebdde67e126c3321fa305fb92d6b37874) |
| **Spaces and composable windows** | Agreed product model for recursive tiling, tabs and grouped windows. Recorded as requirements for later work. | [docs/graphics/spaces-and-windows.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/graphics/spaces-and-windows.md) · [2026-10-24](https://github.com/Ahineya/riplix/commit/e50ca1a362136c99516163353ab85d8194b13b3d) |
| **Application cooperation** | Deferred research about applications offering explicit capabilities and cooperating inside or across groups. A proposal with its own history. | [docs/research/app-cooperation.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/research/app-cooperation.md) · [2026-10-24](https://github.com/Ahineya/riplix/commit/e50ca1a362136c99516163353ab85d8194b13b3d) |
| **Three native Mac game bundles** | Klotski, Kolf and Portable Puzzles reuse the Nano-X game clients with a pinned graphics library, SDL window/input integration and a native launcher. Follow-ups dealt with fractional/natural scrolling and all 40 original help screens. [8c53e942](https://github.com/Ahineya/riplix/commit/8c53e9426cedbaa3e5a8bda12549d5fcffc637dd) · [892acb3d](https://github.com/Ahineya/riplix/commit/892acb3d4084c9913cd2b737db1107b70e9c3edc) | [ports/macos](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/macos) · [2026-10-25](https://github.com/Ahineya/riplix/commit/7655fd7c26dac1fe63bd0c16c1b31f58ed767b62) |
| **New RFL compiler core** | RFL MIR, target layout and direct Cranelift code generation for native macOS and Riplix x64. C interop uses explicit declarations and Clang objects. Old RCC/C16 lowering and the macro execution path were retired here. | [rfl/src/modern](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/src/modern) · [2026-10-23](https://github.com/Ahineya/riplix/commit/b514dd192acdb415fe1dc48dd07709c7edbd7b22) |
| **Native RFL runtime** | Native text, ownership and allocation hooks plus a host runtime adapter. Platform-specific code is split into common, macOS and Riplix directories. | [rfl/native-runtime](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/native-runtime) · [2026-10-23](https://github.com/Ahineya/riplix/commit/b514dd192acdb415fe1dc48dd07709c7edbd7b22) |
| **Platform libraries** | POSIX and runtime adapters, Mac curses and mouse integration. These make the shared application source usable across targets. | [rfl/platform](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/platform) · [2026-10-23](https://github.com/Ahineya/riplix/commit/b514dd192acdb415fe1dc48dd07709c7edbd7b22) |
| **Commander on native macOS** | The two-panel manager acquired a native Mac terminal implementation. It is one of the explicitly named projects exported with the compiler. | [rfl/apps/commander](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/commander) · [2026-10-22](https://github.com/Ahineya/riplix/commit/ac344cebb47dcff8c63f4071bd9ea962824e4493) |
| **Native RFL file tool** | Smaller command-line consumer of the same POSIX boundary: lists directories, reads files and exercises the Riplix SDK in native userland. | [rfl/apps/files](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/apps/files) · [2026-10-23](https://github.com/Ahineya/riplix/commit/b514dd192acdb415fe1dc48dd07709c7edbd7b22) |
| **Native ABI and integration fixtures** | Native probes for process/VM behavior, kernel resources, networking, graphics, drivers and files. Nested Wayland connection/fixed-point consumers test actual upstream boundaries. | [tests/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tests/native) · [2026-10-22](https://github.com/Ahineya/riplix/commit/9a1f9fd227c3b647cbb70c21d2e0d35f076ad95a) |

**Second historical transition, November 18, 2026.** Riplix froze the in-tree compiler from `892acb3d` in [075eb02f](https://github.com/Ahineya/riplix/commit/075eb02f50e9eab4018831dfc612d3b912cb6f13). The standalone repository independently begins with “Extract modern RFL and Commander into a standalone native toolchain.” It retained the native compiler and Commander; Riplix continued to use its pinned copy for its own SDK/QEMU checks. This is the outgoing boundary of this two-repository archive. [Standalone RFL founding commit](https://github.com/Ahineya/rfl/commit/a4feb83af7f763e7541af74f6259fa26cab152e3) · [rfl/README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/README.md)

### Infrastructure that became projects

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Remote build coordinator** | Reservations, host identity, job supervision and housekeeping for the mini and Linux build hosts. Kernel validation and infrastructure validation have separate receipts. [docs/remote-builds.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/remote-builds.md) | [scripts/remote-build.py](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/scripts/remote-build.py) · [2026-10-23](https://github.com/Ahineya/riplix/commit/0dbb0b3a96c9e8007e7431b4ff52949ce185f188) |
| **Agent mail** | A host tool for the named development crew, with message routing, history and tests. The manual route for Claude and later retirement make this a historical subsystem. | [scripts/ai-mail.py](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/scripts/ai-mail.py) · [2026-10-23](https://github.com/Ahineya/riplix/commit/771ed4132fa50e9683666df1bcd6b93eafca5432) |
| **Crew, handoffs and interfaces** | Steve, Bill, John, Frank, Gaylord and Elizabeth recur across kernel, radio, storage, userspace, infrastructure and coordination. Alice worked on graphics, Craig on product research and Dennis on review. Roles and handoffs were dated practices. [493c39be](https://github.com/Ahineya/riplix/commit/493c39be8bbb172f372ccfa89323945e4bf341db) | [.ai](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/.ai) · [2026-10-23](https://github.com/Ahineya/riplix/commit/771ed4132fa50e9683666df1bcd6b93eafca5432) |
| **Delivery and CI** | Issue forms, ordinary checks and a manual Linux overflow workflow. The Git history preserves the work-selection and review policy as well as the software delivered through it. | [.github](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/.github) · [2026-10-22](https://github.com/Ahineya/riplix/commit/9a1f9fd227c3b647cbb70c21d2e0d35f076ad95a) |
| **Evidence archive** | An initial release archived 1,608 original files totaling 50,295,696 bytes with a path/size/hash index; later groups have their own records. A removed receipt directory can therefore still be located and dated. | [docs/evidence-archives](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/evidence-archives) · [2026-10-24](https://github.com/Ahineya/riplix/commit/b6ce683c011de2c8746ee8dbcc0ca0f28b083e03) |
| **QEMU launcher** | Selects the native boot workflow and supports the development loop; later default graphical startup and a console option are recorded separately from inherited boot. | [tools/x86\_64/run.py](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/tools/x86_64/run.py) · [2026-10-22](https://github.com/Ahineya/riplix/commit/7fea64b65d0718a3a229988a93fb0f42783ca1dd) |

## Program collections

### Projects inside other projects

| Project | History and relationship | Evidence · first appearance |
| --- | --- | --- |
| **Forth in C** | Interactive stack language using parallel arrays to accommodate the contemporary compiler. There are several implementations, a scripted demo and non-interactive tests. `simple_forth.c` is the smaller stack calculator; the programs are listed individually below. | [c-test/examples/forth.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/forth.c) · [2025-08-20](https://github.com/Ahineya/braintease/commit/639e17b4dfcdc7bf0ae8ba286442a74ef84b1441) |
| **Processor before the full CPU** | A lane-based register/instruction experiment has dispatch for halt, add and subtract and macros for fetching and returning operands. The name alone understates how much processor machinery is already there. | [src/experiments/p-adder.bfm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/p-adder.bfm) · [2025-08-01](https://github.com/Ahineya/braintease/commit/536db813c734108aea04fb04b1ead53786208d1d) |
| **Ripple assembly programs** | Hello-world revisions compare generated and handwritten forms. The shelf also contains 3 and 99 Bottles, count-to-10, Fibonacci, FizzBuzz, and a linked-list program demonstrating pointers and dynamic data structures. | [src/services/ripple-assembler/examples](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/ripple-assembler/examples) · [2025-08-07](https://github.com/Ahineya/braintease/commit/2348a8fcf4e999fe0bef9ada59742431dcb49967) |
| **Third BF model in RFL** | A machine struct carries the program, tape, instruction pointer and tape pointer. The source runs a BF program step by step. Compare the vector and functional-list versions beside it. | [rfl/examples/fb-struct.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/fb-struct.rfl) · [2026-10-15](https://github.com/Ahineya/braintease/commit/b87717dd6c2b2e8bcb04b93fb6414ed42efc885e) |
| **Standalone Mac Rift** | Braintease itself already built Rift for the Mac using its C16 native compiler and host POSIX/terminal adapters. The later standalone RFL/Commander extraction is a different Mac lineage. | [rfl/apps/rift/build-macos.py](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/apps/rift/build-macos.py) · [2026-10-19](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) |
| **binspect** | A real streaming binary inspector written in Rust using the unmodified byteorder crate. Input and output are passed as callbacks, so the formatter works on host and guest. | [rust-rcc/examples/inspect/src/main.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/inspect/src/main.rs) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Host proc-macro crate** | Runs at Cargo build time while the app and its math dependency target the guest. Provides a particularly small example of two architectures participating in one language build. | [rust-rcc/examples/cargo/macros](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/cargo/macros) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Generic BF JIT** | Compiles regions of BF operations. Its workload suite measures ALU, gather, recursive stack calls, wide arithmetic, sorting and masked arithmetic. The CPU implemented on the tape remains the Ripple decoder. [rbf/benchmarks/jit](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rbf/benchmarks/jit) | [src/rust-bf/src/engine/jit](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src/rust-bf/src/engine/jit) · [2026-10-15](https://github.com/Ahineya/braintease/commit/3e562f87287f06d1f061277bc1c00952fb4757be) |
| **Building the OS with guest tools** | The preserved failing kernel-lowering run exposed scratch allocations surviving for a whole module. A fix passed a bounded host allocation check and preserved the combined QBE output. The checkpoint explicitly leaves the final guest-built image run open. | [rcc-portable/native-sdk/OS\_BOOTSTRAP.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/native-sdk/OS_BOOTSTRAP.md) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Doom engine sources** | DoomGeneric game loop, thinkers, renderer, menus and IWAD assets are adapted to C16. Platform fast paths, WAD I/O and audio live separately in the port’s own source directory. | [ports/doom/engine](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/engine) · [2026-10-12](https://github.com/Ahineya/braintease/commit/6042045446332ff4b8ed68c8bc3a2e37d7ee7bba) |
| **BFM runtime inside the Doom fixture** | Five small macro libraries provide startup, program layout, graphics, MMIO and stdio independently of the C runtime. A library inside a test inside the port. | [ports/doom/tests/titlepic/lib](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/tests/titlepic/lib) · [2026-10-12](https://github.com/Ahineya/braintease/commit/6042045446332ff4b8ed68c8bc3a2e37d7ee7bba) |
| **C16 scheduler** | Fixed-capacity run queues and hashed wait buckets replace repeated process-table scans, with a time quantum and wakeup accounting. The later LP64 scheduler has a different implementation. | [ports/fuzix/ripple/scheduler.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/ripple/scheduler.c) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **VILE** | The VI Like Editor draws on Anthony Howe’s editor and Alan Cox’s FUZIX adaptations. Levee, VILE, ed and Rift are distinct programs on the terminal shelf. | [ports/fuzix/upstream/Applications/util/vile.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Applications/util/vile.c) · [2026-10-16](https://github.com/Ahineya/braintease/commit/0f6cf5c65c6bdb6d42379ea9678118060e143f48) |
| **V7 Unix collection** | The Bourne shell, text utilities, dc, scheduled jobs and Hunt the Wumpus come from different source areas in this tree. | [ports/fuzix/upstream/Applications/V7](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Applications/V7) · [2026-10-16](https://github.com/Ahineya/braintease/commit/0f6cf5c65c6bdb6d42379ea9678118060e143f48) |
| **FUZIX library import** | Headers and library routines, including upstream curses components, complemented the local Unix libc/curses adaptations. | [ports/fuzix/upstream/Library](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/upstream/Library) · [2026-10-16](https://github.com/Ahineya/braintease/commit/0f6cf5c65c6bdb6d42379ea9678118060e143f48) |
| **Slate artwork** | Original skin palette and artwork generator support the early FuseDE windows and showcase. | [ports/fusede/themes](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fusede/themes) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **FuseDE icons** | Pinned Lucide source art is converted to tintable raster masks; the Graphite asset pipeline reuses this work. | [ports/fusede/icons](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fusede/icons) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Graphite data workbench** | Delimited-data handling for lvdata, which displays source-preserving tables and plots using separately tested plotting components. | [ports/lvgl/csv.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lvgl/csv.c) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Graphite graphical editor** | A distinct LVGL application with document tabs, file dialogs and autosave-related tests, sharing Rift’s portable text engine. | [ports/lvgl/editor.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lvgl/editor.c) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Hosted Graphite desktop shell** | The guest dock and menu consume pins and a searchable app catalog. Native Riplix later runs a FuseDE shell with a Wayland transport. | [ports/lvgl/shell.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/lvgl/shell.c) · [2026-10-22](https://github.com/Ahineya/braintease/commit/c8852c00499372ccc352e3c6baa8f3b62c400b72) |
| **Filesystem migration corpus** | A saved V2 filesystem image exercises migration to V3 against bytes produced by the older formatter. | [ports/fuzix/tools/fixtures](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/tools/fixtures) · [2026-10-17](https://github.com/Ahineya/braintease/commit/9215727e34d913b31ca0ed911e56ec3805865962) |
| **Demo state** | Saved E1M1/demo state isolates experiments from repeating the entire startup path. [d5c4f574](https://github.com/Ahineya/braintease/commit/d5c4f574ae62de853974afc034f884dd2ad4d850) | [ports/doom/savestates](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/doom/savestates) · [2026-10-14](https://github.com/Ahineya/braintease/commit/d5c4f574ae62de853974afc034f884dd2ad4d850) |
| **Native libc source ports** | String, integer, search, sort and calendar routines come from selected musl sources; float, temporary-file and setjmp subsets have separate source records. | [userspace/libc/musl-core](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/libc/musl-core) · [2026-10-22](https://github.com/Ahineya/riplix/commit/347381eb02d849d369d63ce2a0802e4ce4d66205) |
| **Native floating math** | Selected numerical routines support native C applications including the graphical stack. | [userspace/libc/musl-float](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/libc/musl-float) · [2026-10-23](https://github.com/Ahineya/riplix/commit/96a1215be49499b2450d5ee238718695c812b339) |
| **Native nonlocal jumps** | A specific runtime requirement of shell/parser recovery. | [userspace/libc/musl-setjmp](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/libc/musl-setjmp) · [2026-10-22](https://github.com/Ahineya/riplix/commit/cd5702840783643593e9332f2352902fc9d0015c) |
| **Temporary files** | A separately attributed libc import for temporary-file operations. | [userspace/libc/musl-temp](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/libc/musl-temp) · [2026-10-23](https://github.com/Ahineya/riplix/commit/a8dc7747e14a54f89f7e899fc234721396ef1c60) |
| **Protected native init** | An early ring-3 consumer and diagnostics entry; the daily launcher subsequently booted into an interactive native environment. | [userspace/init.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/init.c) · [2026-10-22](https://github.com/Ahineya/riplix/commit/7fea64b65d0718a3a229988a93fb0f42783ca1dd) |
| **Native terminal and job control** | Canonical input and ownership of foreground process groups underpin interactive dash and signal delivery. | [kernel/tty.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/tty.c) · [2026-10-22](https://github.com/Ahineya/riplix/commit/ca43d8c8057163454b8296385243db64d2134ac3) |
| **Kernel work dispatcher** | Deferred work moves driver and network processing into ordinary kernel context. | [kernel/work.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/work.c) · [2026-10-23](https://github.com/Ahineya/riplix/commit/0e335177b61aec7017d903cdc08934514c00b3f6) |
| **Native clocks** | Realtime and monotonic clocks serve the SDK, date and time-dependent code. RFL’s native clock bridge followed. [14fc526a](https://github.com/Ahineya/riplix/commit/14fc526a9c2c7cc7fa5ffd5b8ece888b6b1b306a) · [6428d3a7](https://github.com/Ahineya/riplix/commit/6428d3a7f2926aa0464dc5b1d07c44e7c04aa3fa) | [kernel/clock.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/clock.c) · [2026-10-23](https://github.com/Ahineya/riplix/commit/14fc526a9c2c7cc7fa5ffd5b8ece888b6b1b306a) |
| **Native ICMP utility work** | Source and diagnostics exercise DNS plus an ICMP exchange. The dated product overview still tracks broader ping behavior separately. | [userspace/ping.c](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace/ping.c) · [2026-10-23](https://github.com/Ahineya/riplix/commit/529dd7a4cc998bdff356e5ef009f5f9ee477d814) |
| **Native graphical SDK integration** | Builds the compositor, shell and real Calculator/Gallery clients against the native SDK and pinned display components. | [ports/fusede/native/build.py](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/fusede/native/build.py) · [2026-10-24](https://github.com/Ahineya/riplix/commit/56044256c66e2263c39a7840ece5b770c03efc0e) |
| **Browser engine distribution** | Earlier revisions carried a generated npm package for interpreter Wasm, alongside the browser worker. The Rust source and later Wasm integrations have distinct paths. | [public/wasm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/public/wasm) · [2025-08-09](https://github.com/Ahineya/braintease/commit/e211cb6df90241f43caba89fa86f11c9e214715b) |
| **Manuals shipped in the IDE** | BF macro and Ripple assembly tutorials plus editor, debugger, feature and settings guides were distributed alongside the runnable lessons and icons. | [public](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/public) · [2025-07-23](https://github.com/Ahineya/braintease/commit/9506bc48e643cdaba62a153fc393b5dc5157dfc2) |
| **Q16.16 fixed-point library** | Implements 32-bit fixed-point math from pairs of 16-bit cells. Its compiler tests and visual examples explain why a “Q16.16 green” commit was worth celebrating. [50d32c7e](https://github.com/Ahineya/braintease/commit/50d32c7ea53983d6060a37f6eacf718e5b2cd82e) | [runtime/src/qfixed.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/runtime/src/qfixed.c) · [2025-08-17](https://github.com/Ahineya/braintease/commit/d049826dc0d3abb435cc195a101f8ec43b14473a) |
| **Software floating-point support** | Freestanding implementation under the C compiler’s floating-point work. The math library, formatted I/O and optional host acceleration added other consumers of the numeric ABI. | [runtime/softfloat.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/runtime/softfloat.c) · [2026-08-17](https://github.com/Ahineya/braintease/commit/9e00ebfbc7445058b08d61ac96629ccee2506b1e) |
| **Terminal font exporter** | A build-time utility nested inside the native runtime exports antialiased glyphs from the macOS terminal renderer. | [rcc-native-runtime/src/bin/rcc-terminal-font.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native-runtime/src/bin/rcc-terminal-font.rs) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **C16 Wasm runtime** | Guest-side heap, strings, console, effects and browser executor accompany the JS bridge and the Wasm code generator. | [rcc-wasm/runtime](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm/runtime) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Hosted system demonstrations** | Programs for process creation/scheduling and fairness, banked globals, session and dock behavior, graphical terminals, host files and memory views probe the hosted kernel directly. | [fuse-x/examples](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/fuse-x/examples) · [2026-10-17](https://github.com/Ahineya/braintease/commit/b94ea2a809f85038a00ad0fcb59aadc215018e8b) |
| **Mounted SFTP in RFL** | Exposes guest SFTP connection state to consumers including Commander. The protocol runs in a separate mount process. | [rfl/std/sftp.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/std/sftp.rfl) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Guest SFTP filesystem** | A user-space mount process and remote filesystem protocol let guests interact with an SFTP tree. Mount-specific Fuse-X and inherited x64 acceptance is recorded in the SSH port. | [ports/ssh/mount.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/ssh/mount.c) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **JavaScript guest programs** | A module/Promise demo, HTTP server, JSON fetcher and system-info program exercise the port’s OS-facing JS API as well as the interpreter. | [ports/quickjs/examples](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/quickjs/examples) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **SDL platform adapters** | Fuse-X platform code connects the software SDL API to guest window, audio and input services. | [ports/sdl/platform](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/sdl/platform) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Syma reference corpus** | A JS oracle, generated program fixtures, notebook cell cases and worksheet comparisons check behavior of the independently implemented C16 engine. | [ports/syma/tests](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/tests) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Macro assembly within the C test suite** | A WAD-read BFM program and its runner metadata exercise a second input language inside the C compiler’s test infrastructure. | [c-test/tests/abfm-test](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/tests/abfm-test) · [2025-08-22](https://github.com/Ahineya/braintease/commit/c720eea88f9f5403988f36beb3f8506f809e3a26) |
| **Recording console** | A deterministic implementation of the console interface runs the same RFL greeting as the terminal implementation. The shared program and recording demo are on the language shelf below. | [rfl/std/console\_test.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/std/console_test.rfl) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Graphite transport for native apps** | Builds the native Calculator/Gallery integration, with display, input resynchronization and Wayland-facing code separate from the C16 GX host. | [ports/lvgl/native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/lvgl/native) · [2026-10-23](https://github.com/Ahineya/riplix/commit/3d52e45247059efa004a9ffeee59cff47c2eac90) |
| **Filesystem research and recovery** | Captures individual lwext4 investigations into journal replay, allocation pressure, orphan reclaim, close errors, metadata and timestamps, and their adoption by native storage and NVMe. | [docs/storage](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/storage) · [2026-10-22](https://github.com/Ahineya/riplix/commit/384bf5a989f681291c9870c9d4d549ddca3faf8e) |
| **Intended daily-use OS** | The product document sets a comfortable GUI and console applications inside it as the owner’s priority. A real QEMU workshop and usable HP desktop were explicitly different milestones. | [docs/product-roadmap.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/product-roadmap.md) · [2026-10-23](https://github.com/Ahineya/riplix/commit/a00b362be56bc5b0ee40f2b63fda0dc1291dca3d) |
| **Native object emitter** | Cross-target object emission without invoking the host linker/runtime; a nested binary inside a backend library. | [rcc-native/src/bin/rcc-native-object.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native/src/bin/rcc-native-object.rs) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **RCT's terminal application** | Interactive tree/list of compiler tests, result and source views, navigation and editing. A separate interface from the RVM machine debugger. | [rcc-test/src/tui](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-test/src/tui) · [2025-08-16](https://github.com/Ahineya/braintease/commit/d6497d4d1e0b79f6138e7f20336aa12da52857b5) |
| **Browser engine dependency tree** | The port includes NetSurf, libcss (styles), libdom (document tree), Hubbub (HTML parser), libparserutils, libwapcaplet (string interning), and libnsutils. Cache, frontend, HTTP and image integrations sit back in the port. | [ports/netsurf/upstream](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/netsurf/upstream) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Ogg/Vorbis and MP3 feasibility** | Two separate decoder audits beside the working WAV player preserve the distinction between port research and playable formats. | [ports/music/tools](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/music/tools) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Tile NetHack** | A separate graphical frontend and tile workflow for the tty game port. | [ports/nethack/nx](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/nethack/nx) · [2026-10-19](https://github.com/Ahineya/braintease/commit/90c2eb97d0d5fb58bda1fd99ae3cad4d51c6167d) |
| **Shikaku puzzle generation** | A board generator and checked-in puzzle corpus accompany the engine, persistence and Nano-X frontend. | [ports/shikaku/generator.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/shikaku/generator.c) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Todo in rewrite rules** | Separate state, add-item, filter and list modules compose an application *inside Syma*. This Todo has a different implementation from the RFL/Wasm TodoMVC app. | [ports/syma/examples/todo](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/todo) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Objects and math worksheet** | A saved interactive document exercises the same evaluation universe as the OOP and algebra libraries; its editor reuses Rift’s text infrastructure. | [ports/syma/examples/worksheets](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/worksheets) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **OOP worked cells** | Retained source cells illustrate the object language built from rewrite modules. | [ports/syma/examples/oop](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/oop) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Compiler imports** | Pinned cproc and QBE trees each bring source, tooling and licenses. Braintease’s adaptations and bootstrap drivers live outside their pristine trees. | [rcc-portable/upstream](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable/upstream) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Sokoban level tooling** | Builds the guest’s levels and has its own test, separate from the executable and its upstream level collection. | [ports/fuzix/tools/sokoban.mjs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/tools/sokoban.mjs) · [2026-10-16](https://github.com/Ahineya/braintease/commit/518229ebaee9e3a41b1eb84906ca3f7021a93854) |
| **Linux host environment** | Container definition, smoke runner and verification scripts for freestanding x64 build and acceptance. | [tools/x86\_64/linux](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools/x86_64/linux) · [2026-10-21](https://github.com/Ahineya/braintease/commit/f1a55c3befcd362bf0097c0c2deb2c4026324c73) |
| **Launchers and reproducibility tools** | OS builds, BF export, Doom launch paths, demos, SDKs, disk/image handling, visual checks and release packaging tie many independent projects together. | [scripts](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/scripts) · [2025-08-09](https://github.com/Ahineya/braintease/commit/5ed4c9f684ab5aed0935d810efd9e3f818d7656c) |
| **Earlier architecture atlas** | A contemporary Graphviz source, SVG/PNG and written guide map compiler/runtime dependencies. They capture a moment inside the history reconstructed here. | [docs/repository-map](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/repository-map) · [2026-10-19](https://github.com/Ahineya/braintease/commit/8946e6d13aa176cb4093c9e30fed3299f6edfd0c) |
| **Superseded design records** | Previous register, ABI, pointer, storage, floating-point, compiler and backend plans coexist with the later architecture reference. Historical plans describe intent at the time they were written. | [docs/archive](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/archive) · [2026-08-19](https://github.com/Ahineya/braintease/commit/7c80ff610f5d22447ba891015f777140098ebbb4) |
| **Historical multi-file linker fixture** | Assembly library, main program and linked binary briefly lived at repository root. | [test\_multifile](https://github.com/Ahineya/braintease/tree/fbd9de0d8d1242d3e82360f571cd2191f41edd53/test_multifile) · [2025-08-11](https://github.com/Ahineya/braintease/commit/fbd9de0d8d1242d3e82360f571cd2191f41edd53) · historical |
| **Historical disk images** | The Ripple FAT16 and rOS images were once tracked. Later launchers generate images and maintain local state separately. | [disks](https://github.com/Ahineya/braintease/tree/8057c1bc892b8d4f1b9c56fe587c028391a286b8/disks) · [2026-08-19](https://github.com/Ahineya/braintease/commit/070310b312ec78b6503c6e42de80eb6b29d1059a) · historical |
| **Early machine notes** | The singular directory contained `vm_arch.md`; later architecture and archival documents live in `docs`. | [doc](https://github.com/Ahineya/braintease/tree/fa4349625977bde658c4c129fced5c7fb4cf90a1/doc) · [2025-07-26](https://github.com/Ahineya/braintease/commit/077741c348521553461be257580a3d2adcb858a6) · historical |
| **First generated assembly examples** | Three committed BFM hello-world outputs from the early assembler, subsequently removed from the tracked build directory. | [build/examples](https://github.com/Ahineya/braintease/tree/6dd62d37bac4eafd4affa5aa5ac621ec38a7bc07/build/examples) · [2025-08-07](https://github.com/Ahineya/braintease/commit/2348a8fcf4e999fe0bef9ada59742431dcb49967) · historical |
| **Early Doom source provenance** | A top-level `doom-sources.json` briefly recorded source identity. The enduring Doom source, notices and assets live within its port. | [vendor](https://github.com/Ahineya/braintease/tree/74424130f0f0f2cac8289789dffbb79f686d5e5e/vendor) · [2026-10-12](https://github.com/Ahineya/braintease/commit/74424130f0f0f2cac8289789dffbb79f686d5e5e) · historical |
| **Pre-reorganization runtime test** | A top-level break/control-flow fixture is a trace of the period before the `c-test` hierarchy stabilized. | [tests-runtime](https://github.com/Ahineya/braintease/tree/0f7bf028562e44c629f0b4577edfb2daee26b1b1/tests-runtime) · [2025-08-11](https://github.com/Ahineya/braintease/commit/0f7bf028562e44c629f0b4577edfb2daee26b1b1) · historical |
| **Wayland connection consumer** | A focused source-level project with its own implementation/FFI fixtures exercises actual connection and callback behavior. | [tests/native/wayland-connection](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tests/native/wayland-connection) · [2026-10-24](https://github.com/Ahineya/riplix/commit/cfd199a98437ac053fe68d60d632fc8e2d59c463) |
| **Wayland fixed-point consumer** | A small independent consumer checks fixed-point behavior at the imported protocol boundary. | [tests/native/wayland-fixed](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tests/native/wayland-fixed) · [2026-10-24](https://github.com/Ahineya/riplix/commit/beb4926d8d45e3a1e49ded20b2264165ade0b64c) |
| **ICMP extension** | Native echo behavior was developed and tested separately from TCP and listener readiness. | [net/lwip/extensions/icmp](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/net/lwip/extensions/icmp) · [2026-10-23](https://github.com/Ahineya/riplix/commit/69adb44a840c60e25c4a9a5073c302a323e64576) |
| **Retained radio implementation** | Explicit reuse record and transport, association and packet-handling code preserve the link to the earlier platform. | [kernel/drivers/wifi/radio](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel/drivers/wifi/radio) · [2026-10-23](https://github.com/Ahineya/riplix/commit/2130d6ba9b828b1ed8d85eb02eb065bd7bb14a21) |
| **Consumed integration patches** | Process/VM, events, local IPC and service staging patches lived here in development history. Check the first appearance and main/branch mark before interpreting an individual candidate. | [kernel/integration](https://github.com/Ahineya/riplix/tree/8695bbf6e337d6634e264ee6e0580a7b6dc031eb/kernel/integration) · [2026-10-24](https://github.com/Ahineya/riplix/commit/e8cd6da50989280ffd6aa1d5e24fbf6ef9894de2) · historical |
| **Technical handoffs** | The wireless and ext4 handoffs preserve the interface between independent pieces of native work. | [docs/handoffs](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs/handoffs) · [2026-10-22](https://github.com/Ahineya/riplix/commit/f40d42f302baa17ee0552ae30215b7cdec369e7b) |

### Guest Unix program inventory

The October 18 audit identified 115 hosted program names/aliases and 144 RVM names at that checkpoint. More commands shipped afterward, including scheduled jobs. The following list is drawn from the explicit `APPS` declarations at the final Braintease revision and the aliases in the hosted builder. Optional games, separate GUI packages, SDK tools and independently installed RFL applications have their own catalogue entries. [docs/unix-utilities.md](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/docs/unix-utilities.md) · [ports/fuzix/Makefile](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/fuzix/Makefile) · [fuse-x/apps.py](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/fuse-x/apps.py)

| Initial letters | Guest build targets |
| --- | --- |
| A–C | `at`, `atrun`, `awk`, `basename`, `basic`, `bf`, `cal`, `cat`, `chat`, `chgrp`, `chmod`, `chown`, `cksum`, `clear`, `cmp`, `col`, `colrm`, `column`, `comm`, `cowsay`, `cp`, `cron`, `cut` |
| D–H | `date`, `dc`, `dd`, `df`, `diff`, `diff3`, `diffh`, `dig`, `dirname`, `du`, `echo`, `echoping`, `ed`, `env`, `expand`, `expr`, `false`, `fgrep`, `find`, `fmt`, `free`, `getopt`, `grep`, `groups`, `gterm`, `hamurabi`, `head`, `host`, `htget` |
| I–M | `id`, `ifconfig`, `join`, `kill`, `less`, `levee`, `logname`, `ls`, `lynx`, `m4`, `make`, `man`, `mkdir`, `mkfifo`, `mknod`, `mktemp`, `more`, `mux` |
| N–R | `nano-X`, `nanowm`, `nice`, `nohup`, `ntpdate`, `nxclock`, `nxdraw`, `nxeyes`, `nxlaunch`, `nxterm`, `od`, `picol`, `ping`, `pkill`, `pr`, `printenv`, `ps`, `ptysh`, `pwd`, `rev`, `rm`, `rmdir` |
| S–Z | `sed`, `seq`, `sleep`, `sok`, `sort`, `split`, `startx`, `stty`, `sum`, `sync`, `tail`, `tar`, `tee`, `telnet`, `telnetd`, `test`, `time`, `top`, `touch`, `tr`, `tree`, `true`, `tsort`, `tty`, `uname`, `uniq`, `uptime`, `vile`, `wc`, `which`, `whoami`, `wump`, `xargs`, `yes` |

Hosted aliases in this recipe: `crond → cron`, `mv → cp`, `ln → cp`, `vi → rift`, `tcl → picol`, `tclsh → picol`, `sokoban → sok`, `nslookup → host`.

### Smaller programs by source

Each row lists a program or a closely related set of revisions. Historical source links stay usable even for examples removed before the export. Names such as TEXT40, RGB565 and C16 identify the display or data model the program exercises.

#### Ripple C demonstration shelf

| Source | What it does |
| --- | --- |
| [ascii\_value.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/ascii_value.c) | Read a character with scanf and print its ASCII value (interactive TTY). |
| [brainfuck.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/brainfuck.c) | Interactive one-line Brainfuck interpreter (TTY). |
| [dvus.luau](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/dvus.luau) | Luau version of DVUS, the reference for the C RGB565 game. |
| [fizzbuzz-0.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/fizzbuzz-0.c) | FizzBuzz on stdout. |
| [float\_value.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/float_value.c) | Read two floats with scanf and print their product (interactive TTY). |
| [forth-copy.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/forth-copy.c) | Minimal Forth using parallel arrays (interactive). |
| [forth.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/forth.c) | Minimal Forth interpreter (interactive TTY input). |
| [forth\_minimal.c](https://github.com/Ahineya/braintease/blob/f6e97c738b63dae8fca4687d1886afcbeeb04d17/c-test/examples/forth_minimal.c) | Minimal Forth interpreter with basic operations. |
| [forth\_simple.c](https://github.com/Ahineya/braintease/blob/639e17b4dfcdc7bf0ae8ba286442a74ef84b1441/c-test/examples/forth_simple.c) | Simple Forth without function pointers. |
| [forth\_simple\_test.c](https://github.com/Ahineya/braintease/blob/75afea132c6d68cd2245e28be73da200dc6a804c/c-test/examples/forth_simple_test.c) | Focused checks of stack operations. |
| [forth\_test.c](https://github.com/Ahineya/braintease/blob/75afea132c6d68cd2245e28be73da200dc6a804c/c-test/examples/forth_test.c) | Runs non-interactive Forth operations. |
| [rgb565\_dvus.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rgb565_dvus.c) | DVUS — two-block falling puzzle on a 160x100 RGB565 window. |
| [rgb565\_gradient.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rgb565_gradient.c) | RGB565 color gradient (needs a graphics window). |
| [rgb565\_interactive\_simple.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rgb565_interactive_simple.c) | Move a square with arrow keys on RGB565. |
| [rgb565\_plasma.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rgb565_plasma.c) | RGB565 animated plasma. |
| [rgb565\_shapes.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rgb565_shapes.c) | RGB565 basic shapes demo. |
| [rgb565\_tetris.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/rgb565_tetris.c) | Interactive Tetris on a 64x64 RGB565 window. |
| [rgb565\_tetris\_interactive.c](https://github.com/Ahineya/braintease/blob/39cda55df4897aa748a882e510ae78e5e504f6aa/c-test/examples/rgb565_tetris_interactive.c) | Interactive RGB565 Tetris revision with move/rotate controls. |
| [sierpinski.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/sierpinski.c) | ASCII Sierpinski triangle on stdout. |
| [simple\_forth.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/simple_forth.c) | Stack calculator with TTY input. |
| [term.c](https://github.com/Ahineya/braintease/blob/0dc2fb07b5d663ae803675aa9c2a0a6d1974d0fd/c-test/examples/term.c) | ANSI terminal experiment using raw escape bytes and a recursive decimal printer. |
| [test\_array\_index.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/test_array_index.c) | Array indexing with computed indices. |
| [test\_array\_simple.c](https://github.com/Ahineya/braintease/blob/f83bc7d9c66f1ca9fd36df7287e2c9742ab0c486/c-test/examples/test_array_simple.c) | Compares direct accesses to a small initialized array. |
| [test\_array\_simple2.c](https://github.com/Ahineya/braintease/blob/f83bc7d9c66f1ca9fd36df7287e2c9742ab0c486/c-test/examples/test_array_simple2.c) | Tests arrays populated by direct assignment. |
| [test\_division.c](https://github.com/Ahineya/braintease/blob/f83bc7d9c66f1ca9fd36df7287e2c9742ab0c486/c-test/examples/test_division.c) | Checks integer division on Ripple. |
| [text40\_arkanoid.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_arkanoid.c) | Arkanoid / Breakout on TEXT40. |
| [text40\_colorful.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_colorful.c) | PICO-8 palette demo on TEXT40. |
| [text40\_cyberpunk\_drive.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_cyberpunk_drive.c) | Noir cyberpunk driving animation on TEXT40. |
| [text40\_display.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_display.c) | TEXT40 terminal rendering test. |
| [text40\_doom\_clone.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_doom_clone.c) | Raycasted 3D FPS on TEXT40. |
| [text40\_galaga.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_galaga.c) | Galaga-style shooter on TEXT40. |
| [text40\_game\_of\_life.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_game_of_life.c) | Conway's Game of Life on TEXT40. |
| [text40\_keyboard.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_keyboard.c) | TEXT40 keyboard state visualizer (arrows, Z/X). |
| [text40\_labyrinth3d.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_labyrinth3d.c) | 3D maze screensaver on TEXT40. |
| [text40\_rotating\_cube.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_rotating_cube.c) | Wireframe rotating cube (qfixed) on TEXT40. |
| [text40\_shmup.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_shmup.c) | Space shoot-em-up on TEXT40. |
| [text40\_snake.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_snake.c) | Self-playing snake on TEXT40. |
| [text40\_starfield.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_starfield.c) | Parallax starfield on TEXT40. |
| [text40\_tetris.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_tetris.c) | Tetris on TEXT40. |
| [text40\_tetris\_interactive.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_tetris_interactive.c) | Interactive text-mode falling blocks. |
| [text40\_valentine\_unicorns.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_valentine_unicorns.c) | Valentine unicorn animation on TEXT40. |
| [text40\_vampire\_castle.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/text40_vampire_castle.c) | Gothic vampire castle animation on TEXT40. |
| [tty\_echo.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/tty_echo.c) | TTY input echo test program - type and press q to quit. |
| [tty\_interactive.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/tty_interactive.c) | Interactive TTY echo using display_set_mode(TTY). |
| [tty\_simple\_echo.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/tty_simple_echo.c) | Simple TTY line echo (no display mode change). |
| [tty\_test\_prepopulated.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/tty_test_prepopulated.c) | getchar() with a pre-populated input buffer. |

#### Assembly, BF and machine sketches

| Source | What it does |
| --- | --- |
| [3-bottles.asm](https://github.com/Ahineya/braintease/blob/866f9b1a1ce3bfe88c67ece08dc3454ff7988ab3/src/services/ripple-assembler/examples/3-bottles.asm), [99-bottles.asm](https://github.com/Ahineya/braintease/blob/866f9b1a1ce3bfe88c67ece08dc3454ff7988ab3/src/services/ripple-assembler/examples/99-bottles.asm) | Countdown songs exercise repeated output and branches. |
| [count-to-10.asm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/ripple-assembler/examples/count-to-10.asm) | Small counting/printing loop. |
| [fibonacci.asm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/ripple-assembler/examples/fibonacci.asm), [fibonacci.bfm](https://github.com/Ahineya/braintease/blob/e76113c51e17ab9a59219a5fab2afdd9eab100e1/src/services/ripple-assembler/examples/fibonacci.bfm) | Fibonacci source and its assembled macro form. |
| [fizzbuzz.asm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/ripple-assembler/examples/fizzbuzz.asm) | Conditional FizzBuzz output on Ripple. |
| [hello-5-times.asm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/ripple-assembler/examples/hello-5-times.asm), [hello-world.asm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/services/ripple-assembler/examples/hello-world.asm), [hello-world-fixed.asm](https://github.com/Ahineya/braintease/blob/2348a8fcf4e999fe0bef9ada59742431dcb49967/src/services/ripple-assembler/examples/hello-world-fixed.asm), [hello-world-handwritten.asm](https://github.com/Ahineya/braintease/blob/2348a8fcf4e999fe0bef9ada59742431dcb49967/src/services/ripple-assembler/examples/hello-world-handwritten.asm) | Repetition and alternative handwritten/generated hello programs for comparing assembler output. |
| [linked-list.asm](https://github.com/Ahineya/braintease/blob/866f9b1a1ce3bfe88c67ece08dc3454ff7988ab3/src/services/ripple-assembler/examples/linked-list.asm) | Dynamic list, memory management and pointers in assembly. |
| [carrying-one.bf](https://github.com/Ahineya/braintease/blob/50e64da3151e944a8529ef02a8fb691ff90cbe24/src/experiments/carrying-one.bf) | Empty tracked sketch at its original revision. |
| [dup.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/dup.bf), [if-condition.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/if-condition.bf), [move-n.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/move-n.bf) | Tape-level duplication, branching and moving values. |
| [smallies.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/smallies.bf), [simple-interpreter-building-block.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/simple-interpreter-building-block.bf) | Small BF fragments and an annotated interpreter building block. |
| [dec2bin.bfm](https://github.com/Ahineya/braintease/blob/e4f8d2e01952ef75e999f704cf4e83208bbe5608/src/experiments/dec2bin.bfm), [dec2bin\_and\_bin2dec.bfm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/dec2bin_and_bin2dec.bfm) | Number conversion experiments expressed as macros. |
| [p-adder.bfm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/p-adder.bfm), [cpu.bfm](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/experiments/cpu.bfm) | Arithmetic-oriented CPU prototype and the fuller macro machine. |
| [char.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/learning-content/brainfuck/examples/char.bf) | Jeffry Johnston’s program for displaying the character set. |
| [mandelbrot.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/learning-content/brainfuck/examples/mandelbrot.bf), [sierpinski.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/learning-content/brainfuck/examples/sierpinski.bf) | Fractal examples for the original IDE. |
| [yapi.bf](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/src/learning-content/brainfuck/examples/yapi.bf) | Felix Nawothnig’s BF pi calculator. |

#### Guest networking examples

| Source | What it does |
| --- | --- |
| [monitor.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/network/monitor.c), [dhcp-monitor.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/network/dhcp-monitor.c) | Observe network traffic and DHCP configuration. |
| [ping.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/network/ping.c), [dhcp-ping.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/network/dhcp-ping.c), [dns-ping.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/network/dns-ping.c) | Echo diagnostics with successively more configuration and name-resolution machinery. |
| [http-get.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/network/http-get.c), [http-server.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/network/http-server.c) | Small guest HTTP client and server, with shared page data. |
| [tcp-echo.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test/examples/network/tcp-echo.c) | Stream echo exercise for the TCP implementation. |

#### RFL programs at the Braintease and Riplix boundary

| Source | What it does |
| --- | --- |
| [associated-types.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/associated-types.rfl) | Manually polled future whose trait declares its output type. |
| [async-timers.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/async-timers.rfl), [real-timers.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/real-timers.rfl) | Async timing examples use the host reactor and clocks. |
| [beep.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/beep.rfl) | Computes and prints samples of a 440 Hz sine wave and exercises string replacement. |
| [bf.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/bf.rfl), [bf-fn.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/bf-fn.rfl), [fb-struct.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/fb-struct.rfl) | Three BF interpreter designs: direct state, functional tape and explicit machine struct. |
| [browser.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/browser.rfl), [browser-ui.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/browser-ui.rfl), [browser-async.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/browser-async.rfl) | Three browser layers: primitive mounting and events, typed HTML UI, and async/await with application-owned state. |
| [child-futures.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/child-futures.rfl), [composed-futures.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/composed-futures.rfl), [futures.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/futures.rfl), [owned-futures.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/owned-futures.rfl) | Polling, child and composed operations, deterministic scheduling and cancellation through unique ownership. |
| [comprehensions.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/comprehensions.rfl) | Comprehensions applied to effects and an interactive console. |
| [console\_program.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/console_program.rfl), [console.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/console.rfl), [console-recording.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/console-recording.rfl) | One shared greeting, an interactive terminal implementation and a recording implementation. |
| [consuming-fp.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/consuming-fp.rfl), [fallible-fp.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/fallible-fp.rfl), [functors.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/functors.rfl), [type-constructors.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/type-constructors.rfl) | Consuming or fallible transformations, monadic composition and generic operations over type constructors. |
| [effects.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/effects.rfl) | Effect environments, async lifting and cleanup. |
| [http-get.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/http-get.rfl), [http-server.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/http-server.rfl) | Guest HTTP applications above the network/reactor library. |
| [mouse.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/mouse.rfl), [qr-demo.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/qr-demo.rfl) | Curses pointer interaction and drawing a QR code in a terminal. |
| [posix.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/posix.rfl) | File and process interfaces with typed errors. |
| [task-scopes.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/task-scopes.rfl) | A bounded registry owns tasks and typed join handles. |
| [traits.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/traits.rfl) | Custom printable type and trait implementation. |
| [wasm.rfl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl/examples/wasm.rfl) | Pure RFL computation, allocations and callbacks executed inside Wasm. |
| [native-scalar.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-scalar.rfl), [native-products.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-products.rfl), [native-text.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-text.rfl) | Native scalar, product/layout and string ownership examples. |
| [native-containers.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-containers.rfl), [native-algebraic.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-algebraic.rfl) | Containers, algebraic values and pattern matching through the modern backend. |
| [native-async.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-async.rfl), [native-clock.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-clock.rfl) | Native async and clock/SDK examples. |
| [native-closures.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-closures.rfl), [native-combinators.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-combinators.rfl), [native-effects.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-effects.rfl), [native-shared.rfl](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl/examples/native-shared.rfl) | Native closures, reusable combinators, effects and shared ownership. |

#### Syma programs and experiments

| Source | What it does |
| --- | --- |
| [bf.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/bf.syma) | A Brainfuck program and interpreter expressed as terms and rewrite rules. |
| [binary.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/binary.syma) | Empty tracked placeholder. The neighboring unary experiment contains rules. |
| [one-of.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/one-of.syma) | Worked macro/rule-sugar experiment for alternatives. |
| [parsed.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/parsed.syma) | Parsed term representation of a print-effect example. |
| [rpn-calc.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/rpn-calc.syma), [to-rpn.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/to-rpn.syma) | Separate rule sets for evaluating and translating Polish-form arithmetic. |
| [simple-dsl.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/simple-dsl.syma) | A small variable-binding language and evaluation context. |
| [syma-parser.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/syma-parser.syma) | Tokenization/parsing written in Syma itself. |
| [syma-prolog.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/syma-prolog.syma) | A Prolog-like language desugared into facts, relations and queries. |
| [to-html.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/to-html.syma) | Tree-flattening and HTML transformation rules. |
| [unary.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/experiments/unary.syma) | Arithmetic on unary terms. |
| [file-json-roundtrip.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/file-json-roundtrip.syma) | File I/O and JSON round-trip. |
| [input-demo.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/input-demo.syma), [input-demo-isomorphic.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/input-demo-isomorphic.syma), [print-demo.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/print-demo.syma) | Terminal input and output, with alternate formulations. |
| [logic.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/logic.syma), [sugar.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/sugar.syma), [test.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/test.syma) | Logic, syntax sugar and example evaluation modules. |
| [syma-html-syma.syma](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/syma/examples/syma-html-syma.syma) | State and UI terms expressed with HTML-like constructors. |

#### RCC, guest Rust and native demonstration binaries

| Source | What it does |
| --- | --- |
| [browser-counter.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm/examples/browser-counter.c), [browser-effects.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm/examples/browser-effects.c) | C/Wasm browser counter and host-effect demonstrations. |
| [sum.ir](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm/examples/sum.ir) | Small IR input which isolates Wasm code generation from any source language. |
| [kernel-state.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native/examples/kernel-state.c), [processes.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native/examples/processes.c), [process-bench.c](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native/examples/process-bench.c) | Hosted kernel-state, process semantics and process benchmark programs. |
| [files.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/files.rs), [upper.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/upper.rs) | Guest Rust file handling and a text filter. |
| [guest.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/guest.rs), [heap.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/heap.rs) | Guest I/O, process and heap/ownership exercises. |
| [probe.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/probe.rs), [utility.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/utility.rs), [values.rs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc/examples/values.rs) | Compiler/runtime probes for guest operations and Rust values. |


### The forty Portable Puzzles

The Braintease catalog records each game’s objective. The same collection reappeared as a native Mac bundle with one executable, catalog symlinks, a searchable launcher, per-game saves and eventually the full rules in every help screen. [ports/puzzles/catalog.json](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/catalog.json) · [ports/macos/README.md](https://github.com/Ahineya/riplix/blob/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports/macos/README.md) · [892acb3d](https://github.com/Ahineya/riplix/commit/892acb3d4084c9913cd2b737db1107b70e9c3edc)

| Game | Objective recorded in the catalog |
| --- | --- |
| [Black Box](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/blackbox.c) | Find the hidden balls in the box by bouncing laser beams off them. |
| [Bridges](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/bridges.c) | Connect all the islands with a network of bridges. |
| [Cube](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/cube.c) | Pick up all the blue squares by rolling the cube over them. |
| [Dominosa](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/dominosa.c) | Tile the rectangle with a full set of dominoes. |
| [Fifteen](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/fifteen.c) | Slide the tiles around to arrange them into order. |
| [Filling](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/filling.c) | Mark every square with the area of its containing region. |
| [Flip](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/flip.c) | Flip groups of squares to light them all up at once. |
| [Flood](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/flood.c) | Turn the grid the same colour in as few flood fills as possible. |
| [Galaxies](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/galaxies.c) | Divide the grid into rotationally symmetric regions each centred on a dot. |
| [Guess](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/guess.c) | Guess the hidden combination of colours. |
| [Inertia](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/inertia.c) | Collect all the gems without running into any of the mines. |
| [Keen](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/keen.c) | Complete the latin square in accordance with the arithmetic clues. |
| [Light Up](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/lightup.c) | Place bulbs to light up all the squares. |
| [Loopy](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/loopy.c) | Draw a single closed loop, given clues about number of adjacent edges. |
| [Magnets](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/magnets.c) | Place magnets to satisfy the clues and avoid like poles touching. |
| [Map](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/map.c) | Colour the map so that adjacent regions are never the same colour. |
| [Mines](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/mines.c) | Find all the mines without treading on any of them. |
| [Mosaic](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/mosaic.c) | Fill in the grid given clues about number of nearby black squares. |
| [Net](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/net.c) | Rotate each tile to reassemble the network. |
| [Netslide](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/netslide.c) | Slide a row at a time to reassemble the network. |
| [Palisade](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/palisade.c) | Divide the grid into equal-sized areas in accordance with the clues. |
| [Pattern](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/pattern.c) | Fill in the pattern in the grid, given only the lengths of runs of black squares. |
| [Pearl](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/pearl.c) | Draw a single closed loop, given clues about corner and straight squares. |
| [Pegs](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/pegs.c) | Jump pegs over each other to remove all but one. |
| [Range](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/range.c) | Place black squares to limit the visible distance from each numbered cell. |
| [Rectangles](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/rect.c) | Divide the grid into rectangles with areas equal to the numbers. |
| [Same Game](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/samegame.c) | Clear the grid by removing touching groups of the same colour squares. |
| [Signpost](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/signpost.c) | Connect the squares into a path following the arrows. |
| [Singles](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/singles.c) | Black out the right set of duplicate numbers. |
| [Sixteen](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/sixteen.c) | Slide a row at a time to arrange the tiles into order. |
| [Slant](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/slant.c) | Draw a maze of slanting lines that matches the clues. |
| [Solo](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/solo.c) | Fill in the grid so that each row, column and square block contains one of every digit. |
| [Tents](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/tents.c) | Place a tent next to each tree. |
| [Towers](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/towers.c) | Complete the latin square of towers in accordance with the clues. |
| [Tracks](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/tracks.c) | Fill in the railway track according to the clues. |
| [Twiddle](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/twiddle.c) | Rotate the tiles around themselves to arrange them into order. |
| [Undead](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/undead.c) | Place ghosts, vampires and zombies so that the right numbers of them can be seen in mirrors. |
| [Unequal](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/unequal.c) | Complete the latin square in accordance with the > signs. |
| [Unruly](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/unruly.c) | Fill in the black and white grid to avoid runs of three. |
| [Untangle](https://github.com/Ahineya/braintease/blob/b4b1c7db512ff905a1971f166802a0713ee4974f/ports/puzzles/upstream/untangle.c) | Reposition the points so that the lines do not cross. |

## Directory concordance

This finding aid includes every directory with a tracked descendant anywhere in the two histories, including upstream snapshots, fixtures, historical build output and receipt collections. Each root lists its descendants as relative paths. A dagger (†) marks a path formerly on main and absent at the tip. A diamond (◇) marks a directory found exclusively outside main. Unmarked paths exist at the audited tip. A directory can outlive the code that first gave it its name.

<details>
<summary>Braintease · 958 historical directories · 12,822 distinct tracked file paths</summary>

- [.claude](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/.claude) — `agents`
- [.cursor](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/.cursor) — `rules`
- [BrainfuckMacro.tmbundle](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/BrainfuckMacro.tmbundle) — `Syntaxes`
- [build](https://github.com/Ahineya/braintease/tree/6dd62d37bac4eafd4affa5aa5ac621ec38a7bc07/build)† — `examples`†
- [build-resources](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/build-resources)
- [c-code](https://github.com/Ahineya/braintease/tree/aa970db2cbeaaaedcb081674e3833d58a9f01f21/c-code)†
- [c-test](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/c-test) — `examples`, `examples/doom`†, `examples/doom/lib`†, `examples/network`, `examples/rOS`, `fixtures`, `fixtures/devices`, `fixtures/linkage`, `known-failures`, `known-failures/typedef`, `tests`, `tests-known-failures`†, `tests-runtime`†, `tests/abfm-test`, `tests/advanced`, `tests/advanced/globals`, `tests/advanced/inline-asm`, `tests/advanced/strings`, `tests/bugs`, `tests/core`, `tests/core/arithmetic`, `tests/core/compound`, `tests/core/control-flow`, `tests/core/float`, `tests/core/functions`, `tests/core/literals`†, `tests/core/operators`, `tests/core/static`, `tests/core/storage`, `tests/core/typedef`, `tests/core/types`, `tests/core/unsigned`, `tests/core/wasm`, `tests/experimental`†, `tests/integration`, `tests/memory`, `tests/memory/arrays`, `tests/memory/heap`, `tests/memory/pointers`, `tests/memory/structs`, `tests/optimization`, `tests/preprocessor`, `tests/runtime`, `tests/types`, `tests/uncategorized`, `vendor`, `vendor/c-testsuite`, `vendor/c-testsuite/ci`, `vendor/c-testsuite/runners`, `vendor/c-testsuite/runners/single-exec`, `vendor/c-testsuite/scripts`, `vendor/c-testsuite/scripts/lib-exec`, `vendor/c-testsuite/tests`, `vendor/c-testsuite/tests/single-exec`
- [disks](https://github.com/Ahineya/braintease/tree/8057c1bc892b8d4f1b9c56fe587c028391a286b8/disks)†
- [doc](https://github.com/Ahineya/braintease/tree/fa4349625977bde658c4c129fced5c7fb4cf90a1/doc)†
- [docs](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/docs) — `arch`, `archive`, `fuse-x`, `fusede`, `graphics`, `networking`, `packages`, `repository-map`, `rfl`, `self-hosting`
- [electron](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/electron)
- [fuse-x](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/fuse-x) — `examples`, `include`, `libc`, `nanox`, `tests`
- [golden-impl](https://github.com/Ahineya/braintease/tree/0f7bf028562e44c629f0b4577edfb2daee26b1b1/golden-impl)† — `src`†
- [libraries](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/libraries) — `deflate`, `graphics`, `graphics/desktop-fonts`, `graphics/desktop-icons`, `image`, `image/vendor`, `ini`, `qr`, `qr/vendor`, `tests`, `text`, `tui-theme`, `unicode`
- [ports](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/ports) — `basic`, `basic/examples`, `basic/tests`, `chat`, `chat/tests`, `doom`, `doom/assets`, `doom/engine`, `doom/guest`, `doom/guest/include`, `doom/include`, `doom/include/sys`, `doom/patches`†, `doom/savestates`, `doom/src`, `doom/tests`, `doom/tests/titlepic`, `doom/tests/titlepic/lib`, `doom/tools`, `fusede`, `fusede/catalog`, `fusede/icons`, `fusede/icons/lucide`, `fusede/include`, `fusede/tests`, `fusede/themes`, `fusede/tools`, `fuzix`, `fuzix/awk`, `fuzix/examples`, `fuzix/manual`, `fuzix/manual/man1`, `fuzix/manual/man6`, `fuzix/native`, `fuzix/rbf`, `fuzix/rbf/tests`, `fuzix/ripple`, `fuzix/ripple/curses`, `fuzix/ripple/include`, `fuzix/ripple/include/sys`, `fuzix/ripple/libc`, `fuzix/ripple/mux`, `fuzix/tools`, `fuzix/tools/fixtures`, `fuzix/tools/io-test`, `fuzix/tools/scheduler-test`, `fuzix/tools/shared`, `fuzix/tools/tests`, `fuzix/upstream`, `fuzix/upstream/Applications`, `fuzix/upstream/Applications/MWC`, `fuzix/upstream/Applications/MWC/cmd`, `fuzix/upstream/Applications/TCL`, `fuzix/upstream/Applications/V7`, `fuzix/upstream/Applications/V7/cmd`, `fuzix/upstream/Applications/V7/cmd/sh`, `fuzix/upstream/Applications/V7/games`, `fuzix/upstream/Applications/games`, `fuzix/upstream/Applications/levee`, `fuzix/upstream/Applications/netd`, `fuzix/upstream/Applications/util`, `fuzix/upstream/Kernel`, `fuzix/upstream/Kernel/dev`, `fuzix/upstream/Kernel/dev/68hc11`, `fuzix/upstream/Kernel/dev/80bus`, `fuzix/upstream/Kernel/dev/cpc`, `fuzix/upstream/Kernel/dev/net`, `fuzix/upstream/Kernel/dev/rcbus`, `fuzix/upstream/Kernel/dev/thomson`, `fuzix/upstream/Kernel/dev/z80pack`, `fuzix/upstream/Kernel/dev/zx`, `fuzix/upstream/Kernel/include`, `fuzix/upstream/Kernel/mm`, `fuzix/upstream/Library`, `fuzix/upstream/Library/include`, `fuzix/upstream/Library/include/6303`, `fuzix/upstream/Library/include/6502`, `fuzix/upstream/Library/include/6800`, `fuzix/upstream/Library/include/68000`, `fuzix/upstream/Library/include/6809`, `fuzix/upstream/Library/include/68hc11`, `fuzix/upstream/Library/include/8080`, `fuzix/upstream/Library/include/8085`, `fuzix/upstream/Library/include/8086`, `fuzix/upstream/Library/include/armm4`, `fuzix/upstream/Library/include/arpa`, `fuzix/upstream/Library/include/esp8266`, `fuzix/upstream/Library/include/msp430x`, `fuzix/upstream/Library/include/net`, `fuzix/upstream/Library/include/netinet`, `fuzix/upstream/Library/include/ns32k`, `fuzix/upstream/Library/include/pdp11`, `fuzix/upstream/Library/include/readline`, `fuzix/upstream/Library/include/riscv32`, `fuzix/upstream/Library/include/super8`, `fuzix/upstream/Library/include/sys`, `fuzix/upstream/Library/include/tms9995`, `fuzix/upstream/Library/include/wrx6`, `fuzix/upstream/Library/include/z8`, `fuzix/upstream/Library/include/z80`, `fuzix/upstream/Library/libs`, `fuzix/upstream/Library/libs/curses`, `fuzix/vendor`, `graphics`, `graphics/fonts`, `graphics/include`, `graphics/tests`, `jpipe`, `jpipe/tests`, `klotski`, `klotski/tests`, `klotski/upstream`, `klotski/upstream/data`, `klotski/upstream/src`, `kolf`, `kolf/courses`, `kolf/tests`, `lgeneral`, `lgeneral/platform`, `lgeneral/tests`, `lvgl`, `lvgl/examples`, `lvgl/fonts`, `lvgl/icons`, `lynx`, `lynx/config`, `lynx/fixtures`, `lynx/vendor`, `music`, `music/tests`, `music/tools`, `nanox`, `nanox/ripple`, `nanox/tools`, `nanox/upstream`, `nanox/upstream/doc`, `nanox/upstream/doc/html`, `nanox/upstream/doc/nano-X`, `nanox/upstream/doc/nano-X/architecture`, `nanox/upstream/doc/nano-X/html`, `nanox/upstream/doc/nano-X/images`, `nanox/upstream/doc/nano-X/install`, `nanox/upstream/doc/nano-X/install/stylesheet-images`, `nanox/upstream/doc/nano-X/nxapi`, `nanox/upstream/doc/nano-X/nxapi/stylesheet-images`, `nanox/upstream/doc/pdf`, `nanox/upstream/src`, `nanox/upstream/src/Configs`, `nanox/upstream/src/Configs/deprecated`, `nanox/upstream/src/demos`, `nanox/upstream/src/demos/nanox`, `nanox/upstream/src/demos/nanox/android-skel`, `nanox/upstream/src/demos/nanox/android-skel/java`, `nanox/upstream/src/demos/nanox/images`, `nanox/upstream/src/drivers`, `nanox/upstream/src/drivers/deprecated`, `nanox/upstream/src/engine`, `nanox/upstream/src/fonts`, `nanox/upstream/src/fonts/compiled`, `nanox/upstream/src/images`, `nanox/upstream/src/images/demos`, `nanox/upstream/src/images/demos/mwin`, `nanox/upstream/src/images/demos/mwin/mwdialog`, `nanox/upstream/src/images/demos/nanox`, `nanox/upstream/src/images/demos/nanox/nxroach`, `nanox/upstream/src/include`, `nanox/upstream/src/nanox`, `nanox/upstream/src/nx11`, `nanox/upstream/src/nx11/X11-local`, `nanox/upstream/src/nx11/X11-local/X11`, `nanox/upstream/src/nx11/X11-local/X11/extensions`, `nanox/upstream/src/nx11/linux`, `nanox/vendor`, `nethack`, `nethack/config`, `nethack/nx`, `nethack/tests`, `nethack/upstream`, `nethack/upstream/DEVEL`, `nethack/upstream/DEVEL/hooksdir`, `nethack/upstream/dat`, `nethack/upstream/doc`, `nethack/upstream/include`, `nethack/upstream/src`, `nethack/upstream/sys`, `nethack/upstream/sys/amiga`, `nethack/upstream/sys/atari`, `nethack/upstream/sys/be`, `nethack/upstream/sys/mac`, `nethack/upstream/sys/msdos`, `nethack/upstream/sys/os2`, `nethack/upstream/sys/share`, `nethack/upstream/sys/share/sounds`, `nethack/upstream/sys/unix`, `nethack/upstream/sys/unix/NetHack.xcodeproj`, `nethack/upstream/sys/unix/NetHack.xcodeproj/project.xcworkspace`, `nethack/upstream/sys/unix/NetHack.xcodeproj/project.xcworkspace/xcshareddata`, `nethack/upstream/sys/unix/NetHack.xcodeproj/xcshareddata`, `nethack/upstream/sys/unix/NetHack.xcodeproj/xcshareddata/xcschemes`, `nethack/upstream/sys/unix/hints`, `nethack/upstream/sys/vms`, `nethack/upstream/sys/wince`, `nethack/upstream/sys/wince/ceinc`, `nethack/upstream/sys/wince/ceinc/sys`, `nethack/upstream/sys/winnt`, `nethack/upstream/util`, `nethack/upstream/win`, `nethack/upstream/win/Qt`, `nethack/upstream/win/Qt4`, `nethack/upstream/win/X11`, `nethack/upstream/win/chain`, `nethack/upstream/win/curses`, `nethack/upstream/win/gem`, `nethack/upstream/win/gnome`, `nethack/upstream/win/macosx`, `nethack/upstream/win/share`, `nethack/upstream/win/tty`, `nethack/upstream/win/win32`, `nethack/upstream/win/win32/vs2017`, `nethack/upstream/win/win32/vs2017/Images`, `nethack/vendor`, `netsurf`, `netsurf/cache`, `netsurf/config`, `netsurf/fixtures`, `netsurf/fixtures/images`, `netsurf/fonts`, `netsurf/frontend`, `netsurf/http`, `netsurf/image`, `netsurf/tests`, `netsurf/upstream`, `netsurf/upstream/libcss`, `netsurf/upstream/libcss/.github`, `netsurf/upstream/libcss/.github/workflows`, `netsurf/upstream/libcss/include`, `netsurf/upstream/libcss/include/libcss`, `netsurf/upstream/libcss/src`, `netsurf/upstream/libcss/src/bytecode`, `netsurf/upstream/libcss/src/charset`, `netsurf/upstream/libcss/src/lex`, `netsurf/upstream/libcss/src/parse`, `netsurf/upstream/libcss/src/parse/properties`, `netsurf/upstream/libcss/src/select`, `netsurf/upstream/libcss/src/select/properties`, `netsurf/upstream/libcss/src/utils`, `netsurf/upstream/libdom`, `netsurf/upstream/libdom/.github`, `netsurf/upstream/libdom/.github/workflows`, `netsurf/upstream/libdom/bindings`, `netsurf/upstream/libdom/bindings/hubbub`, `netsurf/upstream/libdom/bindings/xml`, `netsurf/upstream/libdom/gdb`, `netsurf/upstream/libdom/include`, `netsurf/upstream/libdom/include/dom`, `netsurf/upstream/libdom/include/dom/core`, `netsurf/upstream/libdom/include/dom/events`, `netsurf/upstream/libdom/include/dom/html`, `netsurf/upstream/libdom/src`, `netsurf/upstream/libdom/src/core`, `netsurf/upstream/libdom/src/events`, `netsurf/upstream/libdom/src/html`, `netsurf/upstream/libdom/src/utils`, `netsurf/upstream/libhubbub`, `netsurf/upstream/libhubbub/include`, `netsurf/upstream/libhubbub/include/hubbub`, `netsurf/upstream/libhubbub/perf`, `netsurf/upstream/libhubbub/src`, `netsurf/upstream/libhubbub/src/charset`, `netsurf/upstream/libhubbub/src/tokeniser`, `netsurf/upstream/libhubbub/src/treebuilder`, `netsurf/upstream/libhubbub/src/utils`, `netsurf/upstream/libnsutils`, `netsurf/upstream/libnsutils/include`, `netsurf/upstream/libnsutils/include/nsutils`, `netsurf/upstream/libnsutils/src`, `netsurf/upstream/libparserutils`, `netsurf/upstream/libparserutils/include`, `netsurf/upstream/libparserutils/include/parserutils`, `netsurf/upstream/libparserutils/include/parserutils/charset`, `netsurf/upstream/libparserutils/include/parserutils/input`, `netsurf/upstream/libparserutils/include/parserutils/utils`, `netsurf/upstream/libparserutils/src`, `netsurf/upstream/libparserutils/src/charset`, `netsurf/upstream/libparserutils/src/charset/codecs`, `netsurf/upstream/libparserutils/src/charset/encodings`, `netsurf/upstream/libparserutils/src/input`, `netsurf/upstream/libparserutils/src/utils`, `netsurf/upstream/libwapcaplet`, `netsurf/upstream/libwapcaplet/include`, `netsurf/upstream/libwapcaplet/include/libwapcaplet`, `netsurf/upstream/libwapcaplet/src`, `netsurf/upstream/netsurf`, `netsurf/upstream/netsurf/.github`, `netsurf/upstream/netsurf/.github/workflows`, `netsurf/upstream/netsurf/content`, `netsurf/upstream/netsurf/content/fetchers`, `netsurf/upstream/netsurf/content/fetchers/about`, `netsurf/upstream/netsurf/content/fetchers/file`, `netsurf/upstream/netsurf/content/handlers`, `netsurf/upstream/netsurf/content/handlers/css`, `netsurf/upstream/netsurf/content/handlers/html`, `netsurf/upstream/netsurf/content/handlers/image`, `netsurf/upstream/netsurf/content/handlers/javascript`, `netsurf/upstream/netsurf/content/handlers/javascript/WebIDL`, `netsurf/upstream/netsurf/content/handlers/javascript/duktape`, `netsurf/upstream/netsurf/content/handlers/javascript/none`, `netsurf/upstream/netsurf/content/handlers/text`, `netsurf/upstream/netsurf/desktop`, `netsurf/upstream/netsurf/frontends`, `netsurf/upstream/netsurf/frontends/amiga`, `netsurf/upstream/netsurf/frontends/amiga/agclass`, `netsurf/upstream/netsurf/frontends/amiga/hash`, `netsurf/upstream/netsurf/frontends/amiga/pkg`, `netsurf/upstream/netsurf/frontends/amiga/resources`, `netsurf/upstream/netsurf/frontends/amiga/resources/Pointers`, `netsurf/upstream/netsurf/frontends/amiga/resources/Themes`, `netsurf/upstream/netsurf/frontends/amiga/resources/Themes/AISS`, `netsurf/upstream/netsurf/frontends/amiga/resources/Themes/Default`, `netsurf/upstream/netsurf/frontends/amiga/stringview`, `netsurf/upstream/netsurf/frontends/atari`, `netsurf/upstream/netsurf/frontends/atari/doc`, `netsurf/upstream/netsurf/frontends/atari/gemtk`, `netsurf/upstream/netsurf/frontends/atari/plot`, `netsurf/upstream/netsurf/frontends/atari/res`, `netsurf/upstream/netsurf/frontends/atari/res/icons`, `netsurf/upstream/netsurf/frontends/atari/res/icons/toolbar`, `netsurf/upstream/netsurf/frontends/atari/res/icons/toolbar/atfact`, `netsurf/upstream/netsurf/frontends/atari/res/icons/toolbar/default`, `netsurf/upstream/netsurf/frontends/atari/scripts`, `netsurf/upstream/netsurf/frontends/beos`, `netsurf/upstream/netsurf/frontends/beos/res`, `netsurf/upstream/netsurf/frontends/beos/res/throbber`, `netsurf/upstream/netsurf/frontends/framebuffer`, `netsurf/upstream/netsurf/frontends/framebuffer/fbtk`, `netsurf/upstream/netsurf/frontends/framebuffer/res`, `netsurf/upstream/netsurf/frontends/framebuffer/res/fonts`, `netsurf/upstream/netsurf/frontends/framebuffer/res/icons`, `netsurf/upstream/netsurf/frontends/framebuffer/res/pointers`, `netsurf/upstream/netsurf/frontends/gtk`, `netsurf/upstream/netsurf/frontends/gtk/res`, `netsurf/upstream/netsurf/frontends/gtk/res/gtk2`, `netsurf/upstream/netsurf/frontends/gtk/res/gtk3`, `netsurf/upstream/netsurf/frontends/gtk/res/throbber`, `netsurf/upstream/netsurf/frontends/monkey`, `netsurf/upstream/netsurf/frontends/riscos`, `netsurf/upstream/netsurf/frontends/riscos/appdir`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Docs`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources/Fonts`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources/Fonts/NSSymbol`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources/en`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources/nl`, `netsurf/upstream/netsurf/frontends/riscos/configure`, `netsurf/upstream/netsurf/frontends/riscos/content-handlers`, `netsurf/upstream/netsurf/frontends/riscos/distribution`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Cache`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Cache/Caches`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Cache/Resources`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Cache/Resources/UK`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/Acorn`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/Apple`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/C0`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/C1`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/G94`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/G94x94`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/G96`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/Microsoft`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Files`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Themes`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Themes/Morris4`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Themes/Ursula`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/310`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/310/Modules`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/310/Modules/Network`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/400`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/400/Modules`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/ARMEABISupport`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/AcornURI`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Cache`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/CryptRand`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Iconv`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Iconv/doc`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Iconv/licenses`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/SharedULib`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Tinct`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Unicode`, `netsurf/upstream/netsurf/frontends/riscos/gui`, `netsurf/upstream/netsurf/frontends/riscos/scripts`, `netsurf/upstream/netsurf/frontends/riscos/templates`, `netsurf/upstream/netsurf/frontends/windows`, `netsurf/upstream/netsurf/frontends/windows/res`, `netsurf/upstream/netsurf/frontends/windows/res/icons`, `netsurf/upstream/netsurf/frontends/windows/res/throbber`, `netsurf/upstream/netsurf/include`, `netsurf/upstream/netsurf/include/netsurf`, `netsurf/upstream/netsurf/resources`, `netsurf/upstream/netsurf/resources/de`, `netsurf/upstream/netsurf/resources/en`, `netsurf/upstream/netsurf/resources/icons`, `netsurf/upstream/netsurf/resources/icons/16x16`, `netsurf/upstream/netsurf/resources/icons/16x16/actions`, `netsurf/upstream/netsurf/resources/icons/24x24`, `netsurf/upstream/netsurf/resources/icons/24x24/actions`, `netsurf/upstream/netsurf/resources/icons/48x48`, `netsurf/upstream/netsurf/resources/icons/48x48/actions`, `netsurf/upstream/netsurf/resources/it`, `netsurf/upstream/netsurf/resources/ja`, `netsurf/upstream/netsurf/resources/nl`, `netsurf/upstream/netsurf/resources/zh_CN`, `netsurf/upstream/netsurf/tools`, `netsurf/upstream/netsurf/utils`, `netsurf/upstream/netsurf/utils/http`, `netsurf/upstream/netsurf/utils/nsurl`, `opus`, `pkg`, `pkg/tests`, `puzzles`, `puzzles/tests`, `puzzles/upstream`, `quickjs`, `quickjs/config`, `quickjs/examples`, `quickjs/examples/system-sample`, `quickjs/tests`, `quickjs/upstream`, `quickjs/upstream/doc`, `quickjs/upstream/examples`, `quickjs/upstream/tests`, `sdl`, `sdl/c16`, `sdl/mixer`, `sdl/platform`, `sdl/tests`, `services`, `services/examples`, `services/tests`, `shikaku`, `shikaku/tests`, `ssh`, `ssh/config`, `ssh/config/client`, `ssh/crypto`, `ssh/examples`, `ssh/tests`, `ssh/upstream`, `ssh/upstream/src`, `ssh/upstream/wolfssh`, `syma`, `syma/examples`, `syma/examples/experiments`, `syma/examples/notebooks`, `syma/examples/oop`, `syma/examples/todo`, `syma/examples/vm`, `syma/examples/worksheets`, `syma/library`, `syma/tests`, `syma/tests/programs`, `telegram`, `telegram/tests`, `telegram/upstream`, `telegram/vendor`, `telegram/vendor/tinf`, `tls`, `tls/audit`, `tls/config`, `tls/roots`, `tls/tests`, `tls/upstream`, `tls/upstream/src`, `tls/upstream/wolfcrypt`, `tls/upstream/wolfcrypt/src`, `tls/upstream/wolfssl`, `tls/upstream/wolfssl/openssl`, `tls/upstream/wolfssl/wolfcrypt`, `tls/upstream/wolfssl/wolfcrypt/port`, `tls/upstream/wolfssl/wolfcrypt/port/Espressif`, `tls/upstream/wolfssl/wolfcrypt/port/Renesas`, `tls/upstream/wolfssl/wolfcrypt/port/af_alg`, `tls/upstream/wolfssl/wolfcrypt/port/aria`, `tls/upstream/wolfssl/wolfcrypt/port/arm`, `tls/upstream/wolfssl/wolfcrypt/port/atmel`, `tls/upstream/wolfssl/wolfcrypt/port/autosar`, `tls/upstream/wolfssl/wolfcrypt/port/caam`, `tls/upstream/wolfssl/wolfcrypt/port/cavium`, `tls/upstream/wolfssl/wolfcrypt/port/cypress`, `tls/upstream/wolfssl/wolfcrypt/port/devcrypto`, `tls/upstream/wolfssl/wolfcrypt/port/intel`, `tls/upstream/wolfssl/wolfcrypt/port/iotsafe`, `tls/upstream/wolfssl/wolfcrypt/port/kcapi`, `tls/upstream/wolfssl/wolfcrypt/port/maxim`, `tls/upstream/wolfssl/wolfcrypt/port/nxp`, `tls/upstream/wolfssl/wolfcrypt/port/pic32`, `tls/upstream/wolfssl/wolfcrypt/port/psa`, `tls/upstream/wolfssl/wolfcrypt/port/realtek`, `tls/upstream/wolfssl/wolfcrypt/port/riscv`, `tls/upstream/wolfssl/wolfcrypt/port/rpi_pico`, `tls/upstream/wolfssl/wolfcrypt/port/sealsq`, `tls/upstream/wolfssl/wolfcrypt/port/silabs`, `tls/upstream/wolfssl/wolfcrypt/port/st`, `tls/upstream/wolfssl/wolfcrypt/port/ti`, `tls/upstream/wolfssl/wolfcrypt/port/tropicsquare`, `tls/upstream/wolfssl/wolfcrypt/port/xilinx`, `tls/upstream/wolfssl/wolfcrypt/port/xilinx/versal_gen2_asu`, `ytmusic`, `ytmusic/extraction`
- [public](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/public) — `wasm`
- [rbf](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rbf) — `benchmarks`, `benchmarks/jit`, `examples`, `src`, `src/image`, `tests`, `tests/fixtures`
- [rbt](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rbt) — `src`
- [rcc-backend](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-backend) — `src`, `src/function`, `src/function/tests`, `src/instr`, `src/instr/binary`, `src/instr/pointers`, `src/instr/tests`, `src/instr/wide`, `src/lower`, `src/lower/instr`†, `src/lower/loop_registers`, `src/optimize`, `src/optimize/counted_loops`, `src/optimize/locals`, `src/optimize/phi`, `src/optimize/redundancy`, `src/optimize/ssa`, `src/regmgmt`, `src/tests`, `src/v2`†, `src/v2/function`†, `src/v2/function/tests`†, `src/v2/instr`†, `src/v2/instr/binary`†, `src/v2/instr/tests`†, `src/v2/lower`†, `src/v2/regmgmt`†, `src/v2/tests`†
- [rcc-codegen](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-codegen) — `src`
- [rcc-common](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-common) — `src`
- [rcc-driver](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-driver) — `src`, `tests`
- [rcc-frontend](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-frontend) — `src`, `src/ast`, `src/codegen`, `src/codegen/codegen`, `src/codegen/expressions`, `src/codegen/statements`, `src/ir`†, `src/lexer`, `src/parser`, `src/parser/expressions`, `src/semantic`, `src/semantic/expressions`, `src/typed_ast`, `src/types`, `tests`
- [rcc-ir](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-ir) — `src`, `src/ir`, `src/lower`†, `src/lower/instr`†, `src/text`, `src/v2`†, `src/v2/function`†, `src/v2/function/tests`†, `src/v2/instr`†, `src/v2/instr/binary`†, `src/v2/instr/tests`†, `src/v2/regmgmt`†, `src/v2/tests`†, `tests`
- [rcc-native](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native) — `examples`, `src`, `src/bin`, `tests`, `tests/fixtures`
- [rcc-native-runtime](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-native-runtime) — `src`, `src/bin`
- [rcc-portable](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-portable) — `asm`, `driver`, `guest`, `guest/include`, `native`, `native-archive`, `native-driver`, `native-sdk`, `native-sdk/tests`, `native/tests`, `native/tests/modules`, `native/tests/variadic`, `qbe`, `qbe/include`, `ripple`, `src`, `tests`, `upstream`, `upstream/cproc`, `upstream/qbe`, `upstream/qbe/amd64`, `upstream/qbe/arm64`, `upstream/qbe/doc`, `upstream/qbe/minic`, `upstream/qbe/minic/test`, `upstream/qbe/rv64`, `upstream/qbe/test`, `upstream/qbe/tools`, `upstream/qbe/tools/mgen`, `x64`, `x64-link`, `x64-link/tests`
- [rcc-preprocessor](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-preprocessor) — `src`, `src/directives`, `src/lexer`, `src/parser`, `tests`
- [rcc-test](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-test) — `src`, `src/tui`, `src/tui/executor`, `src/tui/handlers`, `src/tui/modals`, `src/tui/ui`
- [rcc-wasm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rcc-wasm) — `browser`, `examples`, `examples/browser`, `examples/todomvc`, `runtime`, `src`, `tests`, `tests/cases`, `tests/fixtures`
- [research](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/research) — `dualsense`
- [rfl](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rfl) — `apps`, `apps/commander`, `apps/commander/themes`, `apps/music`, `apps/pkg`, `apps/rift`, `apps/rift/themes`, `apps/telegram`, `apps/todomvc`, `benchmarks`, `editors`, `editors/intellij`, `editors/intellij/src`, `editors/intellij/src/main`, `editors/intellij/src/main/java`, `editors/intellij/src/main/java/org`, `editors/intellij/src/main/java/org/ripple`, `editors/intellij/src/main/java/org/ripple/rfl`, `editors/intellij/src/main/resources`, `editors/intellij/src/main/resources/META-INF`, `editors/intellij/src/main/resources/icons`, `editors/intellij/src/test`, `editors/intellij/src/test/java`, `editors/intellij/src/test/java/org`, `editors/intellij/src/test/java/org/ripple`, `editors/intellij/src/test/java/org/ripple/rfl`, `editors/intellij/tests`, `editors/vscode`, `editors/vscode/syntaxes`, `examples`, `examples/macros`, `host`, `lib`, `os`, `src`, `src/check`, `src/check/closures`, `src/check/constructors`, `src/check/kinds`, `src/check/projections`, `src/check/traits`, `src/format`, `src/ide`, `src/lower`, `src/lower/callbacks`, `src/lsp`, `src/macros`, `src/parser`, `src/parser/comprehension`, `src/rename`, `std`, `std/net`, `tests`, `tests/fixtures`, `tests/fixtures/network`, `tests/support`, `tools`
- [runtime](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/runtime) — `include`, `net`, `ros`, `src`, `tests`, `tests/float`
- [rust-bf](https://github.com/Ahineya/braintease/tree/680711250f65d2ce6fe22d4487ab57d48f3bea88/rust-bf)† — `src`†
- [rust-rcc](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rust-rcc) — `examples`, `examples/cargo`, `examples/cargo/app`, `examples/cargo/app/src`, `examples/cargo/macros`, `examples/cargo/macros/src`, `examples/cargo/math`, `examples/cargo/math/src`, `examples/crates`, `examples/crates/src`, `examples/inspect`, `examples/inspect/src`, `runtime`, `runtime/rustcell`, `src`, `src/lower`, `targets`, `tests`
- [rvm](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/rvm) — `src`, `src/audio`, `src/crypto`, `src/debugger_ui`, `src/mode`, `src/network`, `src/vm`, `src/vm/jit`, `src/vm/jit/emit`, `src/web`, `tests`, `tests/asm`, `tests/bin`†, `tests/expected`, `tools`, `web`, `web/.openai`, `web/tests`
- [scripts](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/scripts) — `tests`
- [src](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/src) — `assets`, `bf-macro-expander`, `bf-macro-expander/src`, `bf-macro-expander/tests`, `components`, `components/assembly-editor`, `components/assembly-editor/components`, `components/assembly-editor/stores`, `components/common`, `components/debugger`, `components/editor`, `components/editor/components`, `components/editor/services`, `components/editor/stores`, `components/sidebar`, `components/ui`, `cpu`, `experiments`, `experiments/asm-link`, `hooks`, `learning-content`, `learning-content/brainfuck`, `learning-content/brainfuck/basics`, `learning-content/brainfuck/examples`, `learning-content/ide`, `learning-content/ide/basics`, `learning-content/ide/features`, `learning-content/macro`, `learning-content/macro/advanced`, `learning-content/macro/basics`, `learning-content/rvm`, `learning-content/rvm/basics`, `ripple-asm`, `ripple-asm/src`, `ripple-asm/src/bf_cpu`, `ripple-asm/src/linker`, `ripple-asm/tests`, `ripple-asm/tests/fixtures`, `rnd`, `rnd/generalized-macro-expander`, `rust-bf`, `rust-bf/examples`, `rust-bf/src`, `rust-bf/src/engine`, `rust-bf/src/engine/checkpoint`, `rust-bf/src/engine/jit`, `rust-bf/src/engine/routed`, `rust-bf/src/engine/routed/transfer`, `rust-bf/src/engine/transport`, `rust-bf/tests`, `services`, `services/interpreter`, `services/macro-expander`, `services/ripple-assembler`, `services/ripple-assembler/deprecated`, `services/ripple-assembler/examples`, `services/ripple-assembler/examples/built`†, `services/tokenizer`, `stores`, `test`, `types`, `workers`†
- [test\_multifile](https://github.com/Ahineya/braintease/tree/fbd9de0d8d1242d3e82360f571cd2191f41edd53/test_multifile)†
- [tests-runtime](https://github.com/Ahineya/braintease/tree/0f7bf028562e44c629f0b4577edfb2daee26b1b1/tests-runtime)†
- [tools](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/tools) — `network`, `packages`, `packages/repo`, `x86_64`, `x86_64/boot`, `x86_64/graphics`, `x86_64/hardware`, `x86_64/hardware/receipts`, `x86_64/hardware/receipts/2026-10-22`, `x86_64/hardware/ssh`, `x86_64/input`, `x86_64/linux`, `x86_64/math`, `x86_64/math/src`, `x86_64/process-memory`, `x86_64/riplix`, `x86_64/tests`, `x86_64/tests/fixtures`, `x86_64/tui-wave`, `x86_64/userland`
- [vendor](https://github.com/Ahineya/braintease/tree/74424130f0f0f2cac8289789dffbb79f686d5e5e/vendor)†
- [vscode-bfmacro](https://github.com/Ahineya/braintease/tree/b4b1c7db512ff905a1971f166802a0713ee4974f/vscode-bfmacro) — `syntaxes`

</details>

<details>
<summary>Riplix · 1,335 historical directories · 15,671 distinct tracked file paths</summary>

- [.ai](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/.ai) — `handoffs`, `interfaces`, `mail`†, `mail/messages`†, `reviews`◇, `templates`
- [.github](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/.github) — `ISSUE_TEMPLATE`, `workflows`
- [c-test](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/c-test) — `examples`, `examples/network`, `examples/rOS`, `fixtures`, `fixtures/devices`, `fixtures/linkage`, `known-failures`, `known-failures/typedef`, `tests`, `tests/abfm-test`, `tests/advanced`, `tests/advanced/globals`, `tests/advanced/inline-asm`, `tests/advanced/strings`, `tests/bugs`, `tests/core`, `tests/core/arithmetic`, `tests/core/compound`, `tests/core/control-flow`, `tests/core/float`, `tests/core/functions`, `tests/core/operators`, `tests/core/static`, `tests/core/storage`, `tests/core/typedef`, `tests/core/types`, `tests/core/unsigned`, `tests/core/wasm`, `tests/integration`, `tests/memory`, `tests/memory/arrays`, `tests/memory/heap`, `tests/memory/pointers`, `tests/memory/structs`, `tests/optimization`, `tests/preprocessor`, `tests/runtime`, `tests/types`, `tests/uncategorized`, `vendor`, `vendor/c-testsuite`, `vendor/c-testsuite/ci`, `vendor/c-testsuite/runners`, `vendor/c-testsuite/runners/single-exec`, `vendor/c-testsuite/scripts`, `vendor/c-testsuite/scripts/lib-exec`, `vendor/c-testsuite/tests`, `vendor/c-testsuite/tests/single-exec`
- [docs](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/docs) — `arch`, `archive`, `evidence-archives`, `fuse-x`, `fusede`, `graphics`, `graphics/receipts`†, `graphics/receipts/boot-banner`†, `graphics/receipts/fusede-native-composition`◇, `graphics/receipts/fusede-native-composition/failed`◇, `graphics/receipts/keyboard-native`◇, `graphics/receipts/keyboard-native/xkb-corrected-failure`◇, `graphics/receipts/keyboard-native/xkb-initial-failure`◇, `graphics/receipts/lvgl-memory-ac70213`†, `graphics/receipts/native-gui-build-8c2f69b`†, `graphics/receipts/native-gui-build-8c2f69b/earlier`†, `graphics/receipts/native-lvgl-sizing-060efe2`†, `graphics/receipts/native-surfaces-initial`◇, `graphics/receipts/native-surfaces-initial/linux`◇, `graphics/receipts/native-surfaces-initial/rejected-host-wrapper`◇, `graphics/receipts/native-workshop-dc1f1f2`†, `graphics/receipts/native-workshop-dc1f1f2/linux`†, `graphics/receipts/native-workshop-dc1f1f2/mac`†, `graphics/receipts/native-workshop-fb49ef2`†, `graphics/receipts/native-workshop-fb49ef2/linux`†, `graphics/receipts/native-workshop-fb49ef2/mac`†, `graphics/receipts/pixman-native`†, `graphics/receipts/wayland-bootstrap`†, `graphics/receipts/wayland-ffi-call`†, `graphics/receipts/wayland-native-objects-4d4b9cc`†, `graphics/receipts/wayland-runtime-profile`◇, `graphics/receipts/wayland-runtime-profile/client`◇, `graphics/receipts/wayland-runtime-profile/events`◇, `graphics/receipts/wayland-runtime-profile/server`◇, `graphics/receipts/wayland-runtime-profile/services`◇, `graphics/receipts/wayland-runtime-profile/shm`◇, `graphics/receipts/wayland-runtime-profile/shm-initial`◇, `graphics/receipts/wlroots-native-backend`◇, `graphics/receipts/wlroots-native-buffers`◇, `graphics/receipts/wlroots-native-buffers/math`◇, `graphics/receipts/wlroots-native-engine`◇, `graphics/receipts/wlroots-native-engine/registry`◇, `graphics/receipts/wlroots-shm-guard`◇, `handoffs`, `kernel`, `kernel/receipts`†, `kernel/receipts/bootstrap-observations-20261024`†, `kernel/receipts/event-timer-20261024`†, `kernel/receipts/event-timer-20261024/checker-inventory-failure`†, `kernel/receipts/event-timer-20261024/first-fixture-argument-failure`†, `kernel/receipts/event-timer-20261024/fixture-interest-failure`†, `kernel/receipts/event-timer-20261024/linux`†, `kernel/receipts/event-timer-20261024/linux/output`†, `kernel/receipts/event-timer-20261024/mac`†, `kernel/receipts/hp-readonly-radio-92e6db1b-20261024`†, `kernel/receipts/hp-remote-c71abf5-20261023`†, `kernel/receipts/hp-telnet-0f23493`†, `kernel/receipts/native-admission-c39ca74`†, `kernel/receipts/native-admission-c39ca74/earlier`†, `kernel/receipts/native-console-8ee4d87`†, `kernel/receipts/native-console-8ee4d87/additional`†, `kernel/receipts/native-console-8ee4d87/additional/resident`†, `kernel/receipts/native-console-8ee4d87/additional/storage-flush-error`†, `kernel/receipts/native-console-8ee4d87/composed`†, `kernel/receipts/native-console-8ee4d87/original`†, `kernel/receipts/native-console-8ee4d87/original/late-storage-flush-error`†, `kernel/receipts/native-console-8ee4d87/original/oneshot`†, `kernel/receipts/native-console-8ee4d87/original/resident`†, `kernel/receipts/native-console-8ee4d87/original/startup-failure`†, `kernel/receipts/native-console-8ee4d87/original/unsupported-reset`†, `kernel/receipts/native-console-8ee4d87/recovery-reservation`†, `kernel/receipts/native-console-8ee4d87/recovery-reservation/control`†, `kernel/receipts/native-console-8ee4d87/recovery-reservation/fixed`†, `kernel/receipts/native-echo-051eac0`†, `kernel/receipts/native-echo-051eac0/hp-no-device`†, `kernel/receipts/native-echo-051eac0/kvm`†, `kernel/receipts/native-echo-051eac0/kvm/tmp`†, `kernel/receipts/native-echo-051eac0/kvm/tmp/acceptance`†, `kernel/receipts/native-echo-051eac0/kvm/tmp/acceptance/native`†, `kernel/receipts/native-echo-observe-1c1c94a`†, `kernel/receipts/native-fd-wait-db06d43`†, `kernel/receipts/native-fd-wait-db06d43/mac-composed`†, `kernel/receipts/native-gui-2fa4308`†, `kernel/receipts/native-gui-2fa4308/earlier`†, `kernel/receipts/native-gui-2fa4308/earlier/first`†, `kernel/receipts/native-gui-2fa4308/earlier/second`†, `kernel/receipts/native-gui-2fa4308/earlier/third`†, `kernel/receipts/native-gui-command-cache-f83e95f`†, `kernel/receipts/native-gui-command-cache-f83e95f/first-storage-recompile`†, `kernel/receipts/native-gui-composition-7fe4921`†, `kernel/receipts/native-gui-fd-echo-b78493c`†, `kernel/receipts/native-gui-fd-echo-b78493c/failed-initial`†, `kernel/receipts/native-gui-fd-echo-b78493c/failed-initial/tmp`†, `kernel/receipts/native-gui-fd-echo-b78493c/failed-initial/tmp/acceptance`†, `kernel/receipts/native-gui-fd-echo-b78493c/failed-initial/tmp/acceptance/native`†, `kernel/receipts/native-gui-fd-echo-b78493c/passed`†, `kernel/receipts/native-gui-fd-echo-b78493c/passed/tmp`†, `kernel/receipts/native-gui-fd-echo-b78493c/passed/tmp/acceptance`†, `kernel/receipts/native-gui-fd-echo-b78493c/passed/tmp/acceptance/native`†, `kernel/receipts/native-heap-1eb21e5`†, `kernel/receipts/native-heap-1eb21e5/earlier`†, `kernel/receipts/native-heap-1eb21e5/resident`†, `kernel/receipts/native-libc-apps-b89fc7d`†, `kernel/receipts/native-libc-apps-b89fc7d/9b49a76`†, `kernel/receipts/native-libc-apps-b89fc7d/9edd778`†, `kernel/receipts/native-libc-apps-b89fc7d/b89fc7d`†, `kernel/receipts/native-reboot-components`†, `kernel/receipts/native-reboot-late-mac-6e2faac`†, `kernel/receipts/native-reboot-late-mac-6e2faac/first-failed`†, `kernel/receipts/native-reboot-linux-f4b7e25`†, `kernel/receipts/native-reboot-linux-f4b7e25/late-storage-flush-error`†, `kernel/receipts/native-reboot-linux-f4b7e25/production-reset`†, `kernel/receipts/native-reboot-linux-f4b7e25/retained-work`†, `kernel/receipts/native-reboot-linux-f4b7e25/returned-reset`†, `kernel/receipts/native-reboot-linux-f4b7e25/storage-flush-error`†, `kernel/receipts/native-reboot-linux-f4b7e25/unavailable`†, `kernel/receipts/native-reboot-mac-6ac4447`†, `kernel/receipts/native-reboot-mac-6ac4447/first-failed`†, `kernel/receipts/native-reboot-mac-6ac4447/first-failed/production-reset`†, `kernel/receipts/native-reboot-mac-6ac4447/production`†, `kernel/receipts/native-reboot-mac-6ac4447/production-reset`†, `kernel/receipts/native-reboot-participant-56b552a`†, `kernel/receipts/native-reboot-participant-56b552a/storage-flush-error`†, `kernel/receipts/native-reboot-participant-56b552a/unavailable`†, `kernel/receipts/native-remote-boot-c71abf5`†, `kernel/receipts/native-remote-boot-c71abf5/hp-absent`†, `kernel/receipts/native-remote-boot-c71abf5/linux`†, `kernel/receipts/native-remote-boot-c71abf5/linux/normal`†, `kernel/receipts/native-remote-boot-c71abf5/linux/start-failure`†, `kernel/receipts/native-remote-boot-c71abf5/linux/unavailable`†, `kernel/receipts/native-remote-boot-c71abf5/mac`†, `kernel/receipts/native-services-90d2e77`†, `kernel/receipts/native-services-90d2e77/tmp`†, `kernel/receipts/native-services-90d2e77/tmp/acceptance`†, `kernel/receipts/native-services-90d2e77/tmp/acceptance/native`†, `kernel/receipts/native-services-defb16f`†, `kernel/receipts/native-services-defb16f/tmp`†, `kernel/receipts/native-services-defb16f/tmp/acceptance`†, `kernel/receipts/native-services-defb16f/tmp/acceptance/native`†, `kernel/receipts/native-shared-mappings-a2977f8a`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-core`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-core/output`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-core/output/native`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-stop-async`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-stop-async/output`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-stop-async/output/native`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-upstream-fd0`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-upstream-fd0/output`†, `kernel/receipts/native-shared-mappings-a2977f8a/accepted-upstream-fd0/output/native`†, `kernel/receipts/native-shared-mappings-a2977f8a/default-main-build`†, `kernel/receipts/native-shared-mappings-a2977f8a/default-main-build/output`†, `kernel/receipts/native-shared-mappings-a2977f8a/default-main-build/output/native`†, `kernel/receipts/native-shared-mappings-a2977f8a/first-caught-return`†, `kernel/receipts/native-shared-mappings-a2977f8a/first-caught-return/output`†, `kernel/receipts/native-shared-mappings-a2977f8a/first-caught-return/output/native`†, `kernel/receipts/native-shared-mappings-a2977f8a/initial-socket-path`†, `kernel/receipts/native-shared-mappings-a2977f8a/initial-socket-path/output`†, `kernel/receipts/native-shared-mappings-a2977f8a/initial-socket-path/output/native`†, `kernel/receipts/native-shared-mappings-a2977f8a/isolated-closure`†, `kernel/receipts/native-shared-mappings-a2977f8a/isolated-closure/src`†, `kernel/receipts/native-shared-mappings-a2977f8a/isolated-closure/src/build`†, `kernel/receipts/native-shared-mappings-a2977f8a/main-composition`†, `kernel/receipts/native-shared-mappings-a2977f8a/main-composition/output`†, `kernel/receipts/native-shared-mappings-a2977f8a/main-composition/output/native`†, `kernel/receipts/native-shared-mappings-a2977f8a/terminal-accounting`†, `kernel/receipts/native-shared-mappings-a2977f8a/terminal-accounting/output`†, `kernel/receipts/native-shared-mappings-a2977f8a/terminal-accounting/output/native`†, `kernel/receipts/native-sockets-67f2233`†, `kernel/receipts/native-sockets-8e474ac`†, `kernel/receipts/native-virtio-tcp-dc1ddd7`†, `kernel/receipts/native-virtio-tcp-dc1ddd7/allocation-failure`†, `kernel/receipts/native-virtio-tcp-dc1ddd7/connected`†, `kernel/receipts/native-virtio-tcp-dc1ddd7/entropy-unready`†, `kernel/receipts/native-virtio-tcp-dc1ddd7/first-attempt`†, `kernel/receipts/native-virtio-tcp-dc1ddd7/first-attempt/tmp`†, `kernel/receipts/native-virtio-tcp-dc1ddd7/first-attempt/tmp/acceptance`†, `kernel/receipts/native-virtio-tcp-dc1ddd7/first-attempt/tmp/acceptance/connected`†, `kernel/receipts/native-virtio-tcp-dc1ddd7/tmp`†, `kernel/receipts/network-providers-ca1e82f`†, `kernel/receipts/normal-boot-20261024`†, `kernel/receipts/normal-boot-20261024/corrected-main`†, `kernel/receipts/normal-boot-20261024/initial-compile-failure`†, `kernel/receipts/normal-boot-20261024/prior-reconciliation`†, `kernel/receipts/normal-boot-20261024/service`†, `kernel/receipts/public-tcp-11cfecc`†, `kernel/receipts/public-tcp-11cfecc/allocation-failure`†, `kernel/receipts/public-tcp-11cfecc/connected`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/0362e37`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/0362e37/tmp`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/0362e37/tmp/acceptance`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/0362e37/tmp/acceptance/connected`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/10c443e`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/10c443e/tmp`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/10c443e/tmp/acceptance`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/10c443e/tmp/acceptance/connected`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/3a435d4`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/3a435d4/tmp`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/3a435d4/tmp/acceptance`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/3a435d4/tmp/acceptance/connected`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/68b638f`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/68b638f/tmp`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/68b638f/tmp/acceptance`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/68b638f/tmp/acceptance/connected`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/74b73b2`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/74b73b2/tmp`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/74b73b2/tmp/acceptance`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/74b73b2/tmp/acceptance/connected`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/df3d9c5`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/df3d9c5/tmp`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/df3d9c5/tmp/acceptance`†, `kernel/receipts/public-tcp-11cfecc/earlier-attempts/df3d9c5/tmp/acceptance/connected`†, `kernel/receipts/public-tcp-11cfecc/entropy-unready`†, `kernel/receipts/public-tcp-11cfecc/mac-default`†, `kernel/receipts/public-tcp-11cfecc/missing-device`†, `kernel/receipts/public-tcp-11cfecc/tmp`†, `kernel/receipts/shared-backing-ede88c4e`†, `kernel/receipts/signal-policy-20261024`†, `kernel/receipts/signal-policy-20261024/earlier-fixture-failure`†, `kernel/receipts/signal-policy-20261024/linux`†, `kernel/receipts/signal-policy-20261024/linux/output`†, `kernel/receipts/signal-policy-20261024/mac`†, `kernel/receipts/wifi-status-gcc`†, `migration`, `migration/receipts`†, `migration/receipts/ci-startup-9015b80`†, `migration/receipts/native-promotion-c3b7e59`†, `migration/receipts/rfl-cli-static-link-965cbbb`†, `migration/receipts/rfl-cli-static-link-965cbbb/first-failed`†, `networking`, `networking/receipts`†, `networking/receipts/fixed-dns-ff58fc35-20261024`†, `networking/receipts/native-config-be49b10`†, `networking/receipts/native-dns-ae56499e-20261024`†, `networking/receipts/native-dns-vm-d245a9d8-20261024`†, `networking/receipts/native-ping-repeat-9d3bcea`†, `networking/receipts/native-ping-repeat-9d3bcea/control-15724709`†, `networking/receipts/native-ping-repeat-9d3bcea/help-96a901d9`†, `networking/receipts/native-radio-stop-witness`†, `packages`, `receipts`†, `receipts/gui-input-byte-buffer-20261024`†, `receipts/hp-managed-startup-a26161ed-20261024`†, `receipts/hp-managed-startup-a26161ed-20261024/host`†, `receipts/hp-managed-startup-a26161ed-20261024/host/clock-failure`†, `receipts/hp-managed-startup-a26161ed-20261024/host/clock-failure/defs`†, `receipts/hp-managed-startup-a26161ed-20261024/host/failed-log-write`†, `receipts/hp-managed-startup-a26161ed-20261024/host/failed-log-write/defs`†, `receipts/hp-managed-startup-a26161ed-20261024/host/late-listen`†, `receipts/hp-managed-startup-a26161ed-20261024/host/late-listen/defs`†, `receipts/hp-managed-startup-a26161ed-20261024/host/late-listen/tcp`†, `receipts/hp-managed-startup-a26161ed-20261024/host/starting-stop`†, `receipts/hp-managed-startup-a26161ed-20261024/host/starting-stop/defs`†, `receipts/hp-managed-startup-a26161ed-20261024/host/unproved`†, `receipts/hp-managed-startup-a26161ed-20261024/host/unproved/defs`†, `receipts/hp-managed-startup-a26161ed-20261024/initial-fixture-failures`†, `receipts/native-events-27ff8f14`†, `receipts/native-events-27ff8f14/tmp`†, `receipts/native-events-27ff8f14/tmp/client-profile`†, `receipts/native-events-27ff8f14/tmp/client-profile/runtime`†, `receipts/native-events-27ff8f14/tmp/client-profile/runtime/ffi`†, `receipts/native-events-27ff8f14/tmp/client-profile/runtime/protocol`†, `receipts/native-events-27ff8f14/tmp/event-native`†, `receipts/native-events-27ff8f14/tmp/event-native/native`†, `receipts/native-events-27ff8f14/tmp/event-native/wayland-consumer`†, `receipts/native-events-27ff8f14/tmp/event-native/wayland-consumer/wayland`†, `receipts/native-events-27ff8f14/tmp/event-native/wayland-consumer/wayland/ffi`†, `receipts/native-events-27ff8f14/tmp/event-native/wayland-consumer/wayland/protocol`†, `receipts/native-events-27ff8f14/tmp/host-expat`†, `receipts/native-events-8d723a15`†, `receipts/native-events-8d723a15/tmp`†, `receipts/native-events-8d723a15/tmp/components`†, `receipts/native-events-8d723a15/tmp/event-native`†, `receipts/native-events-8d723a15/tmp/event-native/native`†, `receipts/native-events-8d723a15/tmp/event-native/wayland-consumer`†, `receipts/native-events-8d723a15/tmp/event-native/wayland-consumer/wayland`†, `receipts/native-events-8d723a15/tmp/event-native/wayland-consumer/wayland/ffi`†, `receipts/native-events-8d723a15/tmp/event-native/wayland-consumer/wayland/protocol`†, `receipts/native-events-8d723a15/tmp/host-expat`†, `receipts/native-events-e9355db7`†, `receipts/native-events-e9355db7/components`†, `receipts/native-local-3b5bca5c`†, `receipts/native-local-b04656dc`†, `receipts/native-local-b04656dc/fd-growth`†, `receipts/native-local-b04656dc/fd-growth/native`†, `receipts/native-local-b04656dc/initial-admission-failure`†, `receipts/native-local-b04656dc/initial-publish-failure`†, `receipts/native-local-b04656dc/local-native`†, `receipts/native-local-b04656dc/local-native/native`†, `receipts/native-local-b2cc8aa7`†, `receipts/native-local-c2c93cfc`†, `receipts/native-local-d3769ec4`†, `receipts/native-round-b6ea3ff`†, `receipts/native-service-power-20261024`†, `receipts/native-services-0a73f6e7-20261024`†, `receipts/native-services-0a73f6e7-20261024/attempts`†, `receipts/native-services-0a73f6e7-20261024/evidence`†, `receipts/native-services-0a73f6e7-20261024/evidence/file-core`†, `receipts/native-services-0a73f6e7-20261024/evidence/managed`†, `receipts/native-services-0a73f6e7-20261024/evidence/managed/output`†, `receipts/native-services-0a73f6e7-20261024/evidence/managed/output/managed`†, `receipts/native-services-0a73f6e7-20261024/evidence/managed/output/native`†, `receipts/native-services-0a73f6e7-20261024/evidence/remaining`†, `receipts/native-services-0a73f6e7-20261024/evidence/remaining/output`†, `receipts/native-services-0a73f6e7-20261024/evidence/remaining/output/native`†, `receipts/native-services-0a73f6e7-20261024/evidence/remaining/output/unproved`†, `receipts/native-services-0a73f6e7-20261024/evidence/remaining/output/writable-boot-test`†, `receipts/native-services-0a73f6e7-20261024/evidence/remaining/src`†, `receipts/native-services-0a73f6e7-20261024/evidence/remaining/src/build`†, `receipts/native-services-0a73f6e7-20261024/mac`†, `receipts/native-services-0a73f6e7-20261024/mac/candidate-default`†, `receipts/native-services-0a73f6e7-20261024/mac/candidate-socket`†, `receipts/native-services-0a73f6e7-20261024/mac/candidate-socket-repeat`†, `receipts/native-services-0a73f6e7-20261024/mac/diagnostic-20e5f68e`†, `receipts/native-services-0a73f6e7-20261024/mac/main-default`†, `receipts/native-services-0a73f6e7-20261024/mac/main-socket-alone`†, `receipts/native-services-0a73f6e7-20261024/mac/main158-f589d37c`†, `receipts/native-services-components-666dc36b`†, `receipts/native-services-components-666dc36b/corrected`†, `receipts/native-services-components-666dc36b/initial-failed`†, `receipts/native-services-d175978a-20261024`†, `receipts/native-services-d175978a-20261024/attempts`†, `receipts/native-services-d175978a-20261024/attempts/adbc-linux`†, `receipts/native-services-d175978a-20261024/attempts/adbc-linux/output`†, `receipts/native-services-d175978a-20261024/attempts/adbc-linux/output/managed`†, `receipts/native-services-d175978a-20261024/attempts/adbc-linux/output/native`†, `receipts/native-services-d175978a-20261024/attempts/adbc-mac`†, `receipts/native-services-d175978a-20261024/linux`†, `receipts/native-services-d175978a-20261024/linux/output`†, `receipts/native-services-d175978a-20261024/linux/output/managed`†, `receipts/native-services-d175978a-20261024/linux/output/native`†, `receipts/native-services-d175978a-20261024/linux/output/unproved`†, `receipts/native-services-d175978a-20261024/linux/output/writable-boot-test`†, `receipts/native-services-d175978a-20261024/linux/src`†, `receipts/native-services-d175978a-20261024/linux/src/build`†, `receipts/native-services-d175978a-20261024/mac`†, `receipts/native-vm-adapters-e8cd6da`†, `receipts/native-vm-adapters-e8cd6da/anonymous-fd-5db9840`†, `repository-map`, `research`, `rfl`, `self-hosting`, `storage`, `storage/receipts`†, `storage/receipts/hp-local-fcaeb89`†, `storage/receipts/nvme-149cead3`†, `storage/receipts/nvme-149cead3/cases`†, `storage/receipts/nvme-149cead3/jobs`†, `storage/receipts/nvme-149cead3/jobs/20261024T011155Z-john-a3d72eb7397a42bc85a31d7182a5a858`†, `storage/receipts/nvme-149cead3/jobs/20261024T011521Z-john-cdff3b8bb0c749119d873b68db8c137c`†, `storage/receipts/nvme-149cead3/jobs/20261024T011806Z-john-db628e873ae04c01a16ec9f95f4c0462`†, `storage/receipts/nvme-149cead3/jobs/20261024T012144Z-john-08a688c4f9134d88997f24d0af99fd3d`†, `storage/receipts/nvme-149cead3/jobs/20261024T012847Z-john-9c0791981eac49abb556f13f63df0607`†, `storage/receipts/nvme-149cead3/jobs/20261024T013232Z-john-171617c62c6143c5bda2311510100458`†, `storage/receipts/nvme-149cead3/jobs/20261024T014003Z-john-ba0a2d9e812c4aa0983535320630a9a0`†, `storage/receipts/nvme-149cead3/jobs/20261024T014342Z-john-eff9d7af86ad4e798efe6968e706b96f`†, `storage/receipts/nvme-write-f722e983`†, `storage/receipts/nvme-write-f722e983/cases`†, `storage/receipts/nvme-write-f722e983/fixtures`†, `storage/receipts/nvme-write-f722e983/jobs`†, `storage/receipts/nvme-write-f722e983/jobs/20261024T024057Z-john-903adab0bd654fea9f38ad5b94ffb734`†, `storage/receipts/nvme-write-f722e983/jobs/20261024T024408Z-john-069469365cf64950a3c3f6d4be744602`†, `storage/receipts/nvme-write-f722e983/jobs/20261024T024759Z-john-a35562dc02ed49db8365f8223615c806`†, `storage/receipts/nvme-write-f722e983/jobs/20261024T030710Z-john-849baed01fc54e5bb2ea7abfbc96ccc7`†, `storage/receipts/nvme-write-f722e983/linux`†, `storage/receipts/nvme-write-f722e983/reports`†, `storage/receipts/partition-0686d80`†, `storage/receipts/partition-0686d80/final`†, `storage/receipts/partition-0686d80/interim-bae4938`†, `storage/receipts/partition-0686d80/wrapper-failed-bae4938`†, `tooling`, `tooling/receipts`†, `tooling/receipts/mini-boot-durability-33405360`†, `tooling/receipts/mini-boot-identity-b1272a4a`†
- [fuse-x](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/fuse-x) — `examples`, `include`, `libc`, `nanox`, `tests`
- [include](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/include) — `riplix`, `riplix/libc`, `riplix/libc/arpa`, `riplix/libc/netinet`, `riplix/libc/sys`
- [kernel](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/kernel) — `drivers`, `drivers/nvme`, `drivers/ps2`, `drivers/ps2/upstream`, `drivers/virtio`, `drivers/virtio/receipts`†, `drivers/virtio/receipts/2026-10-23-linux-net-865a6ba`†, `drivers/virtio/support`, `drivers/virtio/support/sys`, `drivers/wifi`, `drivers/wifi/radio`, `fs`, `fs/fixtures`, `fs/lwext4`, `fs/lwext4/patches`, `fs/lwext4/patches/experimental`, `fs/lwext4/vendor`, `fs/lwext4/vendor/include`, `fs/lwext4/vendor/include/misc`, `fs/lwext4/vendor/src`, `fs/support`, `graphics`◇, `integration`†, `net`, `net/crypto`, `net/crypto/support`, `net/crypto/support/crypto`, `net/crypto/support/sys`, `net/crypto/vendor`, `tests`
- [libraries](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/libraries) — `deflate`, `dns`, `dns/receipts`†, `graphics`, `graphics/desktop-fonts`, `graphics/desktop-icons`, `image`, `image/vendor`, `ini`, `qr`, `qr/vendor`, `tests`, `text`, `tui-theme`, `unicode`
- [net](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/net) — `lwip`, `lwip/extensions`, `lwip/extensions/icmp`, `lwip/port`, `lwip/port/arch`, `lwip/receipts`†, `lwip/receipts/2026-10-23-bridge-local`†, `lwip/receipts/2026-10-23-credit-local`†, `lwip/receipts/2026-10-23-linux-asan-0b83930`†, `lwip/receipts/2026-10-23-linux-asan-0f84763`†, `lwip/receipts/2026-10-23-linux-bridge-7286a70`†, `lwip/receipts/2026-10-23-linux-client-7a691fe`†, `lwip/receipts/2026-10-23-linux-credit-eb5e19e`†, `lwip/receipts/2026-10-23-linux-icmp-69adb44`†, `lwip/receipts/2026-10-23-linux-passive-e8c7538`†, `lwip/receipts/2026-10-23-linux-sockets-569cb05`†, `lwip/receipts/2026-10-23-listener-restart-local`†, `lwip/receipts/2026-10-23-sockets-local`†, `lwip/vendor`, `lwip/vendor/src`, `lwip/vendor/src/core`, `lwip/vendor/src/core/ipv4`, `lwip/vendor/src/include`, `lwip/vendor/src/include/lwip`, `lwip/vendor/src/include/lwip/priv`, `lwip/vendor/src/include/lwip/prot`, `lwip/vendor/src/include/netif`, `lwip/vendor/src/include/netif/ppp`, `lwip/vendor/src/netif`
- [ports](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/ports) — `basic`, `basic/examples`, `basic/tests`, `chat`, `chat/tests`, `doom`, `doom/assets`, `doom/engine`, `doom/guest`, `doom/guest/include`, `doom/include`, `doom/include/sys`, `doom/savestates`, `doom/src`, `doom/tests`, `doom/tests/titlepic`, `doom/tests/titlepic/lib`, `doom/tools`, `fusede`, `fusede/catalog`, `fusede/icons`, `fusede/icons/lucide`, `fusede/include`, `fusede/native`, `fusede/tests`, `fusede/themes`, `fusede/tools`, `fuzix`, `fuzix/awk`, `fuzix/examples`, `fuzix/manual`, `fuzix/manual/man1`, `fuzix/manual/man6`, `fuzix/native`, `fuzix/ripple`, `fuzix/ripple/curses`, `fuzix/ripple/include`, `fuzix/ripple/include/sys`, `fuzix/ripple/libc`, `fuzix/ripple/mux`, `fuzix/tools`, `fuzix/tools/fixtures`, `fuzix/tools/io-test`, `fuzix/tools/scheduler-test`, `fuzix/tools/shared`, `fuzix/tools/tests`, `fuzix/upstream`, `fuzix/upstream/Applications`, `fuzix/upstream/Applications/MWC`, `fuzix/upstream/Applications/MWC/cmd`, `fuzix/upstream/Applications/TCL`, `fuzix/upstream/Applications/V7`, `fuzix/upstream/Applications/V7/cmd`, `fuzix/upstream/Applications/V7/cmd/sh`, `fuzix/upstream/Applications/V7/games`, `fuzix/upstream/Applications/games`, `fuzix/upstream/Applications/levee`, `fuzix/upstream/Applications/netd`, `fuzix/upstream/Applications/util`, `fuzix/upstream/Kernel`, `fuzix/upstream/Kernel/dev`, `fuzix/upstream/Kernel/dev/68hc11`, `fuzix/upstream/Kernel/dev/80bus`, `fuzix/upstream/Kernel/dev/cpc`, `fuzix/upstream/Kernel/dev/net`, `fuzix/upstream/Kernel/dev/rcbus`, `fuzix/upstream/Kernel/dev/thomson`, `fuzix/upstream/Kernel/dev/z80pack`, `fuzix/upstream/Kernel/dev/zx`, `fuzix/upstream/Kernel/include`, `fuzix/upstream/Kernel/mm`, `fuzix/upstream/Library`, `fuzix/upstream/Library/include`, `fuzix/upstream/Library/include/6303`, `fuzix/upstream/Library/include/6502`, `fuzix/upstream/Library/include/6800`, `fuzix/upstream/Library/include/68000`, `fuzix/upstream/Library/include/6809`, `fuzix/upstream/Library/include/68hc11`, `fuzix/upstream/Library/include/8080`, `fuzix/upstream/Library/include/8085`, `fuzix/upstream/Library/include/8086`, `fuzix/upstream/Library/include/armm4`, `fuzix/upstream/Library/include/arpa`, `fuzix/upstream/Library/include/esp8266`, `fuzix/upstream/Library/include/msp430x`, `fuzix/upstream/Library/include/net`, `fuzix/upstream/Library/include/netinet`, `fuzix/upstream/Library/include/ns32k`, `fuzix/upstream/Library/include/pdp11`, `fuzix/upstream/Library/include/readline`, `fuzix/upstream/Library/include/riscv32`, `fuzix/upstream/Library/include/super8`, `fuzix/upstream/Library/include/sys`, `fuzix/upstream/Library/include/tms9995`, `fuzix/upstream/Library/include/wrx6`, `fuzix/upstream/Library/include/z8`, `fuzix/upstream/Library/include/z80`, `fuzix/upstream/Library/libs`, `fuzix/upstream/Library/libs/curses`, `fuzix/vendor`, `graphics`, `graphics/fonts`, `graphics/include`, `graphics/tests`, `jpipe`, `jpipe/tests`, `klotski`, `klotski/tests`, `klotski/upstream`, `klotski/upstream/data`, `klotski/upstream/src`, `kolf`, `kolf/courses`, `kolf/tests`, `lgeneral`, `lgeneral/platform`, `lgeneral/tests`, `lvgl`, `lvgl/examples`, `lvgl/fonts`, `lvgl/icons`, `lvgl/native`, `lynx`, `lynx/config`, `lynx/fixtures`, `lynx/vendor`, `macos`, `macos/tests`, `music`, `music/tests`, `music/tools`, `nanox`, `nanox/ripple`, `nanox/tools`, `nanox/upstream`, `nanox/upstream/doc`, `nanox/upstream/doc/html`, `nanox/upstream/doc/nano-X`, `nanox/upstream/doc/nano-X/architecture`, `nanox/upstream/doc/nano-X/html`, `nanox/upstream/doc/nano-X/images`, `nanox/upstream/doc/nano-X/install`, `nanox/upstream/doc/nano-X/install/stylesheet-images`, `nanox/upstream/doc/nano-X/nxapi`, `nanox/upstream/doc/nano-X/nxapi/stylesheet-images`, `nanox/upstream/doc/pdf`, `nanox/upstream/src`, `nanox/upstream/src/Configs`, `nanox/upstream/src/Configs/deprecated`, `nanox/upstream/src/demos`, `nanox/upstream/src/demos/nanox`, `nanox/upstream/src/demos/nanox/android-skel`, `nanox/upstream/src/demos/nanox/android-skel/java`, `nanox/upstream/src/demos/nanox/images`, `nanox/upstream/src/drivers`, `nanox/upstream/src/drivers/deprecated`, `nanox/upstream/src/engine`, `nanox/upstream/src/fonts`, `nanox/upstream/src/fonts/compiled`, `nanox/upstream/src/images`, `nanox/upstream/src/images/demos`, `nanox/upstream/src/images/demos/mwin`, `nanox/upstream/src/images/demos/mwin/mwdialog`, `nanox/upstream/src/images/demos/nanox`, `nanox/upstream/src/images/demos/nanox/nxroach`, `nanox/upstream/src/include`, `nanox/upstream/src/nanox`, `nanox/upstream/src/nx11`, `nanox/upstream/src/nx11/X11-local`, `nanox/upstream/src/nx11/X11-local/X11`, `nanox/upstream/src/nx11/X11-local/X11/extensions`, `nanox/upstream/src/nx11/linux`, `nanox/vendor`, `nethack`, `nethack/config`, `nethack/nx`, `nethack/tests`, `nethack/upstream`, `nethack/upstream/DEVEL`, `nethack/upstream/DEVEL/hooksdir`, `nethack/upstream/dat`, `nethack/upstream/doc`, `nethack/upstream/include`, `nethack/upstream/src`, `nethack/upstream/sys`, `nethack/upstream/sys/amiga`, `nethack/upstream/sys/atari`, `nethack/upstream/sys/be`, `nethack/upstream/sys/mac`, `nethack/upstream/sys/msdos`, `nethack/upstream/sys/os2`, `nethack/upstream/sys/share`, `nethack/upstream/sys/share/sounds`, `nethack/upstream/sys/unix`, `nethack/upstream/sys/unix/NetHack.xcodeproj`, `nethack/upstream/sys/unix/NetHack.xcodeproj/project.xcworkspace`, `nethack/upstream/sys/unix/NetHack.xcodeproj/project.xcworkspace/xcshareddata`, `nethack/upstream/sys/unix/NetHack.xcodeproj/xcshareddata`, `nethack/upstream/sys/unix/NetHack.xcodeproj/xcshareddata/xcschemes`, `nethack/upstream/sys/unix/hints`, `nethack/upstream/sys/vms`, `nethack/upstream/sys/wince`, `nethack/upstream/sys/wince/ceinc`, `nethack/upstream/sys/wince/ceinc/sys`, `nethack/upstream/sys/winnt`, `nethack/upstream/util`, `nethack/upstream/win`, `nethack/upstream/win/Qt`, `nethack/upstream/win/Qt4`, `nethack/upstream/win/X11`, `nethack/upstream/win/chain`, `nethack/upstream/win/curses`, `nethack/upstream/win/gem`, `nethack/upstream/win/gnome`, `nethack/upstream/win/macosx`, `nethack/upstream/win/share`, `nethack/upstream/win/tty`, `nethack/upstream/win/win32`, `nethack/upstream/win/win32/vs2017`, `nethack/upstream/win/win32/vs2017/Images`, `nethack/vendor`, `netsurf`, `netsurf/cache`, `netsurf/config`, `netsurf/fixtures`, `netsurf/fixtures/images`, `netsurf/fonts`, `netsurf/frontend`, `netsurf/http`, `netsurf/image`, `netsurf/tests`, `netsurf/upstream`, `netsurf/upstream/libcss`, `netsurf/upstream/libcss/.github`, `netsurf/upstream/libcss/.github/workflows`, `netsurf/upstream/libcss/include`, `netsurf/upstream/libcss/include/libcss`, `netsurf/upstream/libcss/src`, `netsurf/upstream/libcss/src/bytecode`, `netsurf/upstream/libcss/src/charset`, `netsurf/upstream/libcss/src/lex`, `netsurf/upstream/libcss/src/parse`, `netsurf/upstream/libcss/src/parse/properties`, `netsurf/upstream/libcss/src/select`, `netsurf/upstream/libcss/src/select/properties`, `netsurf/upstream/libcss/src/utils`, `netsurf/upstream/libdom`, `netsurf/upstream/libdom/.github`, `netsurf/upstream/libdom/.github/workflows`, `netsurf/upstream/libdom/bindings`, `netsurf/upstream/libdom/bindings/hubbub`, `netsurf/upstream/libdom/bindings/xml`, `netsurf/upstream/libdom/gdb`, `netsurf/upstream/libdom/include`, `netsurf/upstream/libdom/include/dom`, `netsurf/upstream/libdom/include/dom/core`, `netsurf/upstream/libdom/include/dom/events`, `netsurf/upstream/libdom/include/dom/html`, `netsurf/upstream/libdom/src`, `netsurf/upstream/libdom/src/core`, `netsurf/upstream/libdom/src/events`, `netsurf/upstream/libdom/src/html`, `netsurf/upstream/libdom/src/utils`, `netsurf/upstream/libhubbub`, `netsurf/upstream/libhubbub/include`, `netsurf/upstream/libhubbub/include/hubbub`, `netsurf/upstream/libhubbub/perf`, `netsurf/upstream/libhubbub/src`, `netsurf/upstream/libhubbub/src/charset`, `netsurf/upstream/libhubbub/src/tokeniser`, `netsurf/upstream/libhubbub/src/treebuilder`, `netsurf/upstream/libhubbub/src/utils`, `netsurf/upstream/libnsutils`, `netsurf/upstream/libnsutils/include`, `netsurf/upstream/libnsutils/include/nsutils`, `netsurf/upstream/libnsutils/src`, `netsurf/upstream/libparserutils`, `netsurf/upstream/libparserutils/include`, `netsurf/upstream/libparserutils/include/parserutils`, `netsurf/upstream/libparserutils/include/parserutils/charset`, `netsurf/upstream/libparserutils/include/parserutils/input`, `netsurf/upstream/libparserutils/include/parserutils/utils`, `netsurf/upstream/libparserutils/src`, `netsurf/upstream/libparserutils/src/charset`, `netsurf/upstream/libparserutils/src/charset/codecs`, `netsurf/upstream/libparserutils/src/charset/encodings`, `netsurf/upstream/libparserutils/src/input`, `netsurf/upstream/libparserutils/src/utils`, `netsurf/upstream/libwapcaplet`, `netsurf/upstream/libwapcaplet/include`, `netsurf/upstream/libwapcaplet/include/libwapcaplet`, `netsurf/upstream/libwapcaplet/src`, `netsurf/upstream/netsurf`, `netsurf/upstream/netsurf/.github`, `netsurf/upstream/netsurf/.github/workflows`, `netsurf/upstream/netsurf/content`, `netsurf/upstream/netsurf/content/fetchers`, `netsurf/upstream/netsurf/content/fetchers/about`, `netsurf/upstream/netsurf/content/fetchers/file`, `netsurf/upstream/netsurf/content/handlers`, `netsurf/upstream/netsurf/content/handlers/css`, `netsurf/upstream/netsurf/content/handlers/html`, `netsurf/upstream/netsurf/content/handlers/image`, `netsurf/upstream/netsurf/content/handlers/javascript`, `netsurf/upstream/netsurf/content/handlers/javascript/WebIDL`, `netsurf/upstream/netsurf/content/handlers/javascript/duktape`, `netsurf/upstream/netsurf/content/handlers/javascript/none`, `netsurf/upstream/netsurf/content/handlers/text`, `netsurf/upstream/netsurf/desktop`, `netsurf/upstream/netsurf/frontends`, `netsurf/upstream/netsurf/frontends/amiga`, `netsurf/upstream/netsurf/frontends/amiga/agclass`, `netsurf/upstream/netsurf/frontends/amiga/hash`, `netsurf/upstream/netsurf/frontends/amiga/pkg`, `netsurf/upstream/netsurf/frontends/amiga/resources`, `netsurf/upstream/netsurf/frontends/amiga/resources/Pointers`, `netsurf/upstream/netsurf/frontends/amiga/resources/Themes`, `netsurf/upstream/netsurf/frontends/amiga/resources/Themes/AISS`, `netsurf/upstream/netsurf/frontends/amiga/resources/Themes/Default`, `netsurf/upstream/netsurf/frontends/amiga/stringview`, `netsurf/upstream/netsurf/frontends/atari`, `netsurf/upstream/netsurf/frontends/atari/doc`, `netsurf/upstream/netsurf/frontends/atari/gemtk`, `netsurf/upstream/netsurf/frontends/atari/plot`, `netsurf/upstream/netsurf/frontends/atari/res`, `netsurf/upstream/netsurf/frontends/atari/res/icons`, `netsurf/upstream/netsurf/frontends/atari/res/icons/toolbar`, `netsurf/upstream/netsurf/frontends/atari/res/icons/toolbar/atfact`, `netsurf/upstream/netsurf/frontends/atari/res/icons/toolbar/default`, `netsurf/upstream/netsurf/frontends/atari/scripts`, `netsurf/upstream/netsurf/frontends/beos`, `netsurf/upstream/netsurf/frontends/beos/res`, `netsurf/upstream/netsurf/frontends/beos/res/throbber`, `netsurf/upstream/netsurf/frontends/framebuffer`, `netsurf/upstream/netsurf/frontends/framebuffer/fbtk`, `netsurf/upstream/netsurf/frontends/framebuffer/res`, `netsurf/upstream/netsurf/frontends/framebuffer/res/fonts`, `netsurf/upstream/netsurf/frontends/framebuffer/res/icons`, `netsurf/upstream/netsurf/frontends/framebuffer/res/pointers`, `netsurf/upstream/netsurf/frontends/gtk`, `netsurf/upstream/netsurf/frontends/gtk/res`, `netsurf/upstream/netsurf/frontends/gtk/res/gtk2`, `netsurf/upstream/netsurf/frontends/gtk/res/gtk3`, `netsurf/upstream/netsurf/frontends/gtk/res/throbber`, `netsurf/upstream/netsurf/frontends/monkey`, `netsurf/upstream/netsurf/frontends/riscos`, `netsurf/upstream/netsurf/frontends/riscos/appdir`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Docs`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources/Fonts`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources/Fonts/NSSymbol`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources/en`, `netsurf/upstream/netsurf/frontends/riscos/appdir/Resources/nl`, `netsurf/upstream/netsurf/frontends/riscos/configure`, `netsurf/upstream/netsurf/frontends/riscos/content-handlers`, `netsurf/upstream/netsurf/frontends/riscos/distribution`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Cache`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Cache/Caches`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Cache/Resources`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Cache/Resources/UK`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/Acorn`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/Apple`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/C0`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/C1`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/G94`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/G94x94`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/ISO2022/G96`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Encodings/Microsoft`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Files`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Themes`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Themes/Morris4`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!Boot/Resources/!Unicode/Themes/Ursula`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/310`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/310/Modules`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/310/Modules/Network`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/400`, `netsurf/upstream/netsurf/frontends/riscos/distribution/!System/400/Modules`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/ARMEABISupport`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/AcornURI`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Cache`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/CryptRand`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Iconv`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Iconv/doc`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Iconv/licenses`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/SharedULib`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Tinct`, `netsurf/upstream/netsurf/frontends/riscos/distribution/3rdParty/Unicode`, `netsurf/upstream/netsurf/frontends/riscos/gui`, `netsurf/upstream/netsurf/frontends/riscos/scripts`, `netsurf/upstream/netsurf/frontends/riscos/templates`, `netsurf/upstream/netsurf/frontends/windows`, `netsurf/upstream/netsurf/frontends/windows/res`, `netsurf/upstream/netsurf/frontends/windows/res/icons`, `netsurf/upstream/netsurf/frontends/windows/res/throbber`, `netsurf/upstream/netsurf/include`, `netsurf/upstream/netsurf/include/netsurf`, `netsurf/upstream/netsurf/resources`, `netsurf/upstream/netsurf/resources/de`, `netsurf/upstream/netsurf/resources/en`, `netsurf/upstream/netsurf/resources/icons`, `netsurf/upstream/netsurf/resources/icons/16x16`, `netsurf/upstream/netsurf/resources/icons/16x16/actions`, `netsurf/upstream/netsurf/resources/icons/24x24`, `netsurf/upstream/netsurf/resources/icons/24x24/actions`, `netsurf/upstream/netsurf/resources/icons/48x48`, `netsurf/upstream/netsurf/resources/icons/48x48/actions`, `netsurf/upstream/netsurf/resources/it`, `netsurf/upstream/netsurf/resources/ja`, `netsurf/upstream/netsurf/resources/nl`, `netsurf/upstream/netsurf/resources/zh_CN`, `netsurf/upstream/netsurf/tools`, `netsurf/upstream/netsurf/utils`, `netsurf/upstream/netsurf/utils/http`, `netsurf/upstream/netsurf/utils/nsurl`, `opus`, `pixman`, `pixman/native`, `pkg`, `pkg/tests`, `puzzles`, `puzzles/tests`, `puzzles/upstream`, `quickjs`, `quickjs/config`, `quickjs/examples`, `quickjs/examples/system-sample`, `quickjs/tests`, `quickjs/upstream`, `quickjs/upstream/doc`, `quickjs/upstream/examples`, `quickjs/upstream/tests`, `sdl`, `sdl/c16`, `sdl/mixer`, `sdl/platform`, `sdl/tests`, `services`, `services/examples`, `services/native`, `services/tests`, `shikaku`, `shikaku/tests`, `ssh`, `ssh/config`, `ssh/config/client`, `ssh/crypto`, `ssh/examples`, `ssh/tests`, `ssh/upstream`, `ssh/upstream/src`, `ssh/upstream/wolfssh`, `syma`, `syma/examples`, `syma/examples/experiments`, `syma/examples/notebooks`, `syma/examples/oop`, `syma/examples/todo`, `syma/examples/vm`, `syma/examples/worksheets`, `syma/library`, `syma/tests`, `syma/tests/programs`, `telegram`, `telegram/tests`, `telegram/upstream`, `telegram/vendor`, `telegram/vendor/tinf`, `tls`, `tls/audit`, `tls/config`, `tls/roots`, `tls/tests`, `tls/upstream`, `tls/upstream/src`, `tls/upstream/wolfcrypt`, `tls/upstream/wolfcrypt/src`, `tls/upstream/wolfssl`, `tls/upstream/wolfssl/openssl`, `tls/upstream/wolfssl/wolfcrypt`, `tls/upstream/wolfssl/wolfcrypt/port`, `tls/upstream/wolfssl/wolfcrypt/port/Espressif`, `tls/upstream/wolfssl/wolfcrypt/port/Renesas`, `tls/upstream/wolfssl/wolfcrypt/port/af_alg`, `tls/upstream/wolfssl/wolfcrypt/port/aria`, `tls/upstream/wolfssl/wolfcrypt/port/arm`, `tls/upstream/wolfssl/wolfcrypt/port/atmel`, `tls/upstream/wolfssl/wolfcrypt/port/autosar`, `tls/upstream/wolfssl/wolfcrypt/port/caam`, `tls/upstream/wolfssl/wolfcrypt/port/cavium`, `tls/upstream/wolfssl/wolfcrypt/port/cypress`, `tls/upstream/wolfssl/wolfcrypt/port/devcrypto`, `tls/upstream/wolfssl/wolfcrypt/port/intel`, `tls/upstream/wolfssl/wolfcrypt/port/iotsafe`, `tls/upstream/wolfssl/wolfcrypt/port/kcapi`, `tls/upstream/wolfssl/wolfcrypt/port/maxim`, `tls/upstream/wolfssl/wolfcrypt/port/nxp`, `tls/upstream/wolfssl/wolfcrypt/port/pic32`, `tls/upstream/wolfssl/wolfcrypt/port/psa`, `tls/upstream/wolfssl/wolfcrypt/port/realtek`, `tls/upstream/wolfssl/wolfcrypt/port/riscv`, `tls/upstream/wolfssl/wolfcrypt/port/rpi_pico`, `tls/upstream/wolfssl/wolfcrypt/port/sealsq`, `tls/upstream/wolfssl/wolfcrypt/port/silabs`, `tls/upstream/wolfssl/wolfcrypt/port/st`, `tls/upstream/wolfssl/wolfcrypt/port/ti`, `tls/upstream/wolfssl/wolfcrypt/port/tropicsquare`, `tls/upstream/wolfssl/wolfcrypt/port/xilinx`, `tls/upstream/wolfssl/wolfcrypt/port/xilinx/versal_gen2_asu`, `wayland`, `wayland/native`, `wayland/native/adapters`, `wayland/native/ffi`, `wayland/native/patches`, `wifi`◇, `wifi/native`◇, `wifi/tests`◇, `wlroots`, `wlroots/native`, `wlroots/native/adapters`, `wlroots/native/include`, `wlroots/native/include/native`, `wlroots/native/include/util`, `wlroots/native/patches`, `xkbcommon`, `xkbcommon/native`, `ytmusic`, `ytmusic/extraction`
- [provenance](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/provenance)
- [rcc-backend](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-backend) — `src`, `src/function`, `src/function/tests`, `src/instr`, `src/instr/binary`, `src/instr/pointers`, `src/instr/tests`, `src/instr/wide`, `src/lower`, `src/lower/loop_registers`, `src/optimize`, `src/optimize/counted_loops`, `src/optimize/locals`, `src/optimize/phi`, `src/optimize/redundancy`, `src/optimize/ssa`, `src/regmgmt`, `src/tests`
- [rcc-codegen](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-codegen) — `src`
- [rcc-common](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-common) — `src`
- [rcc-driver](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-driver) — `src`, `tests`
- [rcc-frontend](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-frontend) — `src`, `src/ast`, `src/codegen`, `src/codegen/codegen`, `src/codegen/expressions`, `src/codegen/statements`, `src/lexer`, `src/parser`, `src/parser/expressions`, `src/semantic`, `src/semantic/expressions`, `src/typed_ast`, `src/types`, `tests`
- [rcc-ir](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-ir) — `src`, `src/ir`, `src/text`, `tests`
- [rcc-native](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-native) — `examples`, `src`, `src/bin`, `tests`, `tests/fixtures`
- [rcc-native-runtime](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-native-runtime) — `src`, `src/bin`
- [rcc-portable](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-portable) — `asm`, `driver`, `guest`, `guest/include`, `native`, `native-archive`, `native-driver`, `native-sdk`, `native-sdk/tests`, `native/tests`, `native/tests/modules`, `native/tests/variadic`, `qbe`, `qbe/include`, `ripple`, `src`, `tests`, `upstream`, `upstream/cproc`, `upstream/qbe`, `upstream/qbe/amd64`, `upstream/qbe/arm64`, `upstream/qbe/doc`, `upstream/qbe/minic`, `upstream/qbe/minic/test`, `upstream/qbe/rv64`, `upstream/qbe/test`, `upstream/qbe/tools`, `upstream/qbe/tools/mgen`, `x64`, `x64-link`, `x64-link/tests`
- [rcc-preprocessor](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-preprocessor) — `src`, `src/directives`, `src/lexer`, `src/parser`, `tests`
- [rcc-test](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-test) — `src`, `src/tui`, `src/tui/executor`, `src/tui/handlers`, `src/tui/modals`, `src/tui/ui`
- [rcc-wasm](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rcc-wasm) — `browser`, `examples`, `examples/browser`, `examples/todomvc`, `runtime`, `src`, `tests`, `tests/cases`, `tests/fixtures`
- [research](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/research) — `dualsense`
- [rfl](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rfl) — `apps`, `apps/commander`, `apps/commander/themes`, `apps/files`, `apps/music`, `apps/pkg`, `apps/rift`, `apps/rift/themes`, `apps/telegram`, `apps/todomvc`, `benchmarks`, `editors`, `editors/intellij`, `editors/intellij/src`, `editors/intellij/src/main`, `editors/intellij/src/main/java`, `editors/intellij/src/main/java/org`, `editors/intellij/src/main/java/org/ripple`, `editors/intellij/src/main/java/org/ripple/rfl`, `editors/intellij/src/main/resources`, `editors/intellij/src/main/resources/META-INF`, `editors/intellij/src/main/resources/icons`, `editors/intellij/src/test`, `editors/intellij/src/test/java`, `editors/intellij/src/test/java/org`, `editors/intellij/src/test/java/org/ripple`, `editors/intellij/src/test/java/org/ripple/rfl`, `editors/intellij/tests`, `editors/vscode`, `editors/vscode/syntaxes`, `examples`, `examples/macros`, `host`, `lib`, `native-runtime`, `os`, `platform`, `platform/common`, `platform/macos`, `platform/riplix`, `src`, `src/bin`, `src/check`, `src/check/closures`, `src/check/constructors`, `src/check/kinds`, `src/check/projections`, `src/check/traits`, `src/format`, `src/ide`, `src/lower`†, `src/lower/callbacks`†, `src/lsp`, `src/macros`, `src/modern`, `src/modern/lower`, `src/parser`, `src/parser/comprehension`, `src/rename`, `std`, `std/net`, `tests`, `tests/fixtures`, `tests/fixtures/network`, `tests/native`, `tests/support`†, `tools`†
- [runtime](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/runtime) — `include`, `net`, `ros`, `src`, `tests`, `tests/float`
- [rvm](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/rvm) — `src`, `src/audio`, `src/crypto`, `src/debugger_ui`, `src/mode`, `src/network`, `src/vm`, `src/vm/jit`, `src/vm/jit/emit`, `src/web`, `tests`, `tests/asm`, `tests/expected`, `tools`
- [scripts](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/scripts) — `tests`
- [src](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/src) — `bf-macro-expander`, `bf-macro-expander/src`, `bf-macro-expander/tests`, `ripple-asm`, `ripple-asm/src`, `ripple-asm/src/bf_cpu`, `ripple-asm/src/linker`, `ripple-asm/tests`, `ripple-asm/tests/fixtures`
- [tests](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tests) — `native`, `native/boot-evidence`, `native/wayland-connection`, `native/wayland-connection/ffi`, `native/wayland-connection/src`, `native/wayland-fixed`, `network`, `reboot`, `reboot/include`, `reboot/include/riplix`, `remote`, `storage`
- [tools](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/tools) — `network`, `packages`, `packages/repo`, `x86_64`, `x86_64/boot`, `x86_64/graphics`, `x86_64/hardware`, `x86_64/hardware/receipts`, `x86_64/hardware/receipts/2026-10-22`, `x86_64/hardware/receipts/2026-10-23`, `x86_64/hardware/ssh`, `x86_64/input`, `x86_64/linux`, `x86_64/math`, `x86_64/math/src`, `x86_64/process-memory`, `x86_64/riplix`, `x86_64/tests`, `x86_64/tests/fixtures`, `x86_64/tui-wave`, `x86_64/userland`
- [userspace](https://github.com/Ahineya/riplix/tree/075eb02f50e9eab4018831dfc612d3b912cb6f13/userspace) — `dash`, `dash/upstream`, `dash/upstream/src`, `dash/upstream/src/bltin`, `libc`, `libc/address`, `libc/address/include`, `libc/address/include/arpa`, `libc/address/include/netinet`, `libc/address/include/sys`, `libc/address/receipts`†, `libc/musl-core`, `libc/musl-float`, `libc/musl-setjmp`, `libc/musl-temp`, `libc/musl-temp/upstream`, `libc/tlsf`, `reboot`, `remote`, `sbase`, `sbase/upstream`, `sbase/upstream/libutf`, `sbase/upstream/libutil`, `shutdown`

</details>

## Commit register

Every commit reachable from the local refs is listed once per repository, grouped by author month. Braintease entries give the original subject and the main directories changed relative to the first parent (by file count, up to three). Riplix entries use + for main ancestry and ~ for other reachable commits. Squash-merging can leave both versions of a change in the record. A hash can be opened with `git show HASH` in the corresponding checkout.

<details>
<summary>Braintease · 2025-07 · 42 commits</summary>

````text
2025-07-23  9506bc48  basic stuff  [src, (root), public]
2025-07-23  cf81ba05  Editor works  [src]
2025-07-23  268756f5  Interpreter works  [src, (root)]
2025-07-24  706c0ed3  A lot of stuff  [src]
2025-07-24  32168816  Turbo speed  [src]
2025-07-24  03fa8121  More stuff  [src, (root)]
2025-07-24  50e64da3  bf experiments  [src]
2025-07-24  0f09437f  Lanes coloring  [src, (root)]
2025-07-24  ea67f18a  Multiple editors  [src, (root)]
2025-07-24  5b4b6e0b  Macro expander  [src, (root)]
2025-07-25  e8dae678  Macro decorations  [src]
2025-07-25  7ff4a11b  Macro autocomplete  [src]
2025-07-25  3b435a34  Autocomplete bugfix  [src]
2025-07-25  75221154  Fix bugs  [src]
2025-07-25  920ef395  Add tooltips  [src, (root)]
2025-07-25  5100991d  Macro expander settings  [src]
2025-07-25  088a607b  Fix macro strip comments  [src]
2025-07-25  995a943b  Make compact debugger view  [src]
2025-07-25  29acf91c  Remove tape size limit in UI  [src]
2025-07-25  b6f3f35a  Make max tape length 150k because reasons  [src]
2025-07-25  80e03c21  Stuff  [src, (root)]
2025-07-25  0853ba9b  Rust interpreter  [src, rust-bf, (root)]
2025-07-25  1e4472cb  Worker-based interpreter  [src, rust-bf]
2025-07-25  3cc4238e  Batched turbo execution  [src, rust-bf]
2025-07-25  d01780dd  Optimized rust interpreter  [rust-bf]
2025-07-25  b4312e30  Optimizations  [rust-bf, (root), src]
2025-07-25  9c995596  more opts  [rust-bf, src]
2025-07-25  5bc49a4e  Fix breakpoints  [src, rust-bf]
2025-07-25  c266cd6b  More stuff  [rust-bf]
2025-07-26  077741c3  Debugger visuals  [doc, src]
2025-07-26  ef8f4305  Add debugger lane view  [src]
2025-07-26  5b3472ff  Cleanup  [src]
2025-07-26  acc2d987  Stuff  [src, doc]
2025-07-26  2f9b284f  More stuff  [src]
2025-07-26  74ae7e69  Colorize todo comments  [src]
2025-07-26  15511dd0  command-click  [src]
2025-07-26  fb9fd180  Fix macro tokenization  [src]
2025-07-26  0dea8d17  Tokenizer colors  [src]
2025-07-26  44b2f0ba  more architecture  [src, doc]
2025-07-26  91676f50  Add automatic macroexpand  [src]
2025-07-26  68071125  multilane macro  [src, rust-bf]
2025-07-26  ba15858b  Remove rust experiment. Add tape save/load, add run from cursor  [src, rust-bf, (root)]
````

</details>

<details>
<summary>Braintease · 2025-08 · 368 commits</summary>

````text
2025-08-01  536db813  Stuff  [src]
2025-08-02  8454e5ca  Fixes  [src]
2025-08-02  693081b6  Fix paste  [src]
2025-08-02  13f75a71  Add files tab  [src]
2025-08-02  c7c3d32e  Saving files  [(root), src]
2025-08-02  7ea5da8e  Fix macro expander issues  [src]
2025-08-02  e4f8d2e0  Macro system v2  [src]
2025-08-02  55a99922  Macro system v2  [src]
2025-08-02  c4c3c028  Fiiingeeeers  [src]
2025-08-03  f33697b3  Add more builtins  [src]
2025-08-03  e9f3a4d9  More stuff  [src]
2025-08-03  a7a5a974  Move macro expander to web worker  [src]
2025-08-03  25bf7afb  thingies  [src]
2025-08-03  50b76d3f  Improve macro expansion  [src]
2025-08-03  bf650706  Update cpu  [src]
2025-08-03  971ddadb  Improve multiline macro highlighting  [src]
2025-08-03  e66e64ce  Add marks tab  [src]
2025-08-03  a27bcad5  Make marks view compact  [src]
2025-08-03  25bf3705  SL opcode  [src]
2025-08-04  d51b38a3  SLT, SLTU  [doc, src]
2025-08-04  4f9f580c  Improve tokenizer performance  [src]
2025-08-04  e4f3caff  cpu alu done  [src]
2025-08-04  93945d2e  Performance stuff  [src]
2025-08-04  43bb5c3f  Virtualize editor lines  [src]
2025-08-04  608b0677  search  [src]
2025-08-04  b80f9336  scroll to search result  [src]
2025-08-04  9f82b43d  Search fix  [src]
2025-08-04  b90dbdb0  Search fix  [src]
2025-08-04  2ef380ff  Quick nav  [src]
2025-08-04  d2784174  Quick nav  [src]
2025-08-04  d7b89bf1  Quicknav fixes  [src]
2025-08-04  fa434962  upd  [(root), doc]
2025-08-04  37bc6083  sourcemaps prd  [docs, doc, src]
2025-08-04  5a09424b  Somehow works  [src]
2025-08-04  9333f6b5  moved macro panel  [src]
2025-08-04  66e26299  Beautify  [src]
2025-08-05  0b6204c8  Macro expander v3  [src, (root), docs]
2025-08-05  9d49727b  UI  [src]
2025-08-05  870608be  Custom virtual scroll  [src, (root)]
2025-08-05  76d6b85f  Fixed large tapes  [src]
2025-08-05  6a237d9b  Canvas tabe  [src]
2025-08-05  210ff3c2  Crosshair highlight  [src]
2025-08-05  fa107dd9  Better tape view  [src]
2025-08-05  e990c146  better  [src]
2025-08-05  cbb9cc62  Tape view smooth as butter  [src]
2025-08-05  70dfbe6b  Better canvas  [src]
2025-08-05  9ab00707  Much more improved canvas  [src]
2025-08-05  f7dac13f  remove dom debugger renderer  [src]
2025-08-05  e4b59f36  akhdfbgsdlifgb  [src]
2025-08-05  bffadc5e  More improvements  [src, public, (root)]
2025-08-05  85f28431  stuff  [src, (root)]
2025-08-05  09280a6f  Resizeable editors  [src]
2025-08-05  738b54c0  thingies  [src]
2025-08-05  f2bf994d  cut line  [src]
2025-08-05  a938ff32  Refactor editor  [src]
2025-08-05  75d5be9f  Refactor editor  [src]
2025-08-06  033747f5  Minimap attempt  [src, public]
2025-08-06  d1b4adc6  Unfuck editor  [src]
2025-08-06  f9d0e0f2  Unfuck minimap  [src]
2025-08-06  bf583ad8  mimimi  [src]
2025-08-06  a3fbce33  Unfuck minimap  [src]
2025-08-06  f77f7b62  ee  [src]
2025-08-06  8db7b3b9  Jump to error  [src]
2025-08-06  765bcf66  Features mimi  [src]
2025-08-06  b2fbb128  Rename refactor  [src]
2025-08-06  98632701  More thingies  [src]
2025-08-06  87ef0704  Much better  [src]
2025-08-06  57f7891a  thingies  [src]
2025-08-07  f6178866  Stuff and cpu  [src, docs]
2025-08-07  8f7f9214  cpu achieves turing-completeness  [src]
2025-08-07  06d5dc1e  Thingies  [src, (root)]
2025-08-07  1293ddd9  Hash macro invocation and friends  [src, (root)]
2025-08-07  8d690a23  More things  [src]
2025-08-07  14f6047d  Good fixes  [src]
2025-08-07  76938b3c  Mooo  [src]
2025-08-07  7ad7e21f  VM output  [src]
2025-08-07  4327bc1a  Move interpreter to webworker  [src, (root), docs]
2025-08-07  a927408b  Webworker interpreter  [src]
2025-08-07  81abc25c  Fixed issues  [src]
2025-08-07  96573cf0  Feature-chan is nearly done  [src]
2025-08-07  c265d755  if you are persistent enough issues are not issues but opportunities  [src]
2025-08-07  f592815c  Feature-chan works ^_^  [src]
2025-08-07  5f17bfc9  meh  [src]
2025-08-07  4f753371  SAB is working somehow  [(root), src]
2025-08-07  bec484f0  Poo poo pee pee  [src, (root)]
2025-08-07  47fc3919  Once a loner had a boner  [src, (root)]
2025-08-07  2348a8fc  Fucking ASM  [src, (root), build]
2025-08-07  820933f8  Asm programs  [src, (root), build]
2025-08-07  6dd62d37  Improvements  [src, (root), build]
2025-08-07  f0c0774f  Throw away some garbage, bad code  [src, (root), build]
2025-08-07  9cb34a31  Add assembly editor  [src]
2025-08-08  903126fe  rnd + fix microcode jump pc calculation  [src]
2025-08-08  1f42bd68  Fix bugs  [src]
2025-08-08  866f9b1a  disassembly  [src, (root)]
2025-08-08  8b0fc8b7  Disassembly panel  [src]
2025-08-08  6f6535da  Improvements  [src]
2025-08-08  da3a9c9e  mbaaa  [src]
2025-08-08  c725c2b4  Improve cpu debugger panel  [src]
2025-08-08  e952c39e  Bedder right panel  [src]
2025-08-08  d3df86b1  Something was improved  [src]
2025-08-08  21cc7399  Watch cells  [src]
2025-08-08  f7edb480  Assembly auto-compilation  [src]
2025-08-09  cd3e63a6  Rust interpreter  [src]
2025-08-09  262463e1  Add optimiz moo boo brain fart  [src]
2025-08-09  e211cb6d  Integrate WASM interpreter in UI  [public, src, (root)]
2025-08-09  b10c3a1f  Fix live asm  [src]
2025-08-09  7838259a  Ainane ainanenane  [src, public]
2025-08-09  a13265e3  Improve wasm build scripts  [src, (root), public]
2025-08-09  748b474a  Rust assembler and linker  [src]
2025-08-09  becffc04  Replace ts assembler with the rust one  [src]
2025-08-09  7136f85c  Assembler and linker fully work in UI  [src, (root)]
2025-08-09  5ed4c9f6  asm reference  [(root), scripts, src]
2025-08-09  c2269480  savepoint  [src, (root), scripts]
2025-08-09  97123336  Integrated wasm macro expander  [src]
2025-08-09  e824e458  Macro expander wasm  [src]
2025-08-09  ae061c08  I have fingers and they are fun  [(root)]
2025-08-09  d24fee00  asm -> obj -> bfm -> bf -> run peepeeline works  [src, (root)]
2025-08-09  e76113c5  Fix bugs in assembler  [src, (root)]
2025-08-09  db7dfe29  Add rbt  [src, rbt, (root)]
2025-08-09  72efacc1  C M2  [rcc-frontend, rcc-codegen, rcc-ir]
2025-08-09  0ac4afb8  Pointers, array access, strings  [c-code, (root), rcc-frontend]
2025-08-09  f64d688a  Structs, ifs, arrays, and a lot of other shit without which even other shit won't work  [c-code, rcc-frontend, (root)]
2025-08-09  e6a4a669  Regression test suite for RCC  [c-code, rcc-frontend, rcc-ir]
2025-08-09  edcc3d7d  Just shit here and there  [c-code, (root)]
2025-08-09  6ba785de  Structs, ifs, arrays, and a lot of other shit without which even other shit won't work  [(root), rcc-frontend, c-code]
2025-08-09  bcb01fab  Fix A LOT OF ISSUES  [(root), src, rcc-frontend]
2025-08-09  9e90891d  I killed myself today, For second life replay  [rcc-ir, c-code, docs]
2025-08-09  7934e275  Array initializers  [c-code, rcc-ir, (root)]
2025-08-10  2dca72a8  Much Progress, Such Wow  [rcc-ir, c-code, rcc-driver]
2025-08-10  27ed9b7e  Pointer provenance  [c-code, docs, rcc-ir]
2025-08-10  75021050  More tests  [c-code, (root), rcc-driver]
2025-08-10  0a7b1e1d  Inline assembly  [rcc-frontend, (root), c-code]
2025-08-10  aa970db2  Runtime  [c-code, runtime, (root)]
2025-08-10  02ead207  Updated linker to support .par archive  [runtime, src, (root)]
2025-08-10  135dc1fb  Compiler test runner improvements  [c-code, c-test, (root)]
2025-08-10  b97f4f71  Better tests structure  [c-test, runtime]
2025-08-10  89504ac7  Update readmes  [(root), c-test]
2025-08-10  57ab311d  Add timeout and verbose flags to test runner  [c-test, runtime, (root)]
2025-08-10  4d595eb3  Stuff  [c-test, runtime, (root)]
2025-08-10  22ba183f  Things  [(root), c-test, rcc-driver]
2025-08-10  0d3586a1  Savepoint  [docs, runtime]
2025-08-10  26c6621b  Progress progress set me free  [runtime, c-test, rcc-ir]
2025-08-10  3e4c4547  Fix issues, make new bugs, usual developer shit  [src, c-test, runtime]
2025-08-10  a1d871f3  Thingws  [c-test, rcc-ir, runtime]
2025-08-10  b8616a06  More fixes  [c-test, runtime, rcc-codegen]
2025-08-10  7c6cbc05  GTFO  [rcc-ir, runtime]
2025-08-10  ba19762f  Even more fixes  [runtime, c-test, rcc-ir]
2025-08-10  8bec2d17  Fixes  [runtime, c-test, (root)]
2025-08-11  97fc0238  Split the fuck out of lowerer  [rcc-ir, runtime, (root)]
2025-08-11  3b472539  Cleanup, cleandown  [rcc-codegen, rcc-ir, runtime]
2025-08-11  0f7bf028  Start golden impl  [rcc-ir, runtime, c-test]
2025-08-11  c687bc6a  Rvm  [rvm, golden-impl, (root)]
2025-08-11  fbd9de0d  Tests for golden vm implementation  [(root), c-test, test_multifile]
2025-08-11  8453b111  rvm debug improvements  [(root), rvm, src]
2025-08-11  38daedb0  Add tui debugger  [rvm, (root)]
2025-08-11  a4a69a68  TUI improvements  [rvm]
2025-08-11  4c2d34a7  Debugger improvement  [rvm]
2025-08-11  ea771e56  break at address  [rvm]
2025-08-11  83d4945a  Even more debugger improvements  [rvm]
2025-08-11  080b5ff2  Better layout  [rvm]
2025-08-11  08f49815  Refactor tui debugger  [rvm, src]
2025-08-11  332ea686  Make memory layout fixed in debugger  [rvm]
2025-08-11  3d090fe2  Better UI  [rvm]
2025-08-11  d924ef38  Breakpoints window  [rvm]
2025-08-11  ba9d1eb4  Improve breakpoints window  [rvm]
2025-08-11  3221f9fd  Better disassembly view  [rvm, src]
2025-08-11  ffe00e05  Make debugger absolutely sexy  [rvm]
2025-08-11  f7284417  Fix issues  [c-test, runtime, src]
2025-08-11  0f94baaa  Fix stuff  [runtime, rvm]
2025-08-11  eb3f750b  So much good things have happened  [rcc-ir, runtime, rvm]
2025-08-11  69c0b6f0  Fix issues  [rcc-ir, c-test, runtime]
2025-08-12  fd480d1c  More nice things. Everything is so nice.  [c-test, rcc-ir, runtime]
2025-08-12  983ef964  Cries in assembly  [c-test, rcc-ir, (root)]
2025-08-12  689210f2  More logging is good, more logging is transparency  [rcc-ir, (root), c-test]
2025-08-12  13eb34db  One step forward, two steps back  [runtime, rcc-ir, (root)]
2025-08-12  9fd112a2  Progress progress, where are you, progress progress, I love you  [runtime, rcc-ir, c-test]
2025-08-12  e8db74de  POINTERS GOT FUCKED  [c-test, runtime, (root)]
2025-08-12  4312fd94  One tiiiiny step forward  [rcc-frontend, runtime]
2025-08-12  44ef2296  One more, one more step  [runtime, c-test, rcc-ir]
2025-08-12  4245ba88  Fixed everything  [rcc-ir, runtime, docs]
2025-08-12  11fcb836  More tests  [c-test, runtime]
2025-08-12  ab9b37a0  One more step. A steppie if you will  [runtime, c-test, rcc-frontend]
2025-08-12  1974422b  Fixes  [rcc-ir, runtime]
2025-08-12  d1cb38ed  Docs  [docs]
2025-08-12  750e9c84  Unfuck frontend  [rcc-frontend, rcc-ir, runtime]
2025-08-12  4f635440  Backend v2  [rcc-ir, docs]
2025-08-12  b8a00623  Error fixes  [rcc-ir]
2025-08-12  0fd469e8  Clippy fix  [rcc-ir]
2025-08-12  89d29d6d  Encapsulate register manager  [rcc-ir]
2025-08-12  2ba45ced  Docs  [rcc-ir, docs]
2025-08-12  b23765aa  Savepoint  [rcc-ir]
2025-08-12  723e8ed7  Things + Stuff + Hehehe  [rcc-ir, docs, rcc-driver]
2025-08-12  985bf8bb  The Great Migration To 32 Registers  [rcc-ir, runtime, rcc-codegen]
2025-08-12  480de524  The Great Monkeys Migration Finished Successfully — All Hail the Code Monk  [rcc-ir, docs, runtime]
2025-08-12  0f093015  Calling convention may be stable, may be not  [rcc-ir, (root), docs]
2025-08-12  54368973  GEP  [rcc-ir, rcc-driver]
2025-08-12  e6491dc2  Binary  [rcc-ir]
2025-08-12  310363f6  Unary  [rcc-ir]
2025-08-12  52972f12  Pointer arithmetic docs  [docs]
2025-08-12  4e95ea09  Branches  [rcc-ir]
2025-08-12  52fa3758  Connecting...  [rcc-ir, rcc-codegen]
2025-08-12  4802e08e  CONNECTED! BACKEND V2 IS ALIVE  [rcc-ir, c-test, runtime]
2025-08-13  977a7f69  Long and exur... cxroo... excrutianable debug  [c-test, rcc-ir, runtime]
2025-08-13  45cfc6af  Make debugger better  [rvm, runtime, docs]
2025-08-13  cbe30c34  Fix issues  [runtime, rvm, rcc-ir]
2025-08-13  997ce6c3  Improvements  [rcc-ir, rvm, c-test]
2025-08-13  397ae013  Debugger improvements  [rvm]
2025-08-13  7138328b  Refactoring  [rcc-ir, rcc-backend, rcc-frontend]
2025-08-13  2be98ab9  Catastrophe is something related to cats  [rcc-frontend, rcc-backend, (root)]
2025-08-14  463a90e2  HUGE progress with pointers.  [rcc-backend, rcc-frontend, runtime]
2025-08-14  78eaeb03  Struff  [rcc-backend, c-test, runtime]
2025-08-14  c394f707  Refactor  [rcc-backend, c-test, runtime]
2025-08-14  0397a24a  things  [rcc-backend, runtime]
2025-08-14  e35ccc7a  Fix for alloca rematerializing  [runtime, rcc-backend, c-test]
2025-08-14  865b871a  Improvements in test runner and bugfixes  [c-test, docs, rcc-backend]
2025-08-14  5a086ca6  Fix issues  [rcc-backend, runtime, c-test]
2025-08-14  92daba21  Savepoint  [c-test, rcc-backend, runtime]
2025-08-14  c10cab82  Improvements  [rcc-backend, c-test, runtime]
2025-08-14  aba30722  Savepoint  [rcc-backend, runtime, c-test]
2025-08-14  2d325b63  Fixes  [rcc-backend, runtime]
2025-08-14  4049b70f  Fix shit  [rcc-backend, c-test, rcc-frontend]
2025-08-14  ffbfb47d  Array initializers  [rcc-frontend, c-test, rcc-backend]
2025-08-14  346ec78b  It works. Finally.  [c-test, runtime, rcc-backend]
2025-08-14  40209806  Update pointer arithmetic doc  [c-test, docs, rcc-driver]
2025-08-14  d160a129  Add unary increments and decrements  [rcc-frontend, c-test, (root)]
2025-08-15  88984478  Proper type system phase 2  [rcc-frontend, c-test, docs]
2025-08-15  b5339223  Improvements  [rcc-frontend, (root), c-test]
2025-08-15  dc9c6861  Improving structs  [c-test, rcc-frontend, docs]
2025-08-15  3acbd71e  Refactoring and structs  [rcc-frontend, c-test, docs]
2025-08-15  ca03744a  Add spill tracing  [c-test, runtime, rcc-backend]
2025-08-15  a71ac6c5  Add proper null pointer  [c-test, rcc-frontend, runtime]
2025-08-15  374186b5  More fixes  [c-test, rcc-frontend, runtime]
2025-08-15  c20b58b6  Improvements  [rcc-backend, c-test, runtime]
2025-08-15  5c6e7195  Add support of debug info to compiler and debugger  [(root), rvm, runtime]
2025-08-15  abe92c49  What a beautiful day  [c-test, runtime, rcc-backend]
2025-08-15  8919faaf  Fix  [rcc-frontend, rcc-backend, rvm]
2025-08-15  8ef7eae5  Savepoint  [c-test, rcc-frontend, runtime]
2025-08-15  3c96b00e  Fixes  [rcc-backend, c-test]
2025-08-15  df1a358e  *cries in Assembly*  [c-test, runtime, rcc-backend]
2025-08-16  5ef5df44  Add rct  [rcc-test, c-test, (root)]
2025-08-16  ef7ac601  Cleanup test structure  [c-test, rcc-test, runtime]
2025-08-16  d6497d4d  test runner improvements  [rcc-test, (root), runtime]
2025-08-16  ae655af1  Improve tui runner  [rcc-test, runtime]
2025-08-16  cbe41c80  Improvements  [rcc-test]
2025-08-16  eeeafc52  Fixes  [rcc-test]
2025-08-16  564f21e5  Improve runner  [rcc-test]
2025-08-16  cbf271f3  Improve test runner  [rvm, rcc-test, (root)]
2025-08-16  d7a46e02  c code highlighting in test runner  [rcc-frontend, rcc-test, (root)]
2025-08-16  2f9cfb52  Improve tests  [c-test, rcc-test, runtime]
2025-08-16  96cdc844  Improve runner  [rcc-test, runtime]
2025-08-16  8f1249c3  Test fzf  [rcc-test]
2025-08-16  23582a1a  Wraparound  [rcc-test]
2025-08-16  0d7381d7  More improvements  [rcc-test, c-test]
2025-08-16  fcc3cf2a  Integrate vim for editing tests  [rcc-test, c-test]
2025-08-16  1d7f0631  Tests reloading  [rcc-test, c-test]
2025-08-16  22cba517  Tests cleanup  [c-test, rcc-frontend, rcc-test]
2025-08-16  ce7d2bec  Clippy fix  [rcc-test, rvm, rcc-backend]
2025-08-17  68414183  Savepoint  [c-test, runtime, rcc-preprocessor]
2025-08-17  0dc2fb07  Improvements  [rcc-test, c-test, runtime]
2025-08-17  cdbb3ad9  Savepoint  [c-test, rcc-frontend, runtime]
2025-08-17  7874be96  Things  [c-test, runtime, rcc-test]
2025-08-17  f83bc7d9  A LOT of stuff  [c-test, runtime, rcc-backend]
2025-08-17  4c1a632e  Here and there  [c-test, rcc-frontend, runtime]
2025-08-17  b276413d  Things  [c-test, rcc-frontend, runtime]
2025-08-17  ad0c4eac  Thingies  [c-test, rcc-preprocessor, docs]
2025-08-17  6b8ac7ff  More visual demos  [c-test, docs, rcc-frontend]
2025-08-17  7d65e7b9  Experiments  [c-test, rcc-frontend, docs]
2025-08-17  d049826d  The Refactoring  [c-test, rcc-frontend, runtime]
2025-08-17  83ca0f93  Compound literals core  [c-test, rcc-frontend, runtime]
2025-08-17  49290527  Parsing designated initializers  [rcc-frontend, c-test, runtime]
2025-08-18  86d9e9c0  demos  [c-test, runtime, docs]
2025-08-18  ed716880  Things  [c-test, rcc-preprocessor, rcc-test]
2025-08-18  1e3e0268  typedef tests pass  [rcc-frontend, (root), runtime]
2025-08-18  35008bf8  Savepoint  [c-test, runtime]
2025-08-18  99285471  clippy fix  [rcc-frontend, rcc-backend, rcc-preprocessor]
2025-08-18  3108f927  Warnings as errors  [rcc-backend, rvm, rcc-frontend]
2025-08-18  9e1a9e41  Skipping tests  [c-test, rcc-test, runtime]
2025-08-18  4c22fabb  Skipped tests  [rcc-test, c-test, runtime]
2025-08-18  04a1879a  Skipped tests  [rcc-backend]
2025-08-18  667d7f75  refuck  [rcc-backend]
2025-08-18  a060fcfd  More things  [rcc-backend, rcc-frontend, runtime]
2025-08-18  ab4caf7d  More fixes  [c-test, rcc-frontend, rcc-backend]
2025-08-18  f1ea05ec  Savepoint  [c-test, (root), rcc-backend]
2025-08-18  cd980d4a  Improvements in test tui  [c-test, rcc-test, rcc-frontend]
2025-08-18  d2302997  Tree nav  [c-test, rcc-test, runtime]
2025-08-18  e21a2925  Fixes  [c-test, runtime, rcc-frontend]
2025-08-20  0e80122a  Skip qfixed tests  [c-test, runtime]
2025-08-20  d21c222a  Fix struct issues  [rcc-frontend, runtime]
2025-08-20  d56ec50f  Fixes  [c-test]
2025-08-20  7e70bd15  Better  [rcc-backend, runtime, rcc-frontend]
2025-08-20  60cb159f  Much wow  [rcc-frontend, docs, rcc-backend]
2025-08-20  f9bd75f1  Fixes  [c-test, rcc-backend, runtime]
2025-08-20  38d606f0  Mosst of the tests fixed  [c-test, runtime]
2025-08-20  90c82950  Unicorns  [(root), runtime]
2025-08-20  51438b23  Fixes  [c-test, rcc-frontend, rvm]
2025-08-20  f8ee7599  Improvements  [runtime, rcc-backend, c-test]
2025-08-20  7143c2bb  Test runner improvements  [rcc-test, c-test]
2025-08-20  c6bc2f4e  MMIO keys  [c-test, runtime, rvm]
2025-08-20  e0b514c8  Interactive tetris  [c-test, runtime]
2025-08-20  c56bddba  display mode 3  [runtime, rvm, c-test]
2025-08-20  8d6f600e  Tetris  [runtime, c-test, rcc-test]
2025-08-20  e56a36dd  Improvements  [runtime, c-test]
2025-08-20  39cda55d  Things  [runtime, c-test]
2025-08-20  639e17b4  Things  [c-test, runtime, rvm]
2025-08-20  75afea13  string.h  [c-test, runtime, rcc-backend]
2025-08-20  0b3bcfa5  string.h  [runtime, c-test]
2025-08-20  f6e97c73  Refactor VM  [rvm, runtime, c-test]
2025-08-20  865e363e  MMIO storage  [c-test, runtime, rvm]
2025-08-20  6934f7fd  Good changes  [rvm, (root)]
2025-08-21  ef896273  Thingies  [runtime, c-test, (root)]
2025-08-21  3b2544e8  First working malloc  [c-test, runtime, rcc-backend]
2025-08-21  2ee71785  moloc  [runtime, rcc-backend, rcc-test]
2025-08-21  39dc0709  Pazaak  [c-test, runtime, (root)]
2025-08-21  1bcdfd97  Extending macro expander  [src, (root)]
2025-08-21  0a34c0e4  Features  [src]
2025-08-21  25ac669f  Labels  [src]
2025-08-21  1e029dd9  betta  [src]
2025-08-21  4870fd99  aksjaldj  [src]
2025-08-22  2a862906  TextMate grammar  [runtime, BrainfuckMacro.tmbundle, (root)]
2025-08-22  c720eea8  Bfm in RCT  [c-test, rcc-test, runtime]
2025-08-22  e96c05f2  puts  [runtime, rcc-test, c-test]
2025-08-22  ac5205ef  macro  [runtime, c-test, src]
2025-08-22  1c6d6ed5  pragmas and includes  [runtime, c-test, src]
2025-08-23  f6d77767  More  [runtime, (root), c-test]
2025-08-23  21f9e576  More macroasm shenanigans  [runtime, c-test]
2025-08-23  894d7405  Things  [runtime, c-test]
2025-08-23  f85e6ddc  More fancy stuff  [runtime, src, c-test]
2025-08-23  99cb4845  Fix {label}  [runtime, src]
2025-08-23  1f66761c  Meow  [runtime, c-test]
2025-08-24  8ab842ed  bababa  [runtime, c-test, rvm]
2025-08-25  d99db88e  Things  [runtime, src, c-test]
2025-08-25  b14364b9  Moo  [runtime, vscode-bfmacro, (root)]
2025-08-26  fa360277  More things  [runtime, c-test, rvm]
2025-08-26  3053c724  Image read.  [runtime, (root), c-test]
2025-08-26  d9f5fa81  moo  [runtime, c-test]
2025-08-26  977ab098  Upgrade bf rvm  [runtime, c-test, src]
2025-08-26  bab560ae  Moo  [(root), src]
2025-08-26  501285a7  Fixes  [(root)]
2025-08-26  d1696ca1  Improvements  [src]
2025-08-26  44156ab5  Things  [src, runtime]
2025-08-26  4a900b68  About section  [src]
2025-08-26  8fac3b14  More  [src]
2025-08-26  3562c379  Things  [src, (root)]
2025-08-27  50b9ff27  Tutorials  [(root), src, public]
2025-08-27  98db9b7d  Better  [src]
2025-08-27  2f2d433c  Docs tutorials and shit  [src]
2025-08-27  21280b04  Layout fixes  [src]
2025-08-27  50f6f584  More examples  [src]
2025-08-27  03a42f94  Learning notice  [src]
2025-08-27  919044d7  Things  [src]
2025-08-27  1cf92d12  Electron  [build-resources, (root), electron]
2025-08-27  b9075561  Electron build works  [(root), src, electron]
2025-08-27  4d3f0461  Manage editor focus  [build-resources, src, (root)]
2025-08-27  d0c9074d  Input  [src]
2025-08-27  9c439ef5  Input  [src]
2025-08-27  b69a3894  Input  [src]
2025-08-27  dd2b1162  input  [src, public]
2025-08-27  90a57d9d  Input  [public, src]
2025-08-27  bee18068  Fix turbo 1  [src]
2025-08-27  d19174a1  Fix turbo mode  [src]
2025-08-27  8662db8e  Better  [src]
2025-08-27  bfed3c50  Input in turbo mode  [src]
2025-08-27  7e91190e  Properly fix input  [src]
2025-08-27  831a8173  Fixes of the tutorials  [src]
2025-08-27  301cc7d0  Refactor learning content  [src]
2025-08-27  4a42be31  More cleaning up  [src]
2025-08-27  52d4ec9b  Fix readme  [(root)]
2025-08-29  890f2cd9  Fix in-ide assembler  [runtime, src, c-test]
````

</details>

<details>
<summary>Braintease · 2026-08 · 33 commits</summary>

````text
2026-08-17  6b376e13  More tests and C doom progress  [c-test, runtime, scripts]
2026-08-17  e634c5ac  Fix C compiler  [rcc-frontend, runtime, rcc-backend]
2026-08-17  0fe1dd54  Fix C compiler harder  [rcc-frontend, runtime, c-test]
2026-08-17  15e5a328  Fix C compiler even harder  [c-test, runtime, rcc-frontend]
2026-08-17  50d32c7e  Q16.16 green  [c-test, rcc-frontend, runtime]
2026-08-17  7e1729c3  Switch, variadics, stdarg.h  [rcc-frontend, c-test, rcc-backend]
2026-08-17  79de5b60  Even more compiler fixes and thingies  [c-test, rcc-frontend, runtime]
2026-08-17  7f2db069  Better preprocessor, labels, goto  [c-test, rcc-frontend, runtime]
2026-08-17  6b3352d2  32-bit long  [rcc-frontend, rcc-backend, runtime]
2026-08-17  82cc7f73  Update standalone and hosted libs  [runtime, c-test, rcc-frontend]
2026-08-17  e0b4567e  A bunch of simple features here and there like oct literals  [rcc-frontend, runtime, c-test]
2026-08-17  3d30f004  Long long. Basically, veeeery long hahahha  [c-test, runtime, rcc-frontend]
2026-08-17  9e00ebfb  Floats  [rcc-frontend, runtime, rcc-backend]
2026-08-17  5d1e545a  Multibank programs  [runtime, src, rcc-backend]
2026-08-18  bcf336ee  Fucking FLOAT  [runtime, rcc-backend, c-test]
2026-08-18  32eecb27  Fix a bunch of idiotic shit with register spilling  [c-test, runtime, rcc-backend]
2026-08-18  5d6fbd41  Examples runner  [c-test, scripts]
2026-08-18  aca27800  Fixes  [c-test, runtime, rcc-backend]
2026-08-18  2e9990f0  Fix type resolution on long typedefs  [runtime, c-test, rcc-frontend]
2026-08-18  2a43c408  Fix block-scope tagged struct defined together with a variable  [runtime, rcc-frontend, c-test]
2026-08-18  ecae3314  c-testsuite ~75%  [c-test, rcc-frontend, runtime]
2026-08-18  0d9591c3  Update test suite and add long jumps to bfm implementation  [c-test, docs, src]
2026-08-18  e1443bf1  Tiny refactor  [src]
2026-08-18  4515a278  Scanf  [c-test, runtime, .cursor]
2026-08-18  0dd93c88  Float printf scanf  [runtime, c-test]
2026-08-19  070310b3  LOADC AND STORC  [runtime, src, rvm]
2026-08-19  e5ec161e  ros fat16 driver  [c-test, runtime, rcc-frontend]
2026-08-19  b441324c  RVM performance fix  [rvm]
2026-08-19  7c80ff61  Interrupts. Docs update  [docs, rvm, runtime]
2026-08-19  3bd55263  Ripple OS successful boot  [c-test, rvm, src]
2026-08-19  c7852cc1  RXE execution  [c-test, runtime, disks]
2026-08-19  34ae4be0  Syscalls instead of direct mmio  [runtime, c-test, disks]
2026-08-19  8057c1bc  Pretty mimimi boot telemetry ^_^  [disks, rvm]
````

</details>

<details>
<summary>Braintease · 2026-10 · 72 commits</summary>

````text
2026-10-12  231c4960  Much more compiler fixes  [c-test, rcc-frontend, rcc-backend]
2026-10-12  ea28cb9e  VM Host fixes, RGB565_EXT, automated visual testing infra  [rvm, c-test, runtime]
2026-10-12  74424130  Doom boots into E1M1  [ports, rcc-frontend, c-test]
2026-10-12  b3eca016  Compiler optimizations  [rcc-frontend, rcc-backend, runtime]
2026-10-12  79a29db6  More optimizations  [ports, rcc-backend, c-test]
2026-10-12  a3d00468  Compiler and VM execution optimizations  [runtime, rvm, rcc-backend]
2026-10-12  60420454  Cleanup  [ports, c-test, runtime]
2026-10-12  4ad26c63  Brainfuck VM host  [src, rbf, rvm]
2026-10-12  dcb4ce4b  Brainfuck host improvements; Brainfuck CPU cross-bank code support  [rbf, src, rvm]
2026-10-12  fef436ea  Optimized brainfuck interpreter even further  [src, rbf]
2026-10-12  2ba8a428  RGB565 work in Brainfuck host  [rbf, scripts, rvm]
2026-10-13  3304090e  More compiler optimizations to run C graphic demos in non-glacier times  [rcc-backend, c-test, src]
2026-10-13  4badf5d7  Even more optimizations  [rcc-backend, src, c-test]
2026-10-13  acef0f82  Tiny upd  [src, rbf, scripts]
2026-10-13  2d8cfc34  One more upd, perf shenanigans  [src]
2026-10-13  fddb3f75  Even more perf  [rcc-backend, c-test, src]
2026-10-13  33b1b07b  Squeezing more and more perf  [c-test, rcc-backend, src]
2026-10-13  45fc69a9  And more perf  [src, c-test, rbf]
2026-10-13  ef558e0f  Here goes one more optimization  [rcc-backend, c-test, src]
2026-10-13  c002f366  Make Doom theoretically runnable in Brainfuck host  [src, ports, scripts]
2026-10-13  9a70a0a7  Optimizations aimed at large codebase like Doom  [src, ports, c-test]
2026-10-13  32159939  Even more perf to reach Doom banner output  [rbf, rcc-backend, src]
2026-10-13  30068037  Optimize interpreter for marker traversal  [src, ports, rbf]
2026-10-13  c7d6f0ad  Optimize WAD reading  [ports, rbf]
2026-10-13  e85f92b7  More perf  [ports]
2026-10-13  122a0881  One more perf improvement. Probably. Hard to say at 6am.  [src, rbf, ports]
2026-10-13  9d091248  1235  [rcc-backend, src, c-test]
2026-10-13  a4f81540  Repacking and unrolling WAD  [ports, c-test, rcc-frontend]
2026-10-13  d187f758  More repacking  [ports]
2026-10-13  708d2900  Even more repacking  [ports]
2026-10-13  fbc6a67f  More and more perf  [ports, rcc-backend, c-test]
2026-10-13  2a7187fd  Lite telemetry  [rbf, ports, scripts]
2026-10-13  b53e4d02  Checkpoints  [ports, rbf, rvm]
2026-10-14  cdc3310b  More optimizations, half and quarter resolution  [ports, src, (root)]
2026-10-14  d5c4f574  Add doom demo e1m1 state  [ports]
2026-10-14  83835703  Extract ir to a separate crate  [rcc-backend, rcc-ir, rcc-frontend]
2026-10-14  ed9958cb  RFL  [rfl, (root)]
2026-10-14  57329d82  More RFL  [rfl]
2026-10-14  da57aed4  RFL modules and C interop  [rfl, (root)]
2026-10-15  88889556  RFL milestone 4  [rfl]
2026-10-15  c451cf70  RFL brainfuck works  [rfl]
2026-10-15  57224201  RFL LSP  [rfl, (root)]
2026-10-15  1298ffd9  4am fixes because why not, sleep is for people who write javascript  [rfl]
2026-10-15  a812758b  RVM JIT  [rvm, rfl, (root)]
2026-10-15  b87717dd  Compiler field access fix  [rfl, rvm]
2026-10-15  a71b0389  Fix more rfl  [rfl, ports]
2026-10-15  c563c4be  Cleanup RFL  [rfl]
2026-10-15  0cc8f7b8  Proper RFL perf pass  [rfl]
2026-10-15  95ac58b2  JIT rvm so Doom does not have slowdowns anymore  [rvm, rfl, ports]
2026-10-15  822f77c8  Optimize softmath  [rfl, runtime, c-test]
2026-10-15  3e562f87  RBF JIT  [src, rbf, (root)]
2026-10-15  6a4e5e88  More BF JIT  [rbf, src]
2026-10-15  ae95d8a6  Native RFL target  [rfl, rcc-native, rcc-ir]
2026-10-15  e1df484b  Doom compiles to native with rcc  [ports, rcc-native, rcc-native-runtime]
2026-10-15  5ded1652  Make native autodetect visual mode  [rcc-native-runtime, ports, rcc-driver]
2026-10-16  04c808b4  Networking PoC  [rvm, scripts, c-test]
2026-10-16  7b3ca8e8  DNS  [rfl, runtime, c-test]
2026-10-16  a273257b  Rework IRQ and stack handling  [docs, rvm, runtime]
2026-10-16  ec768aa7  Harden networking  [runtime, rfl, c-test]
2026-10-16  0c7a90a0  Fuzix port  [ports, runtime, c-test]
2026-10-16  0f6cf5c6  Fuzix is usable  [ports, runtime, c-test]
2026-10-16  3b46ec15  Traits in rfl. More apps in fuzix  [ports, rfl, src]
2026-10-16  0e4ecf16  Associated types; more fuzix userland; Unified keyboard/mouse events; deprecate mmio 10-15  [ports, rfl, rvm]
2026-10-16  a19fa39c  Many hilarious things happened  [ports, rvm, runtime]
2026-10-16  518229eb  DMA, MMU; More Fuzix; Path towards true async in RFL  [ports, rfl, rvm]
2026-10-17  b94ea2a8  Fuse-X text mode; Graphics in Fuzix; async/await in RFL  [ports, c-test, rfl]
2026-10-17  9215727e  Graphics in fuse-x; NanoWM; ROACHES  [ports, rfl, fuse-x]
2026-10-19  8946e6d1  I don't know even where to start ahahah. So many many things happened since the last commit. Everywhere. The doc is somewhere in the repo.  [ports, rfl, rcc-portable]
2026-10-19  90c2eb97  A bunch of games; custom scheduling; kernel rename to Riplix  [ports, fuse-x, docs]
2026-10-21  f1a55c3b  Working SSH on x64; SDL 1.2 port; LVGL -> Graphite for FuseDE  [ports, rcc-portable, tools]
2026-10-22  c8852c00  Graphics on x64; Graphite and FuseDE progress  [ports, tools, research]
2026-10-22  b4b1c7db  Bring up graphics desktop to x64 (slow)  [tools, ports, rcc-native]
````

</details>

<details>
<summary>Riplix · 2026-10 · 881 commits</summary>

````text
2026-10-22  + ac344ceb  Import Riplix sources from Braintease b4b1c7db512f
2026-10-22  + 9a1f9fd2  Establish native-only Riplix architecture and independent project checks
2026-10-22  + 7fea64b6  Boot independent native kernel and protected ELF64 init
2026-10-22  + 6ecd4a89  Preempt native userspace with owned CPU contexts
2026-10-22  + 061bb0ca  Add native descriptors and RAM file services
2026-10-22  + f40d42f3  Define shared native filesystem port interfaces and handoff
2026-10-22  + 384bf5a9  Evaluate pinned lwext4 through native read-only storage seam
2026-10-22  + 6b16453c  Launch native ELF children by path and wait with owned contexts
2026-10-22  + b76c93a3  Connect native processes with pipes and owned I/O waits
2026-10-22  + 0da64c4b  Probe lwext4 durability with explicit flush and modeled crashes
2026-10-22  + ca43d8c8  Add canonical console input and the first native command runner
2026-10-22  + b2922ede  fs: retire failed journal sessions and test log reuse
2026-10-22  + 18d5350e  Choose the existing Bourne shell as the native port target
2026-10-22  + 9996bd11  fs: validate escaped and revoked journal records across overlap and wrap
2026-10-22  + c219732e  Add transactional native process heaps and the first libc byte services
2026-10-22  + e98dc863  Add private fork and transactional execve with native environments
2026-10-22  + cd570284  Add native libc allocation and non-local parser recovery
2026-10-22  + f393979f  Finish shared native process and file SDK foundation for dash
2026-10-22  + 8b98f519  fs: add opt-in writable lwext4 node operations
2026-10-22  + 347381eb  Port native dash with script, pipeline and console acceptance
2026-10-22  + 72a759a3  Start current native system by default in the daily launcher
2026-10-22  + b94e5baf  Add native signal delivery and interruptible process waits
2026-10-22  + 51372ecd  fs: harden native lwext4 under fragmentation and heap pressure
2026-10-23  + ad464ef2  Add foreground terminal ownership and dash job control
2026-10-23  + 3a9fe9f7  fs: reclaim native lwext4 cache for metadata allocations
2026-10-23  + 6e6f9b74  Port native sbase utilities with shared C stream support
2026-10-23  + 6c611fa4  Merge tested lwext4 handoff for read-only native integration
2026-10-23  + a618f3dc  Integrate read-only ext4 mounts into the native kernel
2026-10-23  + 942fb0a4  Reserve native lwext4 transaction heap before mutation
2026-10-23  + 14fc526a  Add native realtime and monotonic clocks with UTC date support
2026-10-23  + bf2529ba  Expose native file metadata and restore useful long listings
2026-10-23  + b514dd19  Modernize RFL with Cranelift and native platform integration
2026-10-23  + 21e82581  Admit lwext4 block and journal resources before persistence
2026-10-23  ~ 6491f9b6  Consolidate ext4 v2 metadata in checked inode helpers
2026-10-23  + 38818952  Consolidate ext4 v2 metadata in checked inode helpers
2026-10-23  + 5242901b  Adopt kernel v2 metadata and authoritative inode helpers
2026-10-23  + 3752d862  Capture actual UART bytes for native shell acceptance
2026-10-23  + 7ad6d730  Prepare mount clocks and live descriptor metadata for writable storage
2026-10-23  + 393d53bd  Journal inode timestamps using the kernel mount clock contract
2026-10-23  + c1a9b752  Integrate John's writable ext4 handoff and native build gates
2026-10-23  + 61693fd2  Extract native AX211 firmware preparation and DMA ownership
2026-10-23  + b6293ae0  Record merged ext4 host recovery and native KVM acceptance
2026-10-23  + 4e6bac4d  Port native AX211 firmware initialization protocol
2026-10-23  + 6428d3a7  Wire RFL clock queries to the native Riplix SDK
2026-10-23  + 043721db  Reconcile native delivery documentation and networking priorities
2026-10-23  ~ 771ed413  Add host mail client for project agents
2026-10-23  + 438e5f25  Add host mail client for project agents
2026-10-23  + 22a27907  Specify the first native networking port and integration gates
2026-10-23  + 1c1a0bab  Integrate durable native ext4 volume and writable SDK
2026-10-23  + d1ae9c88  Reconcile delivery documentation with committed native storage
2026-10-23  ~ e9dfddcf  Preserve final orphan cleanup errors for close reporting
2026-10-23  + f33b9da8  Preserve final orphan cleanup errors for close reporting
2026-10-23  ~ c2c802c3  Port AX211 bootstrap stop and retain DMA until quiescence
2026-10-23  + 8a3e0c54  Port AX211 bootstrap stop and retain DMA until quiescence
2026-10-23  + 709e0a7a  Keep IRQs enabled during native storage syscalls
2026-10-23  + ac7cada0  Document remote build hosts, storage hygiene and HP reservations
2026-10-23  ~ a4ae6f5c  Record verified user-scoped Mac mini build environment
2026-10-23  + 4607db97  Record verified user-scoped Mac mini build environment
2026-10-23  + 0f84763b  Port a pinned native lwIP core with wire and failure fixtures
2026-10-23  + 3589c96a  Update remote build guide with verified mini readiness
2026-10-23  + 1c56fa11  Choose validation by changed behavior and reuse source-bound evidence
2026-10-23  + 630780fe  Merge commit '709e0a7acd71a23b1b64fd0c30b69dc9e8fe0c4d' into codex/elizabeth-validation-policy
2026-10-23  + 0b839301  Reject short IPv4 ingress before raw-core header reads
2026-10-23  ~ 0dbb0b3a  Add cooperative remote build supervisor and durable reservations
2026-10-23  + b62bba9f  Add cooperative remote build supervisor and durable reservations
2026-10-23  + ae599f1b  Document native close-error test seam and pending acceptance
2026-10-23  + f905cddd  Preserve crew coordination guides and immutable mail snapshot
2026-10-23  ~ 970e0d24  Recover pinned AX211 firmware and measure real staging demand
2026-10-23  + 4722c54a  Recover pinned AX211 firmware and measure real staging demand
2026-10-23  + 951d8b11  Record real-host remote supervisor acceptance and deployment boundary
2026-10-23  + 0e335177  Add serialized native work, deadlines and owner drain
2026-10-23  + add9cb79  Prepare independent native close-error probe and UART session helper
2026-10-23  + 0481c4d0  Record focused native work deadline and lifetime acceptance
2026-10-23  + fed2ed7c  Record canonical remote build helper deployment and operations
2026-10-23  + 7315edf9  Record verified production build domains and reopen admissions
2026-10-23  + 66bda88a  Record supervised Linux work-core sanitizer acceptance
2026-10-23  + a89303b9  Record supervised Linux work-core sanitizer acceptance
2026-10-23  + 6e4a1e27  net: record clean Linux sanitizer validation and accepted reuse direction
2026-10-23  + 36e235c3  Assess the minimal AX211 provider and ownership delta
2026-10-23  + 29236fa4  Assess the minimal AX211 provider and ownership delta
2026-10-23  + 3bf1c3ce  Merge commit '66bda88' into codex/frank-native-networking
2026-10-23  + 9bda44d0  Grow device DMA ownership metadata and retire claim BAR views
2026-10-23  + ab98b379  Grow device DMA ownership metadata and retire claim BAR views
2026-10-23  + 569cb059  net: add connected TCP ownership, deferred readiness and cancellation
2026-10-23  + 3332463e  Clear a DMA descriptor before releasing its containing payload
2026-10-23  + 775b327a  Clear a DMA descriptor before releasing its containing payload
2026-10-23  + 7f8696af  net: retain Linux socket ownership sanitizer acceptance
2026-10-23  + 470d4213  docs(kernel): record Linux device provider ownership acceptance
2026-10-23  + a970e63c  docs(kernel): record Linux device provider ownership acceptance
2026-10-23  + dc26dd55  Make routine validation self-service and coordinate actual contention
2026-10-23  + 167beb0f  feat(kernel): attach stream endpoints to native file ownership
2026-10-23  + 8c2ff917  Exercise native final-close credit denial with a dedicated test profile
2026-10-23  + 6601dc8e  docs(kernel): record Linux file endpoint acceptance
2026-10-23  + 2130d6ba  Attach retained AX211 radio to native DMA and deferred work
2026-10-23  + ec9c1758  Handle valid short writes during native close fixture setup
2026-10-23  + 1f4c1a70  Record source-bound Linux attachment ownership acceptance
2026-10-23  + 725160d4  Merge commit '7f8696a' into codex/steve-native-socket-waits
2026-10-23  + 7286a709  net: bridge ordinary endpoint IO to deferred TCP work
2026-10-23  + e94b5f88  net: retain Linux owned-buffer bridge sanitizer evidence
2026-10-23  + 60b68eea  Record source-matched native close-error and recovery acceptance
2026-10-23  + 94f3fd69  Merge commit 'e94b5f8' into codex/steve-native-socket-waits
2026-10-23  + 3433f419  Merge commit 'e94b5f8' into codex/bill-wifi-network-service
2026-10-23  + 385b3c40  test(kernel): connect lwIP bridge to native ring3 socket waits
2026-10-23  + eb5e19e5  net: retry routed TCP output on restored driver credit
2026-10-23  + 8e474ac7  fix(build): supply native socket fixture include paths
2026-10-23  + 65ce66b7  net: retain Linux restored-credit retry evidence
2026-10-23  + 721803e6  Merge commit '65ce66b' into codex/bill-wifi-network-service
2026-10-23  + e07ad879  Merge commit '6601dc8e33618122d703bba7a467cecf52145ca1' into codex/frank-native-virtio-net
2026-10-23  + 080154e7  docs(kernel): retain first native TCP wait and cleanup acceptance
2026-10-23  + 67f22339  fix(net): restrict native raw core to explicit stack work owners
2026-10-23  + 44a05396  docs(net): record native socket waits and stack owner acceptance
2026-10-23  + 12a3a657  Extract typed modern virtio PCI transport without changing block policy
2026-10-23  + 9bad842a  Merge close-error regression with committed kernel service candidate
2026-10-23  + 65ae432a  Connect retained radio service to lwIP carrier and credit recovery
2026-10-23  + bfd6635d  Merge committed socket candidate with close and work profiles
2026-10-23  + ea93652a  Reject down before an attachment lifetime is admitted
2026-10-23  + 17ff9dbe  Record corrected radio service Linux acceptance and integration gates
2026-10-23  + 865a6bac  Add native virtio-net byte-frame DMA and deferred lwIP binding
2026-10-23  + 29394d56  Retain Steve source review of corrected radio service candidate
2026-10-23  + 57c01363  Record exact-source Linux NIC and shared transport sanitizer evidence
2026-10-23  ~ 59ba7765  Record scoped Bill review of committed virtio NIC lifecycle
2026-10-23  + 17ee6fb4  Bind native network hooks to accounted memory, entropy and Work authority
2026-10-23  + ca1e82fb  Preserve fixed-width upstream cipher constants under Clang 21 diagnostics
2026-10-23  + 069ba956  Record production-provider KVM and combined close-recovery acceptance
2026-10-23  + 9d4ef035  Consume committed production network providers for native virtio TCP integration
2026-10-23  + 5b808acf  Connect real virtio NIC to native process TCP acceptance
2026-10-23  + dc1ddd73  Admit the registered shutdown owner in NIC after-batch observation
2026-10-23  + 7569d59f  Record real virtio TCP native-process acceptance
2026-10-23  + 72c3bcc8  Record Frank review of native NIC constructor and teardown ownership
2026-10-23  + 90448389  Merge commit '069ba9563c3e8e1d19fb0a0558711024bd190e21' into codex/bill-wifi-fixed-profile
2026-10-23  + a72b5b6d  Specify native TCP client syscall and address contract
2026-10-23  + 93aad220  Document source-bound first native HP trial readiness
2026-10-23  + 650f4f34  Record Steve confirmation of initial HP readonly storage scope
2026-10-23  + e6365e0e  Consume committed public TCP SDK contract for client work
2026-10-23  + 46b1695e  Implement fixed native Wi-Fi source profile over production providers
2026-10-23  + 961f2c4c  Specify caller-owned deferred active-connect bridge contract
2026-10-23  + 358c6e7e  Specify caller-owned deferred active-connect bridge contract
2026-10-23  + 8ff22901  Expose storage disposition and prepare focused HP local image smoke
2026-10-23  + 9e4206bd  Borrow typed endpoint context through existing descriptor authority
2026-10-23  + 56330ba8  Implement deferred active TCP ownership, cancellation and endpoint adoption
2026-10-23  + 121aae5f  Implement deferred active TCP ownership, cancellation and endpoint adoption
2026-10-23  + 75fa0041  Record exact-source Linux fixed-profile provider validation
2026-10-23  + cbb5b415  Record authorized C16 retirement and native ext4 volume provisioning
2026-10-23  + fcaeb896  Show native EFI and platform bring-up stages on the local console
2026-10-23  + 7a691fe2  Add ordinary SDK TCP request-response client with explicit half-close
2026-10-23  + fc5440b4  Add ordinary SDK TCP request-response client with explicit half-close
2026-10-23  + b19d18cf  Record identified readonly HP local image and focused KVM acceptance
2026-10-23  + 10c443e2  Wire public native TCP requests through saved waits and normal QEMU boot
2026-10-23  + 3e56b07b  Retain byte-exact readonly local boot UART evidence
2026-10-23  + e1136d66  Record exact-source Linux active connector and SDK client evidence
2026-10-23  + df3d9c5c  Drain the bidirectional UART in public TCP acceptance
2026-10-23  + 3a435d46  Admit network requests only after leaving the syscall context
2026-10-23  ~ a52f45f8  Support first native EFI candidate with existing Ubuntu recovery
2026-10-23  + 3a73e8d6  Support first native EFI candidate with existing Ubuntu recovery
2026-10-23  + 02fb8482  Compose reviewed radio service and fixed-profile sources with native kernel
2026-10-23  + 2635429a  Carry saved-dispatcher TCP admission correction into HP candidate
2026-10-23  + 75e82293  Link reviewed initial native staging route from HP runbook
2026-10-23  + 68b638f0  Size network pools for TLSF alignment and search-bin rounding
2026-10-23  + ef024558  Carry tested network pool search-bound fix into HP composition
2026-10-23  + 18cf3100  Port retained Telnet line-shell consumer with owned blocking pumps
2026-10-23  ~ 2ae539e8  Port retained Telnet line-shell consumer with owned blocking pumps
2026-10-23  + 0362e379  Accept real host EOF or reset after descriptor admission refusal
2026-10-23  + 69adb44a  Add owned native ICMP echo probes over pinned lwIP raw core
2026-10-23  + 74b73b22  Wait for the real dash session before public TCP commands
2026-10-23  + 321b59f1  Record exact-source Linux ICMP sanitizer acceptance
2026-10-23  + c422f054  Retain verified ICMP sanitizer command and preparation logs
2026-10-23  + 11cfeccf  Separate persistent RAM files from shell and network reclamation
2026-10-23  + 35e3ea80  Carry public TCP harness and namespace ownership corrections into HP candidate
2026-10-23  ~ cb822f9a  Specify passive TCP and checked ICMP echo public contracts
2026-10-23  + e7bc0929  Specify passive TCP and checked ICMP echo public contracts
2026-10-23  ~ 716a2549  Specify passive TCP and checked ICMP echo public contracts
2026-10-23  + 7b7cfb49  Compose John's reviewed visible native boot diagnostics and first-HP readiness
2026-10-23  + 1de5d08d  Fix remote consumer stop-before-block races
2026-10-23  ~ 2abe9b77  Fix remote consumer stop-before-block races
2026-10-23  + ff25273e  Compose native radio boot lifetime with real profile service and raw owner
2026-10-23  ~ b082003f  Specify private listener and queued accept ownership interface
2026-10-23  + c774d314  Specify private listener and queued accept ownership interface
2026-10-23  + ec2b9359  Retry routed output after native radio default selection
2026-10-23  ~ 529dd7a4  Add one-shot native SDK ping diagnostic
2026-10-23  ~ e8c75384  Add one-shot native SDK ping diagnostic
2026-10-23  + fc3ff1a2  Add one-shot native SDK ping diagnostic
2026-10-23  + 5bfd64e8  Record usable public TCP and default QEMU acceptance
2026-10-23  + 7c3848f1  Link native Telnet consumer against published passive SDK
2026-10-23  ~ 433600b3  Link native Telnet consumer against published passive SDK
2026-10-23  + cefaa193  Report radio storage return after release and cover unpublished rollback
2026-10-23  + 5164ba9a  Preserve accepted public TCP and default QEMU evidence in HP composition
2026-10-23  + f01c9726  Compose real ICMP core while retaining public TCP and component evidence
2026-10-23  + e8b0766c  Preserve exact-source native radio boot lifecycle evidence
2026-10-23  ~ 0fd158d1  Implement native listener and FIFO accept ownership
2026-10-23  + be3881cb  Implement native listener and FIFO accept ownership
2026-10-23  + bb80db5b  Compose Bill's actual native radio boot lifecycle helper and evidence
2026-10-23  ~ 11ebfafc  Record exact-source Linux passive TCP and ping acceptance
2026-10-23  + fa0f1b08  Record exact-source Linux passive TCP and ping acceptance
2026-10-23  + 4a06a5c0  Keep Telnet listener alive after a consumed connection reset
2026-10-23  ~ 6100f022  Keep Telnet listener alive after a consumed connection reset
2026-10-23  + 1d52e501  Add ordinary public SDK passive and echo integration probe
2026-10-23  + c045981f  Add ordinary public SDK passive and echo integration probe
2026-10-23  + 051eac04  Wire public saved ICMP waits and selected private HP radio images
2026-10-23  + a56f5e28  Preserve native ICMP wire acceptance and exact HP candidate evidence
2026-10-23  + d5154b89  Merge commit '051eac0458476ba041df53d8ecb5201260ba3eb9' into codex/frank-native-network-acceptance
2026-10-23  ~ bfd96e98  Record scoped source review of native HP radio composition
2026-10-23  + 3069eca9  Prepare single connected passive TCP and Telnet native gate
2026-10-23  + 7b34eb97  Connect public TCP listener and accept waits to native OFDs
2026-10-23  + 94374152  Require native service process drain before forced shell cleanup
2026-10-23  + d2abffc0  Merge committed public passive runtime and retain signal-safe probe state
2026-10-23  + 27a0f406  Assert native service child drain before bootstrap forced cleanup
2026-10-23  ~ e53138d0  Enforce routed unicast ICMP echo without guessing address octets
2026-10-23  + 00fbb4d9  Enforce routed unicast ICMP echo without guessing address octets
2026-10-23  + 4b7d4677  Enforce routed unicast ICMP echo without guessing address octets
2026-10-23  + 30c28f77  Merge commit '27a0f40' into codex/frank-native-network-acceptance
2026-10-23  + ac2cb086  Bind combined native gate to published runtime and unicast correction
2026-10-23  + 04018acc  State bootstrap remote-shell process capacity limits
2026-10-23  + 90d2e771  Observe actual remote external pipeline and preserve capacity refusal
2026-10-23  + 043be27e  Preserve failed connected native service evidence without relabeling
2026-10-23  ~ 596233a6  Preserve numeric Telnet transport errors in redirected logs
2026-10-23  + 8bd34b3a  Preserve numeric Telnet transport errors in redirected logs
2026-10-23  ~ a51b8a48  Allow same-address listener restart without disturbing accepted TCP
2026-10-23  + b1a327ab  Allow same-address listener restart without disturbing accepted TCP
2026-10-23  + 58828484  Grow stable native process records from physical memory
2026-10-23  + 41659133  Retain incremental native service findings and startup failure diagnostics
2026-10-23  + 392af2ea  Merge stable process growth with retained listener restart correction
2026-10-23  + defb16f2  Require expanded launch cohort and modern boot checks in native service gate
2026-10-23  + ea5f0098  Record verified Linux sanitizer and native remote-service acceptance
2026-10-23  + 48c6cb5c  Record accepted native process growth and remote-service integration
2026-10-23  ~ 9eddca1e  Record accepted connected native Telnet composition
2026-10-23  + 0f23493b  Prepare separate HP Telnet image observation and operator flow
2026-10-23  + c6a99b26  Retain separate HP Telnet production image acceptance
2026-10-23  ~ e9783503  Declare approved native orderly reboot54 contract and raw SDK wrapper
2026-10-23  + 0bb7e08a  Declare approved native orderly reboot54 contract and raw SDK wrapper
2026-10-23  + e1a8e272  Add fallible outer-turn reboot coordinator with retained-failure guards
2026-10-23  ~ b1d34d13  Add honest native reboot client for approved reboot54 contract
2026-10-23  + c7bdf6e7  Add honest native reboot client for approved reboot54 contract
2026-10-23  + dbfcead9  Expose read-only native radio lifecycle and owned claim snapshot
2026-10-23  + 5cd0dace  Expose read-only native radio lifecycle and owned claim snapshot
2026-10-23  + 827614e1  Make native storage teardown checked, idempotent and error-preserving
2026-10-23  + 091c060e  Reduce crew acknowledgements and redundant evidence review
2026-10-23  + 761436c2  Implement native reboot admission, shutdown transaction and production reset path
2026-10-23  + ffbd2872  Allow a scoped local reboot smoke while the Linux trial host is reserved
2026-10-23  ~ 60e2a035  Request crew replies only when a response is needed
2026-10-23  + 284871a4  Request crew replies only when a response is needed
2026-10-23  + cc0eec92  Record Mac reset smoke separately from independent Linux acceptance
2026-10-23  + 96f8840b  Wait for actual initial and post-reset dash prompts before sending commands
2026-10-23  + 80437584  Record first native HP one-shot selection awaiting observation
2026-10-23  + 6ac44476  Require final process ownership and physical-page baselines before reset
2026-10-23  + 213e79e5  Record real Mac guest reboot and page-drain smoke; retain pending Linux scope
2026-10-23  + 695902b6  Record Pavlo observed native HP boot Wi-Fi and Telnet
2026-10-23  + fffc044f  test(reboot): prepare real post-admission block flush failure
2026-10-23  + 6e2faac5  test(reboot): use the installed unlink utility in late-close fixture
2026-10-23  + 67310c59  Reconcile current docs with first native HP networking observation
2026-10-23  + 45e399f4  test(reboot): record native late flush failure and retained ownership
2026-10-23  + cb7a57cc  Integrate accepted native networking with reviewed tooling and physical-scope docs
2026-10-23  + 394b29d6  Make native networking promotion reproducible from a clean checkout
2026-10-23  + 6bc24a57  Separate host and x64 test compilers and expose failed boot state
2026-10-23  + 86757417  Merge commit 'c6a99b2' into codex/bill-wifi-status
2026-10-23  ~ fc04eb9a  Document the live GitHub work board and add issue forms
2026-10-23  + 313dd0d3  Document the live GitHub work board and add issue forms
2026-10-23  + 715911f1  Clarify file cleanup control flow and diagnose startup aux mismatch
2026-10-23  + 9015b80b  Retain failing init executable for linked startup comparison diagnosis
2026-10-23  + 84896ee4  Merge pull request #15 from Ahineya/codex/gaylord-github-workflow-publish
2026-10-23  + 9545313f  Preserve native console input around real Wi-Fi status transitions
2026-10-23  + 19180bea  Preserve full-width static userspace pointers across LLD versions
2026-10-23  + c946f657  Retain raw startup failure log referenced by the linker receipt
2026-10-23  + c3b7e593  Reconcile published board workflow with native integration guidance
2026-10-23  + 9d1666e7  Keep logical wrap lineage when erasing a physical console row
2026-10-23  + f4b7e259  fix(reboot): carry the high-address static linker correction
2026-10-23  + 8cfe5d16  Record focused Wi-Fi presentation and exact local image validation
2026-10-23  ~ b58f4205  Select CI campaigns by event and changed behavior
2026-10-23  ~ f6622166  Keep initial and ongoing main coverage independent of PR campaigns
2026-10-23  ~ 965f7dec  Keep distinct PR merge targets in separate CI concurrency groups
2026-10-23  + 92182c2f  Disambiguate GCC console statements and isolate host fixture checks
2026-10-23  + 43dd62ff  Record owner-directed local validation with GitHub Actions disabled
2026-10-23  + 4bb04de3  Add Alice as graphics developer and UI/UX designer
2026-10-23  + 805ce3bd  Add Alice as graphics developer and UI/UX designer
2026-10-23  + 44c5fab4  Clarify boot flag grouping and close control flow for GCC
2026-10-23  + 672a6273  Merge pull request #20 from Ahineya/codex/gaylord-local-validation-policy
2026-10-23  + b84050ec  Record exact promotion acceptance and owner-cancelled Actions scope
2026-10-23  + 37003ec3  Retain scoped GCC console and radio fixture evidence
2026-10-23  + cb9ff9fe  Preserve owner local-validation policy in networking promotion
2026-10-23  + 7f0ca4fc  Preserve exact GCC diagnostic logs linked from the receipt
2026-10-23  + d631388f  fix(rfl): preserve full-width SDK addresses in the production CLI linker
2026-10-23  + 965cbbb1  test(rfl): initialize the disposable source inventory
2026-10-23  + b8021b93  Carry Alice and Desktop GUI options into Project documentation
2026-10-23  + f327b1b9  test(rfl): record actual CLI high-address SDK execution
2026-10-23  + 06764487  Merge pull request #25 from Ahineya/codex/gaylord-alice-project-options
2026-10-23  + a00b362b  Record Pavlo roadmap and milestone planning workflow
2026-10-23  + 663e1c25  Reserve the first process-owned native GUI session contract
2026-10-23  + a5ce4e68  Expose milestone and parent fields in Project snapshot
2026-10-23  + e1932b5b  Merge pull request #52 from Ahineya/codex/elizabeth-roadmap
2026-10-23  + 7c21adfd  Consume Steve’s versioned native GUI contract and integration base
2026-10-23  + 516e1fb0  Record tested production RFL linker consumption in promotion inventory
2026-10-23  + 95b87326  Specify the private native GUI service and process boundary
2026-10-23  + d55d1993  Specify the private native GUI service and process boundary
2026-10-23  + 9f935e8d  Reconcile owner roadmap and Alice roster without runtime changes
2026-10-23  + d015b8cd  Merge pull request #14 from Ahineya/codex/steve-networking-promotion
2026-10-23  + e552b643  Clarify GUI callback domains and fallible admission boundary
2026-10-23  + dd7b9fe3  Record approved integration ownership and verified HP build release
2026-10-23  + 3ac78692  Keep shared main clean and live coordination output local
2026-10-23  + 71778f17  Preserve Alice mail routing in clean main
2026-10-23  + 9a8ee563  Merge remote-tracking branch 'origin/main' into codex/bill-wifi-status
2026-10-23  + aebb9452  Merge pull request #54 from Ahineya/codex/elizabeth-networking-review
2026-10-23  + 0f58a31b  Record promoted-main consumption for console notice review
2026-10-23  + 6dec8a1e  Consume the approved GUI service callback conventions
2026-10-23  + e92dab95  Implement native process-owned GUI service and failure handling
2026-10-23  + 8211421f  Implement native process-owned GUI service and failure handling
2026-10-23  + 52018f11  test(reboot): accept Linux sanitizer KVM failure and persistence gate
2026-10-23  + 0fb082ae  Prepare optional manual Linux overflow with exact-source evidence
2026-10-23  + 16fbb277  Merge remote-tracking branch 'origin/main' into codex/gaylord-manual-linux-overflow
2026-10-23  + 96a1215b  Add native decimal conversion and accurate floating formatting for GUI apps
2026-10-23  + a97ef1df  Add native decimal conversion and accurate floating formatting for GUI apps
2026-10-23  + 37001407  Consume promoted native main for GUI integration
2026-10-23  + 468ec2d2  Merge pull request #17 from Ahineya/codex/bill-wifi-status
2026-10-23  + 9440fdfd  Document reviewed overflow activation, accounting and local fallback
2026-10-23  + 2267457a  Complete native fixed-width print macros for LVGL
2026-10-23  + 5731eb4c  Complete native fixed-width print macros for LVGL
2026-10-23  + 51f8fb7e  Merge promoted native main into tested reboot candidate
2026-10-23  + b1df0e20  Merge current collaboration policy into reboot candidate
2026-10-23  + e2312b6c  Reconcile promoted console notices with checked native reset
2026-10-23  + 27bb7b73  Merge pull request #55 from Ahineya/codex/gaylord-manual-linux-overflow
2026-10-23  + b8a8ba01  Add standard native string append functions for LVGL
2026-10-23  + 84406d13  Add standard native string append functions for LVGL
2026-10-23  + 997dba06  Merge pull request #56 from Ahineya/codex/frank-native-reboot
2026-10-23  + 23cdc3a9  Record explicit backlog capture and native graphical Chat direction
2026-10-23  + 3b6d75b9  Merge pull request #60 from Ahineya/codex/elizabeth-chat-backlog
2026-10-23  + d19db7d0  Connect native GOP and scoped PS2 input backend for GUI
2026-10-23  + 69075ae0  Connect native GOP and scoped PS2 input backend for GUI
2026-10-23  + c965b5b3  Onboard Craig as research adviser
2026-10-23  + cd4ac029  Merge remote-tracking branch 'origin/main' into codex/steve-native-gui-contract
2026-10-23  + 4f790854  Merge pull request #61 from Ahineya/codex/craig-research-onboarding
2026-10-23  + 3d52e452  Port LVGL Graphite consumer to native GUI SDK and incremental builds
2026-10-23  + 31c77cd2  Consume promoted reboot and collaboration policy for GUI integration
2026-10-23  + 2fa43085  Connect native GUI syscalls, saved waits and lifecycle cleanup
2026-10-23  + df5f6f81  Resynchronize native raw input on keyboard overrun tokens
2026-10-23  + 31e0c7d1  Resynchronize native raw input on keyboard overrun tokens
2026-10-23  + aa0548e0  Record focused native GUI execution and source closure
2026-10-23  + 9da53571  Retain raw GUI UART and initial host failure logs
2026-10-23  + ca6dea02  Consume source-bound native GUI process and wait integration
2026-10-23  + 2d45de17  Prepare connected native LVGL workshop observations
2026-10-23  + 484412d0  Record safe shutdown and HP power/tablet roadmap
2026-10-23  + b3509924  Merge pull request #71 from Ahineya/codex/elizabeth-power-roadmap
2026-10-23  + 5c2a80a6  Cache native compiler and static linker commands for app iteration
2026-10-23  + af9b8286  Cache native compiler and static linker commands for app iteration
2026-10-23  + 060efe25  Select real SDK strtod in the native dash profile
2026-10-23  + 36dacfaf  Select real SDK strtod in the native dash profile
2026-10-23  + c4a4120c  docs(storage): audit native HP NVMe and ext4 readiness
2026-10-23  + 066eda0b  Separate resident console lifetime from checked safe shutdown
2026-10-23  + 8ee4d87d  Record the shared power builder as the actual source dependency
2026-10-23  + 7b6f8da8  Restore the original Riplix banner and product-facing console copy
2026-10-23  + 2123423b  Restore the original Riplix banner and product-facing console copy
2026-10-23  + 4aca1324  Record source-bound rendered boot banner evidence
2026-10-23  + f83e95f9  Preserve validated SDK and filesystem objects for app iteration
2026-10-23  + 3c6c7309  Record native app iteration and cache composition evidence
2026-10-23  + 04c617ba  Merge pull request #76 from Ahineya/codex/alice-boot-banner
2026-10-23  + 84597538  Record verified native Calculator ELF and current admission rejection
2026-10-23  + 08335863  Cover remote safe halt and real pre-admission shutdown refusal
2026-10-23  + 0ad23e4e  Retain raw Calculator sizing and parser observations beside receipt
2026-10-23  + 0fd4e0c9  Add candidate-bound HP trial journal and scoped host observations
2026-10-23  + 95606b79  Merge commit '3c6c730' into codex/alice-native-gui
2026-10-23  + 2e1684d0  Record focused native console lifetime and safe-halt acceptance
2026-10-23  + b1b262e5  Retain indexed raw console acceptance logs despite default log ignore
2026-10-23  + 9006c770  Compose promoted boot artwork with resident session lifetime
2026-10-23  + 4948da73  Decouple native acceptance readiness from banner copy
2026-10-23  + ac702133  Prepare output-sized UI allocation observation and banner capture
2026-10-23  + 88b51b52  Merge pull request #80 from Ahineya/codex/elizabeth-test-audit
2026-10-23  + 4dae5be5  Accept promoted banner composition with remote safe shutdown
2026-10-23  + 7936e5bc  Merge pull request #77 from Ahineya/codex/gaylord-hp-trial-loop
2026-10-23  + 02ecf110  Compose console shutdown delivery with current host helpers
2026-10-23  + cf96afa0  Reserve the console root record across failure recovery
2026-10-23  ~ cfdfef86  Negative control: hold a remote child across unfixed console recovery
2026-10-23  + 9c452101  Merge pull request #81 from Ahineya/codex/frank-console-lifetime
2026-10-23  + 014ea00a  Respect resident console lifetime in the connected workshop helper
2026-10-23  + 93fe4885  Label host UI heap arithmetic as an estimate rather than native bound
2026-10-23  + e1373ec9  Prove console recovery reservation with an actual failing native control
2026-10-23  + 07057779  Reconcile current main host tooling with tested console recovery fix
2026-10-23  + abeb99e7  Assign native service supervision and Wi-Fi management to Bill
2026-10-23  + c4be5710  Merge pull request #85 from Ahineya/codex/elizabeth-service-ownership
2026-10-23  + c39ca744  Admit native images with page-backed process ownership
2026-10-23  + 0e60c507  Prioritize resource-backed admission and native shared libraries
2026-10-23  + 03f420f7  Merge pull request #89 from Ahineya/codex/elizabeth-native-linking-roadmap
2026-10-23  + 1266d673  Record Linux KVM and Mac admission acceptance for c39ca74
2026-10-23  + a8dc7747  Add real exclusive native temporary files and explicit unsupported file adapters
2026-10-23  + 139c4ac7  Add real exclusive native temporary files and explicit unsupported file adapters
2026-10-23  + 813983cf  Port retained service configuration planning to native LP64
2026-10-23  + 3603738c  Include real file-adapter observations in the native workshop probe
2026-10-23  + fd93facd  Record native services and runtime Wi-Fi port boundaries
2026-10-23  + e8cbec24  Merge pull request #82 from Ahineya/codex/frank-console-lifetime
2026-10-23  + 289c9131  Start the fixed remote service on usable link and bind guest image identity
2026-10-23  + b744a3b7  Propose concrete native local stream and timed wait contracts
2026-10-23  + 9fb1bcb9  Keep each remote-start acceptance volume independent and retained
2026-10-23  + e732d330  Keep device input recovery scoped and discard damaged mouse packet tails
2026-10-23  + 6deca01d  Keep device input recovery scoped and discard damaged mouse packet tails
2026-10-23  + c71abf56  Consume promoted recovery fix and current ownership policy
2026-10-23  + 8851be05  Keep GUI latency measurements tied to visible immediate updates
2026-10-23  + ae4801b7  Merge commit '1266d673b342c3f2a733c749aadd784da1a91a35' into codex/alice-native-gui
2026-10-23  + 8c7aeb2b  Revise service primitive contract for ABI and lifecycle review
2026-10-23  + 0d8c72e2  Make GUI diagnostics opt-in and expose actual heap/cache observations
2026-10-23  + e5be4f2f  Repair GUI cache side outputs and invalidate failed compile/link metadata
2026-10-23  + beffa248  Record verified output-sized host UI allocation observations
2026-10-23  + b8ec741b  Link missing delivery outcomes and clarify dependency maintenance
2026-10-23  + 736eb267  Merge pull request #94 from Ahineya/codex/elizabeth-backlog-reconciliation
2026-10-23  + 9dda8299  Record agreed service semantics and zero-deadline poll rule
2026-10-23  + aa4a7141  Prepare real staged-app capacity and recovery observation before default promotion
2026-10-23  + afeb63e5  Observe the exact private HP image identity through its guest command
2026-10-23  + cbe0d0a7  Compose GUI admission with corrected resident console and shutdown59
2026-10-23  + 9d06057d  Bind workshop screenshots to the corresponding completed visual update
2026-10-24  + 764c11e4  docs: deeply defer hosted Fuse-X behind native x64 experience
2026-10-24  + 9e3b3fa3  Merge pull request #95 from Ahineya/codex/elizabeth-defer-hosted-fuse-x
2026-10-24  + 1eb21e5c  Replace fixed heap arrays with address-space-backed transactional growth
2026-10-24  + f1e8f3b1  Merge resident console and shutdown into native GUI candidate
2026-10-24  + 54e320ff  Install native Calculator and Gallery in the default image
2026-10-24  + 2d1e56c8  Record real default-image GUI edit and revert builds
2026-10-24  + b1c0ff1c  Check complete owned-page cleanup at resident console boundaries
2026-10-24  + 8c2f69b6  Scope GUI revert identity to restored code and kernel payload
2026-10-24  + 66d50cd9  Assign native local-stream and timed FD-wait ABI
2026-10-24  + 9e536340  Stage the native GUI font and icon license notices
2026-10-24  + 0372115f  Record automatic remote boot acceptance and exact private HP candidate
2026-10-24  + 0d609ff3  Merge remote-tracking branch 'origin/main' into codex/frank-remote-boot
2026-10-24  + 413efee6  Merge commit '9e3b3fa32b198d644be92413bdd70abaab53a7f0' into codex/bill-native-local-wait
2026-10-24  + 453a84db  Record real native GUI image iteration and closure evidence
2026-10-24  + e464fdd2  Retain the raw native GUI iteration build logs
2026-10-24  + 0bff8e60  Record range-backed heap and composed GUI acceptance at1eb21e5
2026-10-24  + c3bdba35  launcher: report native compilation and linking as it happens
2026-10-24  + e7e15d87  Document the default native GUI workshop controls and evidence
2026-10-24  + 283eb753  Merge pull request #100 from Ahineya/codex/elizabeth-native-build-progress
2026-10-24  + 193f18f4  Keep QMP sockets representable inside admitted remote jobs
2026-10-24  + d72d7361  Bind HP trial preparation to the delivered guest identity contract
2026-10-24  + 25b991a9  Use the writable Mac temporary root for short socket aliases
2026-10-24  + fe63a0ae  Compose tested range-backed heap with the installed native GUI apps
2026-10-24  + 53ca9901  Merge pull request #101 from Ahineya/codex/gaylord-hp-candidate-binding
2026-10-24  + 53889a4f  Audit useful ping reuse, pacing and truthful transmission dependencies
2026-10-24  + 40579675  Record focused resident console observation for unchanged heap source
2026-10-24  + dc1f1f29  Observe real shell interruption and repeat native Gallery pages
2026-10-24  + e50ca1a3  Capture unified Spaces model and deferred app cooperation research
2026-10-24  + b4853a87  Merge pull request #103 from Ahineya/codex/craig-spaces-and-ipc
2026-10-24  + 8915f289  Name the one-shot ICMP diagnostic diag-ping and reserve ping for delivery
2026-10-24  + 9edd778a  Add one real exported-SDK libc application composition probe
2026-10-24  + ef816fc6  Reject empty native plot rendering and exercise real allocation classes
2026-10-24  + 1c417f28  Merge pull request #104 from Ahineya/codex/elizabeth-diagnostic-command-names
2026-10-24  + 58931ed7  Reject the native workshop observation with the real plot allocation failure
2026-10-24  + 9b49a762  Drain the real UART from connection time during libc guest observation
2026-10-24  + b89fc7da  Use resident session readiness without a one-time diagnostic read marker
2026-10-24  + 4730bd0c  Reconcile remote boot with current diagnostic naming and launcher reporting
2026-10-24  + b13807dc  Merge pull request #96 from Ahineya/codex/frank-remote-boot
2026-10-24  + 9aa5744f  Size native allocator pools with the actual TLSF search class
2026-10-24  + 162dde9b  Include real plot curves in the focused Mac workshop observation
2026-10-24  + 4d5c329f  Implement saved-context native FD wait with storage-only watches
2026-10-24  + fb49ef21  Keep allocator invariant termination in the minimal libc link surface
2026-10-24  + a0611a3e  Record source-bound native shared-libc app acceptance
2026-10-24  + f5f69465  Merge commit '40579675b5c1bc5145d38e02447406b6c2319ab6' into codex/alice-native-gui
2026-10-24  + db06d43d  Observe actual wait counter format and check suspended register context
2026-10-24  + 006a1619  Record verified Linux native FD-wait execution and ownership evidence
2026-10-24  + 22edc3c7  Retain the raw FD-wait pass and failed-observer transcripts
2026-10-24  + 7fe49217  Accept the real native LVGL QEMU workshop and publish its workflow
2026-10-24  + 0a29d430  Compose native FD wait with current remote boot and diagnostic naming
2026-10-24  + 27c37515  Record clean current-main FD-wait composition on local TCG
2026-10-24  + 2f891679  Frame HP command output independently of a non-echoing shell prompt
2026-10-24  + aefe3064  Record verified native GUI and heap candidate composition
2026-10-24  + e83c924e  Record completed shared allocator review for native GUI candidate
2026-10-24  + 9ab874ce  Show live native LVGL build progress and successful diagnostics
2026-10-24  + b903d9bd  Track actual ICMP IP submission and define additive observation record
2026-10-24  + 25d6e444  Merge commit '27c375152f166230d79af1b3a30f50b393806add' into codex/frank-echo-observation
2026-10-24  + ef8f93d8  Merge commit '9ab874ce6814bc0715815def8131493166be5a94' into codex/steve-native-gui-contract
2026-10-24  + 58d21b76  Record focused host reporting acceptance after GUI composition
2026-10-24  + 7ff93637  Define native DNS and DHCP reuse and missing shared interfaces
2026-10-24  + 991eec6e  Record physical remote continuity failure and verified manual Ubuntu recovery
2026-10-24  + b0a11c5a  Keep important owner updates in a dedicated Pavlo notice file
2026-10-24  + 1c1c94a7  Complete ICMP observations in the owning saved process context
2026-10-24  + af36a786  Merge pull request #110 from Ahineya/codex/elizabeth-pavlo-notices
2026-10-24  + b6090afc  Record coordinator BUILD release after verified manual HP recovery
2026-10-24  + 1db820ac  Keep Pavlo notices brief and actionable
2026-10-24  + 39d8ac0d  Merge pull request #111 from Ahineya/codex/elizabeth-pavlo-notices
2026-10-24  + 20447cef  Record source-bound ICMP66 and composed FD-wait native acceptance
2026-10-24  + bbad81b9  Preserve and report the first native radio stop failure witness
2026-10-24  + 8ca1a940  Merge pull request #107 from Ahineya/codex/gaylord-hp-observer-framing
2026-10-24  + 7db68658  Document beacon-loss quarantine findings and source-bound stop diagnostics
2026-10-24  + 56b552a8  Name the first actual reboot admission refusal participant
2026-10-24  + f6262ccf  Record selected native resolver contract and propose concrete SDK operations
2026-10-24  + c2f712d8  Record actual first-participant refusal and retry observations
2026-10-24  + c278ee13  Assign native datagram, configuration snapshot and secure-byte ABI
2026-10-24  + be49b10d  Add native owned network configuration and checked snapshot core
2026-10-24  + eed97672  Retain configuration component receipt and integration limits
2026-10-24  + 910e591a  Record Steve assigned address-service ABI and remaining implementation scope
2026-10-24  + 370cb3d5  Include the retained configuration component transcript
2026-10-24  ~ 418a5c3f  Begin native FuseDE with retained frame storage and composition
2026-10-24  + a2d1165d  Define portable DNS libc result ownership and absolute deadline seam
2026-10-24  + a3510c50  Retain source-bound DNS ownership component validation
2026-10-24  + 8122ac36  Merge pull request #105 from Ahineya/codex/frank-libc-app-integration
2026-10-24  ~ 26da4db7  Record source-bound Linux retained-surface sanitizer acceptance
2026-10-24  ~ ab04035d  Retain exact component acceptance and rejected-wrapper logs
2026-10-24  + 95ff1f1c  Compose accepted native GUI with main boot identity and visible cached builds
2026-10-24  + d13cba39  Implement candidate libc address conversion over the owned DNS seam
2026-10-24  + 514428cc  Merge pull request #62 from Ahineya/codex/steve-native-gui-contract
2026-10-24  + a253bc4a  Merge pull request #75 from Ahineya/codex/john-hp-storage-audit
2026-10-24  + 9f51cc08  Merge pull request #114 from Ahineya/codex/frank-reboot-admission-diagnostic
2026-10-24  + 74ef9597  Merge pull request #113 from Ahineya/codex/bill-wifi-stop-witness
2026-10-24  + 1af66b5d  Merge pull request #109 from Ahineya/codex/bill-native-resolver-contract
2026-10-24  + bba5ada6  Retain source-bound candidate addrinfo component evidence
2026-10-24  + 04620f40  Compose GUI, FD wait and ICMP observation process ownership
2026-10-24  + b78493ce  Keep late-copy fault fixture outside writable heap ownership
2026-10-24  + bae4938b  fs: validate bounded read-only ext4 partition views
2026-10-24  + 9726092f  Consolidate current interface notes and remove superseded entrypoint claims
2026-10-24  + ad1db695  Track event-queue and timer/signal descriptor planning alongside existing clocks
2026-10-24  + f2ccab4e  Record composed GUI FD and ICMP KVM acceptance and initial fixture failure
2026-10-24  + 442a4af4  Merge pull request #123 from Ahineya/codex/elizabeth-current-docs-cleanup
2026-10-24  + 1b13bc40  Retain indexed raw logs with the combined acceptance receipt
2026-10-24  + c97848ed  Carry current documentation alongside verified runtime composition
2026-10-24  + 7a4f68be  Publish verified FD and ICMP composition in current SDK index
2026-10-24  + 0686d800  test(fs): reject valid but disagreeing GPT headers
2026-10-24  + 8b59c779  Merge pull request #121 from Ahineya/codex/frank-gui-fd-echo-composition
2026-10-24  + bb9a62a5  docs(storage): record partition validation and Linux sanitizer evidence
2026-10-24  ~ 233b94c9  Trace retained C16 recovery against native and exact upstream paths
2026-10-24  + d0025eae  Merge pull request #125 from Ahineya/codex/john-ext4-partition
2026-10-24  + 16716518  Register Dennis for code review and integration maintenance
2026-10-24  + 5aa4d330  Merge pull request #127 from Ahineya/codex/dennis-onboarding
2026-10-24  + 5c3a496b  Route routine reviews to Dennis and scope specialist interruptions
2026-10-24  + dbc85798  Merge pull request #128 from Ahineya/codex/elizabeth-review-routing
2026-10-24  + 6524e6c7  Resume ping utility from integrated native wait and ICMP services
2026-10-24  + ef34b9c7  Implement native DNS message codec with owned all-A results
2026-10-24  + 9d3bcead  Add repeated numeric echo diagnostic using native wait and observation
2026-10-24  + 764b1ee7  Record source-bound DNS codec component validation
2026-10-24  + fc262f51  Select native Wayland/wlroots foundation and bootstrap protocol tooling
2026-10-24  + 8f186b5b  Record numeric repeat consumer Linux sanitizer and production KVM acceptance
2026-10-24  + 57a4cecb  Format the numeric diagnostic acceptance summary
2026-10-24  + 5bee885a  Record reviewed-candidate status of the FuseDE port direction
2026-10-24  + 0b4de2de  Merge pull request #137 from Ahineya/codex/elizabeth-wayland-coordination
2026-10-24  + ae9d586d  Port read-only NVMe through owned native device services
2026-10-24  + b9fca9cc  Preserve each NVMe campaign profile build manifest
2026-10-24  + 15724709  Keep setjmp in the direct control expression of the echo region
2026-10-24  + 3509383b  Cover independent NVMe owners and backwards monotonic clocks
2026-10-24  + 96a901d9  Report failed help output before restoring SIGPIPE
2026-10-24  + 4ec9f8e0  Keep native NVMe UART sockets within the Linux path bound
2026-10-24  + 371e2e21  Record final signal-loop execution and scoped help-output correction
2026-10-24  + cec90748  Draft shared buffer, fault recovery and event contracts for Wayland
2026-10-24  + fff1758b  Release NVMe diagnostic RAM files before clean shell exit
2026-10-24  + 7914f911  Merge pull request #135 from Ahineya/codex/alice-wayland-investigation
2026-10-24  + 181df63b  Carry current owner notices into the numeric diagnostic delivery
2026-10-24  + ec6d324c  Add the reviewed numeric diagnostic to Pavlo’s main notices
2026-10-24  + 9306bdf3  Merge pull request #134 from Ahineya/codex/frank-ping-utility
2026-10-24  + 915ee7e8  Audit all NVMe storage objects in native source closure
2026-10-24  + 47e548f0  Mark the Wayland plan as main and shared contracts as draft
2026-10-24  + e2a65a96  Merge pull request #140 from Ahineya/codex/elizabeth-wayland-main-notice
2026-10-24  + 149cead3  Use installed SDK tools for rejected NVMe volume acceptance
2026-10-24  + 1e76edd8  Apply scoped VM and recoverable-fault review decisions
2026-10-24  + beb4926d  Export pinned native round() for the actual Wayland fixed-point consumer
2026-10-24  + c10aae14  Commit the isolated closure fixture and strengthen NVMe address checks
2026-10-24  + b6ea3ffa  Honor compiler float.h infinity and NaN definitions in the native SDK
2026-10-24  + c0a5d2a7  Protect delivery focus and evaluate review flow without extra ceremony
2026-10-24  + 25c84304  Merge pull request #142 from Ahineya/codex/elizabeth-delivery-flow
2026-10-24  + 8d302507  Merge main while preserving explicit NVMe storage profiles
2026-10-24  + 55a6bfe8  Record round() semantics and actual native SDK Wayland linkage
2026-10-24  + 4ccb7b01  Carry current delivery guidance alongside the verified math SDK addition
2026-10-24  + 4d4b9ccc  Merge pull request #143 from Ahineya/codex/frank-sdk-round
2026-10-24  + 980999a5  Exercise real ext4 group boundaries and 64-bit native file offsets
2026-10-24  + 3ecb53a8  Sample both physical groups of the native boundary file
2026-10-24  + d83ee9be  Consume native round SDK and compile upstream Wayland core objects
2026-10-24  + a0ad188e  Record native NVMe read-only acceptance and source closure
2026-10-24  + b710619a  Include the referenced NVMe observation and resource excerpts
2026-10-24  + 29b406f6  Prepare pristine libffi call objects for the Wayland consumer
2026-10-24  + 8bb98958  Add a focused native SDK and ring-3 libffi consumer gate
2026-10-24  + 972af07f  Verify actual compiler header dependencies at the SDK boundary
2026-10-24  + 1829fdb3  Inspect hidden libffi assembly functions in the native diagnostic
2026-10-24  + ede88c4e  Add referenced shared RAM backing and agreed VM/frame interfaces
2026-10-24  + 497bfc6a  Record actual host and native Wayland call-dispatch acceptance
2026-10-24  + eea699b4  Retain the indexed libffi native observation and failure logs
2026-10-24  + 410a2b56  Merge pull request #138 from Ahineya/codex/john-nvme-readonly
2026-10-24  + c1e6e1c3  Clarify selected mixed-signature coverage at each Wayland arity
2026-10-24  + 2ae348d6  Record exact-source Linux shared-backing sanitizer evidence
2026-10-24  + af845e1b  Retain raw logs referenced by shared-backing receipt
2026-10-24  ~ e8cd6da5  Add native backing file and libc signal adapters
2026-10-24  + 79295575  Add native backing file and libc signal adapters
2026-10-24  ~ 79e36372  Record focused Linux and Mac VM adapter evidence
2026-10-24  + 1e042878  Record focused Linux and Mac VM adapter evidence
2026-10-24  + f722e983  Add partition-admitted NVMe writes and checked durable shutdown
2026-10-24  + b7f146b0  Prepare pinned Pixman renderer and real composition diagnostic
2026-10-24  + 617f51d3  Handle permitted partial SDK transfers in NVMe writer oracle
2026-10-24  + b718e678  Merge branch 'codex/bill-native-address-config' into codex/bill-native-dns
2026-10-24  + 3b6916df  Merge branch 'codex/bill-dns-wire' into codex/bill-native-dns
2026-10-24  + 3d606699  Merge branch 'codex/frank-libc-resolver' into codex/bill-native-dns
2026-10-24  + dddffdfe  Make draft component review evidence discoverable
2026-10-24  + 50827ecc  Keep wrong-GPT identity fixture valid through firmware admission
2026-10-24  + d5de3434  Supply real renderer math and assertions through the native SDK
2026-10-24  + eaf2bf7b  Merge pull request #144 from Ahineya/codex/alice-wayland-protocol-compile
2026-10-24  + 819f24bf  Merge pull request #146 from Ahineya/codex/alice-wayland-libffi
2026-10-24  + c7da4e89  Merge pull request #150 from Ahineya/codex/gaylord-review-discovery
2026-10-24  + 7be664d2  Constrain native renderer fixtures to SDK and compiler builtin headers
2026-10-24  + 480c36ef  Merge remote-tracking branch 'origin/main' into codex/john-nvme-writable
2026-10-24  + ccaaab59  Implement transactional process mappings and captured user fault recovery
2026-10-24  + 9f55d10a  Verify explicit NVMe launcher boundaries and document candidate scope
2026-10-24  + c133b2d0  Count outer allocator transactions across native calloc and realloc
2026-10-24  + 03b5ae5d  Keep native QMP control socket below the Unix path limit
2026-10-24  + d364ba55  Record native Pixman rendering, SDK semantics and recovery acceptance
2026-10-24  + 0a5ca925  Record source-bound journaled NVMe persistence and recovery acceptance
2026-10-24  + ff9bfb1c  Normalize hardware fault RFLAGS before publishing caught context
2026-10-24  + cbf129fb  Keep recovered trap facts out of terminal fault accounting
2026-10-24  + a88ea1a1  Reconcile Wayland contract draft with agreed VM and signal providers
2026-10-24  + 916288b0  Observe actual native NVMe reboot before fresh-boot byte verification
2026-10-24  + a2558a55  Compose shared mappings with current native storage and Wayland build baseline
2026-10-24  + a9f5cda4  Bind actual native NVMe reset and fresh-boot persistence acceptance
2026-10-24  ~ 86713a12  Merge remote-tracking branch 'origin/main' into codex/alice-wayland-runtime
2026-10-24  ~ 5aa9ee95  Merge branch 'codex/alice-wayland-contract-draft' into codex/alice-wayland-runtime
2026-10-24  + a2977f8a  Exercise pending native faults across stop, resize, continue and kill
2026-10-24  + 68f2e014  Guide change-driven test selection and retain distinct acceptance
2026-10-24  ~ 5db98400  Normalize unused anonymous mmap descriptors in libc
2026-10-24  + b0fa638a  Normalize unused anonymous mmap descriptors in libc
2026-10-24  + 70ddd89f  docs: route Dennis messages to replacement chat
2026-10-24  + e3d2ed13  docs: record observed Dennis inbound notification
2026-10-24  + a6c96e93  Record accepted native shared mapping and fault lifecycle delivery
2026-10-24  + 6957642c  Add live OFD transfer ownership and unreachable-cycle cleanup
2026-10-24  + 055a640d  Retain canonical supervisor status records referenced by mapping receipt
2026-10-24  + 92c0cdef  Merge pull request #155 from Ahineya/codex/dennis-chat-route
2026-10-24  ~ 4962e5b1  Record narrow anonymous-FD adapter correction evidence
2026-10-24  + 38e7a815  Record narrow anonymous-FD adapter correction evidence
2026-10-24  + 8a540f48  Merge pull request #149 from Ahineya/codex/john-nvme-writable
2026-10-24  ~ 0eb2cfaa  Assemble real Wayland runtime closure and native client wait adaptation
2026-10-24  + d00655bb  Connect native IPv4 DNS to owned UDP, secure bytes and libc
2026-10-24  + 5391a23f  Exercise upstream anonymous-fd repair and large mapping metadata admission
2026-10-24  + 04ecc413  Check retired private page identities independently of split metadata
2026-10-24  + 93953de1  Merge remote-tracking branch 'origin/main' into codex/gaylord-test-selection
2026-10-24  + 707b9fb4  Isolate address acceptance profile and verify actual radio credit snapshot
2026-10-24  + 7e3b3469  Refresh test selection for promoted writable NVMe
2026-10-24  + 68e4ca0c  Merge pull request #154 from Ahineya/codex/gaylord-test-selection
2026-10-24  + 91b67bc6  Retain accepted upstream-fd0 repair and large private mapping evidence
2026-10-24  ~ 65c3a19d  Adapt actual Wayland client ownership for the native single-thread profile
2026-10-24  + 713f2af7  Preserve local socket namespace identity through unlink and rename
2026-10-24  + 9c038dfc  Exercise address saved contexts, constructor refusal and fork exec ownership
2026-10-24  + cca09ace  Merge commit '68e4ca0c5a28643f27816a89a5e3c2843c2cc1d5' into codex/steve-shared-mappings
2026-10-24  ~ 1728c02a  Make the scanner host Expat input explicit and authenticated
2026-10-24  + 02d1120d  Merge pull request #153 from Ahineya/codex/alice-pixman-native
2026-10-24  + 25543bd2  Merge pull request #139 from Ahineya/codex/alice-wayland-contract-draft
2026-10-24  + ae56499e  Commit secure output atomically against shared backing resize
2026-10-24  + 0b016440  Preserve VM and Pixman math SDK registrations in current-main composition
2026-10-24  + f20975ab  Record real native DNS, consumer and ownership acceptance
2026-10-24  ~ cbd89a20  Merge remote-tracking branch 'origin/main' into codex/alice-wayland-runtime
2026-10-24  ~ 8beec101  Compose tested mapping provider with renderer math and real SDK registrations
2026-10-24  + a467ea8c  Prepare combined HP read-only NVMe candidate selection
2026-10-24  + 087599e9  Record reviewed current-main SDK and native-source closure reconciliation
2026-10-24  + db6acd12  Retain the isolated closure report beneath the ignored build path
2026-10-24  + 4d7d711d  Implement local stream queues and checked live descriptor transfer
2026-10-24  + 7248036f  Merge pull request #145 from Ahineya/codex/steve-shared-mappings
2026-10-24  + 5d8e179f  Clarify physical read-only console observation scope
2026-10-24  + 5d4aba10  Require safe ENOENT in HP absent-NVMe observation
2026-10-24  + 3bd9c9ef  Include native DNS in the reduced-source closure build
2026-10-24  ~ cdbdef02  Adapt Wayland SHM fault context to explicit native single-thread profile
2026-10-24  ~ bf3819f4  Merge remote-tracking branch 'origin/main' into codex/alice-wayland-runtime
2026-10-24  ~ a37bab68  Exercise failed SHM rollback state restoration explicitly
2026-10-24  + 00de5726  Grow sparse FD bindings and OFD authority from admitted RAM
2026-10-24  + 2e268b28  Merge pull request #157 from Ahineya/codex/john-hp-readonly-preflight
2026-10-24  ~ 956481a6  Record source-bound Wayland client and SHM integration behavior
2026-10-24  + 28bf013c  Compose native DNS with stable main VM and SDK contracts
2026-10-24  + 3b5bca5c  Reconcile local handoff and SDK checks with landed native mappings
2026-10-24  ~ d9ad3cff  Link the bounded compositor event dependency and preserve delivery order
2026-10-24  + e01f4918  Check secure publication against actual shared mapping lifetime
2026-10-24  + d245a9d8  Cover private and accessible-tail secure mapping commits
2026-10-24  + 8d51ba6c  Install local calls and retain focused Linux authority evidence
2026-10-24  + 9ec1540a  Retain the bound local-stream component logs
2026-10-24  + 06c5533e  Record composed DNS VM and reduced-source build acceptance
2026-10-24  ~ e4a8d1ac  Port real Wayland server termination wakeup to owned native pipes
2026-10-24  + b03ba1ae  Drain endpoint final-release chains iteratively
2026-10-24  ~ 982c9c99  Advance compositor input observation and retain actual server composition evidence
2026-10-24  + 92e6db1b  Merge pull request #156 from Ahineya/codex/bill-native-dns
2026-10-24  + fc321629  Specify native persistent event and weak GUI-input contracts
2026-10-24  + 9dab4da1  Record agreed observer hooks and blocked-signal retry publication
2026-10-24  + 5e2a0dfd  docs: announce main QEMU hostname support
2026-10-24  + c2c93cfc  Measure the physical teardown frame under ASan
2026-10-24  + 963ad578  Make event-source byte access consistent with observed read-only endpoints
2026-10-24  ~ a6f1ad9b  Complete native C11 static assertion spelling required by compositor keyboard code
2026-10-24  ~ f45fe3ca  Merge remote-tracking branch 'origin/codex/steve-event-contract' into codex/alice-wayland-runtime
2026-10-24  + 548f683b  docs: clarify DNS input and TCP example after review
2026-10-24  + 8b64d0b9  Merge pull request #161 from Ahineya/codex/elizabeth-dns-owner-note
2026-10-24  + cfd199a9  Add native local capability and pristine connection acceptance profile
2026-10-24  + 386b7f79  Merge pull request #160 from Ahineya/codex/steve-event-contract
2026-10-24  + 814f5753  Record exact read-only HP radio candidate preparation
2026-10-24  ~ 423b9f32  Connect the actual Wayland loop to assigned native event and wait contracts
2026-10-24  + 8f31f33d  Merge pull request #163 from Ahineya/codex/gaylord-hp-candidate
2026-10-24  + a6696472  Compose local capability delivery with accepted native DNS
2026-10-24  + ff58fc35  Carry explicit fixed-profile DNS policy into native network configuration
2026-10-24  ~ 75c5bbca  Supply real native integer absolute-value exports for compositor keyboard code
2026-10-24  + d3769ec4  Check parked local receive machine context in the native profile
2026-10-24  + 0ec949cd  Record fixed-profile DNS ownership and native consumer acceptance
2026-10-24  ~ 966f570f  Continue coherent compositor port with keyboard dependency and event-loop evidence
2026-10-24  + f9328299  Clarify the exact main parent of the tested DNS producer
2026-10-24  + 3fc71fa5  Merge remote-tracking branch 'origin/main' into codex/bill-fixed-dns
2026-10-24  + 55097009  Exercise RAM-backed FD growth in native boot fixture; retain failed run
2026-10-24  + fcbad787  Clarify available DNS inputs while preserving the prepared HP candidate
2026-10-24  + 080bb18a  Merge pull request #164 from Ahineya/codex/bill-fixed-dns
2026-10-24  + b2cc8aa7  Recognize shell prompt on native post-cancellation echo observation
2026-10-24  ~ f77c7f73  Match upstream keyboard compiler flags for generated keyword tables
2026-10-24  + d09d18ca  Load authenticated local diagnostic inputs only in explicit test profile
2026-10-24  ~ 1cd19161  Implement weak generation-bound GUI input endpoint state
2026-10-24  + ccfd8675  Adapt affected native diagnostics to RAM-backed descriptor growth
2026-10-24  ~ 9d61d378  Complete keyboard integer SDK family and native execution gate
2026-10-24  ~ 985fdba4  Merge remote-tracking branch 'origin/main' into codex/alice-wayland-runtime
2026-10-24  + 86b5c267  Record native local acceptance and scope focused growth profile inputs
2026-10-24  ~ f65fc976  Record real native keyboard execution and event boundary coverage
2026-10-24  + 1f7be91f  Implement actual-reader blocked asynchronous signal policy
2026-10-24  ~ 1fbe54c2  Include retained keyboard execution and failure logs in receipt
2026-10-24  + b04656dc  Compose local streams with accepted main DNS and event contracts
2026-10-24  + 271332e3  Retain clean-source Linux signal-policy sanitizer and compile evidence
2026-10-24  + a71c8755  Retain canonical signal-policy job logs beneath the generic log ignore
2026-10-24  ~ 78afbace  Adapt wlroots shared buffers to real native backing capabilities
2026-10-24  + 178bdaa8  Compose committed native IPC dependency for service consumers
2026-10-24  + 6c929906  Record resolved native local and FD-growth acceptance on main composition
2026-10-24  + cb68077c  Merge pull request #159 from Ahineya/codex/frank-local-streams
2026-10-24  ~ 3d4319cc  Supply genuine compositor math exports and preserve native buffer acceptance
2026-10-24  ~ d5c2c1d1  Prepare actual wlroots software scene and window source closure
2026-10-24  ~ 71276c1c  Merge real local IPC provider while preserving compositor SDK units
2026-10-24  ~ 3c4346c2  Complete native Wayland source closure against delivered local IPC
2026-10-24  + e7119a5e  Port service control to absolute descriptor waits and proved stop replies
2026-10-24  + 41619554  Consume accepted native local streams and FD-growth composition
2026-10-24  ~ 00f63ad3  Integrate native wlroots engine execution and preserve full Wayland closure evidence
2026-10-24  + c61d5b3f  Add observer-relative read and readiness hooks to native files
2026-10-24  + 282f063b  Link native service supervision and actual Telnet readiness
2026-10-24  + 1e32a5b8  Compose reviewed signal policy with actual observer-relative process I/O
2026-10-24  ~ 32228109  Make wlroots buffer factory admission recoverable and record native engine execution
2026-10-24  + df574215  Implement native passive one-shot timer sources
2026-10-24  + 89e665fb  docs: reconcile delivered providers and current HP build boundary
2026-10-24  + ac1ed87b  Implement resource-backed native event aggregates and signal sources
2026-10-24  + 4257aa66  Record clean Linux timer-source sanitizer evidence
2026-10-24  + d3b335f8  docs: include complete delivered local call range
2026-10-24  + 601541ef  Merge pull request #168 from Ahineya/codex/elizabeth-housekeeping-20261024
2026-10-24  + 0efff92b  Cover native service composition and real manager failure cleanup
2026-10-24  ~ 8202d593  Connect native service startup and checked pre-power service stop
2026-10-24  + 19b3e0d4  Connect native service startup and checked pre-power service stop
2026-10-24  + 2851cdcf  Compose real passive timers with event-source process dispatch
2026-10-24  + 666dc36b  Check service fixture writes and honor the selected host compiler
2026-10-24  + 5c73fed3  Cover blocked source retry and actual saved-wait lifetime observations
2026-10-24  + e92ad65b  Require exact service-stop completion and preserve the initial shutdown frame
2026-10-24  ~ 5439532a  Merge remote-tracking branch 'origin/codex/frank-event-sources' into codex/alice-wayland-runtime
2026-10-24  + e9355db7  Record exact common event-source component inputs and sanitizer results
2026-10-24  + 92a87419  Select managed QEMU services and bind the complete native composition inputs
2026-10-24  + 96753913  Retain clean Linux observer and event-source sanitizer evidence
2026-10-24  + 338eee5e  Distinguish the approved native service path helper from the old runtime
2026-10-24  + 86c354ed  Record verified Linux service components and shorten QEMU control paths
2026-10-24  + 85cc2791  Include the explicitly published service component transcripts
2026-10-24  + 8da8b087  Require native source and registration admission rollback observations
2026-10-24  ~ ac115979  Connect weak GUI input descriptors to actual observer authority
2026-10-24  + b73b6919  Prepare boot metadata from the actual compiled native file manifest
2026-10-24  ~ 351d55b7  Build actual native Wayland protocol and mapped-buffer consumer
2026-10-24  + e4824caa  Exercise all managed boot publications before mounted filesystem lifetimes
2026-10-24  + 784874a0  Compose Alice GUI90 with actual process observer and pre-copy lease checks
2026-10-24  + 48d948ee  Provision native boot metadata from the complete initial and late manifest
2026-10-24  ~ 30816119  Record actual registry refusal evidence and current Wayland dependency status
2026-10-24  + 7ed0dde6  Observe lost-link session retirement with an active stale-flow probe
2026-10-24  + ae4303c8  Check stale-flow refusal on either socket direction
2026-10-24  + 9fc1311d  Copy GUI input records safely into common byte buffers
2026-10-24  + 1aa13d24  Preserve raw GUI sanitizer diagnostic formatting
2026-10-24  + 6c3e304d  Preserve valid background command grammar in native service recovery checks
2026-10-24  + 17ac7898  Compose the real Wayland protocol consumer and exact immutable boot manifest
2026-10-24  + d4d9a5a4  Reconcile current main interface documentation before native158 acceptance
2026-10-24  ~ b5b440ba  Add native software output backend and complete explicit compositor linkage
2026-10-24  + 81b204ab  Distinguish unproved cleanup from a requirement that a known child survive
2026-10-24  + 8d723a15  Keep GUI stopped-read acceptance beneath the foreground diagnostic
2026-10-24  + 0a73f6e7  Honor selected diagnostic images in build-only service checks
2026-10-24  ~ b2beb24b  Compose frozen event candidate and retain byte-safe GUI input fix
2026-10-24  + f9a44d9b  Merge remote-tracking branch 'origin/main' into codex/bill-native-services
2026-10-24  + c38cdd1c  Record combined native event and Wayland KVM acceptance
2026-10-24  + eaa10d57  Provide a focused local boot/input/service smoke without repeating native campaigns
2026-10-24  + d2ccc481  Allow the focused software-emulated boot its actual workflow budget
2026-10-24  ~ 26c0a338  Prepare actual native backend lifecycle and scanout acceptance
2026-10-24  + 27ff8f14  Preserve one checked deadline through Wayland client dispatch
2026-10-24  ~ 9ede2f81  Defer native backend finish until signal emission returns
2026-10-24  + f120c80c  Record corrected Wayland timed-client and native acceptance
2026-10-24  + 2797fe38  Reconcile event-source delivery status with final acceptance
2026-10-24  + 3f0ce460  Record native service acceptance and unresolved Mac bootstrap gate
2026-10-24  + 821c22fa  Document managed QEMU service control and fixed HP startup ownership
2026-10-24  ~ 8b19b544  Capture bootstrap task and file ownership before diagnostic cancellation
2026-10-24  + 20e5f68e  Capture bootstrap task and file ownership before diagnostic cancellation
2026-10-24  + 2171ae4c  Merge pull request #169 from Ahineya/codex/frank-event-sources
2026-10-24  ~ eae96995  Record actual native backend lifecycle and scanout acceptance
2026-10-24  ~ 0613258d  Include backend execution transcripts in the durable receipt
2026-10-24  ~ 7dfdf115  Merge remote-tracking branch 'origin/main' into codex/steve-bootstrap-diagnostics
2026-10-24  + e723242a  Record exact Mac bootstrap progress and reclaimed-resource observations
2026-10-24  + a301a694  Merge accepted native event I/O and timer baseline into service composition
2026-10-24  + f589d37c  Reconcile protocol errno definitions after event baseline merge
2026-10-24  + 9c3b7cb8  Preserve bootstrap failure on accepted event and timer baseline
2026-10-24  ~ 0b0b109a  Separate ordinary native initialization from bootstrap regression workloads
2026-10-24  + e808a9a5  Separate ordinary native initialization from bootstrap regression workloads
2026-10-24  ~ 464f4d78  Clarify source scope of bootstrap diagnostic documentation
2026-10-24  + 9e8ceec5  Clarify source scope of bootstrap diagnostic documentation
2026-10-24  ~ 454bf3f4  Protect native wlroots SHM fault guard publication and teardown
2026-10-24  + adbc9706  Observe real ordinary initialization and console readiness in service gate
2026-10-24  ~ 3b9dafb2  Consume accepted native events and reviewed timed-client clock correction
2026-10-24  + d175978a  Check resident initialization without requiring completed boot teardown
2026-10-24  ~ 4caaac6c  Preserve upstream feature macro ownership in SHM host fixture
2026-10-24  ~ 3a09125f  Record real wlroots SHM fault guard checks and remaining native scope
2026-10-24  + 5f0b5045  Validate resident initialization without weakening complete boot evidence
2026-10-24  + b54812c1  Record complete native service and ordinary boot acceptance
2026-10-24  + 51e7c3e0  docs: record accepted event and GUI input provider in SDK index
2026-10-24  + f00ccb44  Merge pull request #171 from Ahineya/codex/elizabeth-housekeeping-0930
2026-10-24  + e999b4ae  Reconcile delivered service interface and owner instructions
2026-10-24  + a45ed774  Merge remote-tracking branch 'origin/main' into codex/bill-native-services
2026-10-24  + 82049a70  Publish retained source-closure artifacts despite nested build ignore
2026-10-24  + e3271dd4  Mark accepted service delivery for main and record final review
2026-10-24  + 8695bbf6  Merge pull request #166 from Ahineya/codex/bill-native-services
2026-10-24  + b1272a4a  Use Mini boot-session UUID with guarded legacy migration
2026-10-24  ~ 56044256  Compose Graphite apps through native Wayland seat and window policy
2026-10-24  + 5be4da7c  Document guarded Mini identity cutover and read-only evidence
2026-10-24  ~ 5594cbbc  Keep the keyboard capacity adaptation in the verified patch format
2026-10-24  ~ 4b94f146  Resolve upstream layout aliases and place mapped windows from real geometry
2026-10-24  + 33405360  Reestablish Mini migration durability on retries
2026-10-24  ~ d17784dd  Complete scene-surface software dependencies for the real compositor
2026-10-24  ~ 4f19a8ab  Assign runtime radio controller FD creation contract
2026-10-24  ~ f4519b32  Assign runtime radio controller FD creation contract
2026-10-24  + f9fc9f2d  Record actual Mini migration sync failure and retry evidence
2026-10-24  ~ 2b5be0e2  Add native runtime Wi-Fi profile and credential policy
2026-10-24  + 0c7e0252  Merge pull request #173 from Ahineya/codex/gaylord-mini-boot-identity
2026-10-24  ~ 8e12cc20  Wait for real initial configure and preserve resize/input stream ordering
2026-10-24  ~ d911f738  Map the read-only keyboard descriptor through native shared backing
2026-10-24  + 36821ca5  Record production Mini identity cutover and per-host helper paths
2026-10-24  + d4a1affd  Merge pull request #174 from Ahineya/codex/gaylord-mini-cutover-receipt
2026-10-24  ~ 983e98f5  Observe actual PS2 transitions in the composed desktop campaign
2026-10-24  + 083f422a  Select HP startup ownership explicitly and bind observers to its manifest
2026-10-24  ~ 40609f10  Record actual two-app native compositor interaction and recovery evidence
2026-10-24  + a26161ed  Keep managed HP Telnet eligible through delayed radio startup
2026-10-24  ~ 8314d72e  Compose native runtime Wi-Fi control and volatile static-profile services
2026-10-24  + 3e415d78  Make project guidance concise and keep raw validation artifacts out of Git
2026-10-24  + 1b8e0ca8  Record managed HP startup policy component evidence
2026-10-24  + f283f722  Merge remote-tracking branch 'origin/main' into codex/frank-hp-managed-candidate
2026-10-24  + 78173e3e  Check integrated timer and signal sources; retire consumed patches
2026-10-24  ~ ea25bbe6  Add exact-source native runtime Wi-Fi absent-device acceptance
2026-10-24  + b6ce683c  Archive generated validation output and retain compact retrieval receipts
2026-10-24  + 21279087  Merge pull request #180 from Ahineya/codex/john-integrated-checks176
2026-10-24  ~ e3757456  Give the native Wi-Fi CLI payload its own link identity
2026-10-24  + 2914707d  Merge pull request #179 from Ahineya/codex/elizabeth-lean-project-guide
2026-10-24  + adbc6f10  Reject renamed generated dependency collections in documentation
2026-10-24  + 323592ac  Include renamed-manifest prevention in the compact cleanup record
2026-10-24  + 10d4afe7  Merge remote-tracking branch 'origin/main' into codex/gaylord-evidence-hygiene
2026-10-24  + b12fa25c  Use the new canonical validation policy without duplicate guidance
2026-10-24  ~ 8da9aa2d  Keep Wi-Fi stop within the supervisor timeout contract
2026-10-24  + 9b59e70e  Merge remote-tracking branch 'origin/main' into codex/frank-hp-managed-candidate
2026-10-24  + 2e0eb518  Merge pull request #175 from Ahineya/codex/frank-hp-managed-candidate
2026-10-24  + 28bbd6c6  Keep legitimate JSON receipts and source contracts publishable
2026-10-24  ~ 7bcafb9a  Defer Wi-Fi allocation and reclamation to the kernel dispatcher
2026-10-24  ~ 2643e587  Exercise real protocol retirement and retain failed drains safely
2026-10-24  ~ fc9cdd15  Separate native process execution, syscall, boot and diagnostic modules
2026-10-24  ~ 60815869  Create validated private Wi-Fi profiles through standard input
2026-10-24  ~ 92feb5db  Record native runtime Wi-Fi control acceptance and remaining gates
2026-10-24  + 9e899d9e  Add delivery focus to contributor rules and a Claude Code entry point
2026-10-24  + 0e0d3660  Merge remote-tracking branch 'origin/main' into codex/gaylord-evidence-hygiene
2026-10-24  + 6f76fcdd  Preserve new HP startup logs before applying publication guard
2026-10-24  + 51596b6c  Allow requested and required documentation under delivery focus
2026-10-24  + f2a7d9d5  Keep delivery focus to coherent outcomes and poll mail at work boundaries
2026-10-24  + ba583484  Add a manual polling mail route and register Claude
2026-10-24  + a2d7fd9b  Merge pull request #184 from Ahineya/claude/repo-overview-assessment-206279
2026-10-24  + 27dd8e44  Merge pull request #185 from Ahineya/claude/mail-manual-route
2026-10-24  + 4078bd31  Merge pull request #181 from Ahineya/codex/gaylord-evidence-hygiene
2026-10-24  ~ 0fdd6fb2  Separate pointer-only resync from keyboard-focus resync
2026-10-24  ~ 3a0daa9d  Cancel a broken pointer grab instead of releasing it into a click
2026-10-24  ~ b2958c7c  Build the desktop's host keyboard tools on macOS
2026-10-24  ~ c1cbfa6b  Merge remote-tracking branch 'origin/main' into claude/native-desktop
2026-10-24  + 5cb036aa  Archive historical receipts and untrack early crew mail
2026-10-24  ~ 013172a7  Run the FuseDE shell natively on layer-shell and foreign-toplevel
2026-10-24  ~ d3cb30fb  Check the native shell end to end in QEMU
2026-10-24  + 6fadb52e  Merge pull request #186 from Ahineya/codex/elizabeth-receipt-cleanup
2026-10-24  ~ 8fceaf31  Make the FuseDE application catalog native-only
2026-10-24  ~ 4395332e  Merge remote-tracking branch 'origin/main' into codex/elizabeth-desktop-integration
2026-10-24  ~ 50cad3e8  Finalize native desktop lifecycle and preserve historical evidence
2026-10-24  ~ c440c7e1  Complete resize against the final configure serial
2026-10-24  + 421cd7e6  Add native FuseDE desktop composition
2026-10-24  ~ 3db09d4e  Start FuseDE in graphical QEMU launches with console recovery
2026-10-24  ~ 92f16aa8  Point the short try-it guide at the new desktop session
2026-10-24  + e494030b  Launch FuseDE by default in graphical QEMU (#188)
2026-10-24  ~ 955fa2cd  Retain distinct desktop dependency license notices
2026-10-24  + 4e579d3e  Retain distinct desktop dependency license notices (#189)
2026-10-25  ~ 7c912bec  Install the one canonical catalog in the native desktop
2026-10-25  ~ 2ce85292  Retire crew-based contributor workflow in favor of direct tasks
2026-10-25  + 493c39be  Retire crew-based contributor workflow in favor of direct tasks (#191)
2026-10-25  ~ dba7840b  Parse catalog entries like the guest before guarding packaged programs
2026-10-25  ~ 4023d6da  Draw server-side Graphite window frames in FuseDE
2026-10-25  ~ 986581e3  Track title font in desktop cache and test cancelled frame controls
2026-10-25  + 567656f5  Draw server-side Graphite window frames in FuseDE (#192)
2026-10-25  ~ 52df2da0  Store empty boot image sectors sparsely
2026-10-25  + bc3c55a9  Store empty boot image sectors sparsely (#193)
2026-10-25  ~ 7655fd7c  Build native macOS game bundles with the Puzzles launcher
2026-10-25  ~ b3c459f1  Store pinned SDL adaptations without whitespace-only patch context
2026-10-25  + 8c53e942  Build Klotski, Kolf and Puzzles as native Mac apps (#194)
2026-10-25  ~ 5a099210  Scroll the Puzzles launcher viewport with precise touchpad input
2026-10-25  + fdcf323b  Scroll the Puzzles launcher viewport with precise touchpad input (#195)
2026-10-25  ~ 00f143fe  Honor macOS natural scrolling in native game windows
2026-10-25  + 8172bab5  Honor macOS natural scrolling in native game windows (#196)
2026-10-27  ~ c6f72a00  Include complete original rules in every puzzle help screen
2026-10-27  + 892acb3d  Include complete original rules in every puzzle help screen (#197)
````

</details>

<details>
<summary>Riplix · 2026-11 · 2 commits</summary>

````text
2026-11-18  ~ 5cd06d78  Freeze the in-tree RFL compiler after standalone extraction
2026-11-18  + 075eb02f  Freeze the in-tree RFL compiler after standalone extraction (#198)
````

</details>

# Continuation, November 18 to December 10, 2026

The first archive ends where Riplix froze its copy of RFL. This part follows the language out of the door, into a JavaScript engine, a museum and a computer with three keys.

**Extent.** Three repositories. Standalone RFL has 539 reachable commits, 452 of them on `main` at `aef46214`. The rest are on local branches, and two are the halves of a stash. The museum, `themike`, has 141 commits, all on `main` at `8c8fee6f`. Braintease has 38 commits after [b4b1c7db](https://github.com/Ahineya/braintease/commit/b4b1c7db512ff905a1971f166802a0713ee4974f), up to `e64bd434`. Times are Git author times with the recorded offset, which is +01:00 throughout. Links go to GitHub when the commit is an ancestor of the locally recorded `origin/main`. A bare hash exists only in the local checkout: `themike` has no remote, and the new Braintease commits and many RFL branches were not pushed when this was written. Later on December 10, Mike's branch was merged and all three repositories were pushed. The marks, links and bare hashes below still describe the snapshot. Remotes were not refreshed for it and no programs were run. Percentages, timings and hardware results are the repositories' own records of their runs. There is no directory concordance for these repositories.

**Extended the same evening.** [AhiBasic](#ahibasic-the-other-beginning) and [the rest of December 10](#the-rest-of-december-10) were added at 22:30, when Braintease stood at `73bbf978`, the museum at `4f8e3606` and AhiBasic at `1a1cb844`. AhiBasic has no remote. Links in those two sections point to what the recorded `origin/main` had at that moment. The hosted Ripple I's own test and the AIM-65 Brainfuck were run for this addition. Everything else in it is, as before, the repositories' record.

**Reading routes** — [Chronology](#chronology-of-the-continuation) · [Standalone RFL](#standalone-rfl) · [Jerk the Ripper](#jerk-the-ripper) · [Mischievous Mike](#mischievous-mike) · [Old machines on new firmware](#old-machines-on-new-firmware) · [The museum](#the-museum) · [Ripple I](#ripple-i-one-evening) · [AhiBasic](#ahibasic-the-other-beginning) · [The rest of December 10](#the-rest-of-december-10) · [Threads](#threads) · [The Institute's record](#the-institutes-record-against-the-clock) · [Commit register](#commit-register-of-the-continuation).

## Chronology of the continuation

| Period | What changed | Milestones |
| --- | --- | --- |
| November 18 | RFL and Commander left Riplix as a repository with no Git parent: 340 files, taken from Riplix `892acb3d`. The message names what stayed behind: RCC, RVM, C16, the old browser backend and the retired operating systems. | [a4feb83a](https://github.com/Ahineya/rfl/commit/a4feb83af7f763e7541af74f6259fa26cab152e3) |
| November 19 | Operators, pipelines and pattern matching were tried out on two subjects: a 440 Hz sine wave and Brainfuck. By midnight Brainfuck ran as overloaded operators, as a monad, as a macro, in the type checker and without an operating system. | [46e58183](https://github.com/Ahineya/rfl/commit/46e58183e1633851e0cee0bc54aee6bd63e6e289) · [bd98792c](https://github.com/Ahineya/rfl/commit/bd98792c021d735ad29555abb5e5294c16889d29) · [17086982](https://github.com/Ahineya/rfl/commit/170869820fc25f3406a202b0d7c4ce524300adbf) · [50a86f04](https://github.com/Ahineya/rfl/commit/50a86f04c9f9081c2368c06afc426dd0565a1c54) · [042dc8ff](https://github.com/Ahineya/rfl/commit/042dc8ff71d4b6972ab9cc692871faf0883b3883) |
| November 20 | 189 commits in one day, counting all branches. The QuickJS port began at 01:46 and passed the complete pinned QuickJS suite at 12:42. The first Test262 slice was complete at 20:34. A wider run at 21:13 put the engine back at 53.28%. | [b5b8518c](https://github.com/Ahineya/rfl/commit/b5b8518ccb802227d2320cf4779470b7b86d8f10) · [a3043e39](https://github.com/Ahineya/rfl/commit/a3043e3900b08366f54109dc01afd401cac8adfd) · [860131c9](https://github.com/Ahineya/rfl/commit/860131c99e471d028e70eca8aa848881580a5023) · [7499aef7](https://github.com/Ahineya/rfl/commit/7499aef7d4bedc0844a3d07da67a2a323e375e83) |
| November 21 | The ES2025 scripts were complete at 07:10 and the modules at 16:58. The Rod appeared at 20:50. Mischievous Mike booted at 04:52 and was assembling his own assembler before midnight. | [18ce5da8](https://github.com/Ahineya/rfl/commit/18ce5da8b52eba257404bed460b1fa38f9174160) · [ca3eec1a](https://github.com/Ahineya/rfl/commit/ca3eec1a8c0510da49726f644e72590e89ce385e) · [0997a902](https://github.com/Ahineya/rfl/commit/0997a902cfb1747587962cffbe0317f80ceadfee) · [c9e362d5](https://github.com/Ahineya/rfl/commit/c9e362d52e5d35ff5e4f684cf4168639c9244d40) · [0e7bdde0](https://github.com/Ahineya/rfl/commit/0e7bdde0d30d5d5490855b112cad8189153660fe) |
| November 22 | An Oberon compiler compiled itself inside Mike's machine at 03:15. The museum's repository began at 05:33. That evening it could boot a Quadra 800. | `c4d8a6de` · `c144a417` · `2fd9a212` |
| November 23–24 | Mikuseum moved from a Mac window to its own Ubuntu session. System 7.5.3 booted from UEFI. Mike's last recorded commit gave him build retries. | `c65e4bdd` · `1dca2015` · [6675632f](https://github.com/Ahineya/rfl/commit/6675632f5aaa1bde6540c932d55deb461d6dd8b2) · `47bea019` |
| December 3–4 | The gallery gained Apple DOS, ProDOS, three early Unix systems and ITS. | `12ac6f31` · `2aae8068` · `80054808` · `1eee41f3` |
| December 6–9 | The single-board and front-panel machines arrived: AIM-65, KIM-1, Altair 8800, with a BBC Micro and a Commodore 64. RFL's experiments received descriptive folder names. | `9924d13d` · `0314c399` · `2f812004` · `015d1536` |
| December 9–10 | Braintease resumed after 48 days. A resident monitor booted at 18:24. By 01:56 the machine had a front panel, a cassette recorder, a place in the museum and a 230-page manual. At 02:17 rOS was forked for its successor. | `e7f9ffa2` · `c54618c1` · `460f9940` · `c162b694` · `e64bd434` |
| December 10, the rest of it | Ripple II learned to make its own programs, in assembly, BASIC and Oberon. By 21:52 it could also be a Ripple I. Half an hour later the AIM-65 had Brainfuck. | `26bc344b` · `dabaa181` · `3718b2fd` · `8d56acb5` · `36e5a347` · `73bbf978` · `4f8e3606` |

### How the descendants multiplied

```mermaid
flowchart TD
  RIP["Riplix, frozen RFL"] --> RFL["Standalone RFL"]
  RFL --> QJS["JavaScript engine in RFL"]
  QJS --> ROD["The Rod"]
  RFL --> BF["Thirteen Brainfuck projects"]
  RFL --> MM["Mischievous Mike"]
  RFL --> UEFI["Atari GEM and System 7 on UEFI"]
  MM -->|"its CRT"| MIKU["Mikuseum"]
  RFL -->|"its language"| MIKU
  BT["Braintease: RVM and rOS"] --> R1["Ripple I"]
  R1 --> MIKU
  BT --> R2["Ripple II"]
  R1 -->|"its cassettes"| R2
  AB["AhiBasic"] -->|"its language"| R2
  R2 -->|"its BASIC, on tape"| R1
  R2 ==>|"runs the whole machine"| R1
```

## Standalone RFL

The catalogue written on December 8 describes the compiler, seven applications, 38 experiments and the libraries underneath. It was written because the folder names had stopped helping. A companion index maps every historical name to its current path. `PROJECTS.md` and `HISTORICAL-NAMES.md` are in four commits that the recorded remote does not have yet, so the local files are the evidence: `015d1536` · `b0bdcebc` · `8c5037d9`. The last of the four restored one name: `aef46214`.

### Eight commands, too many interpreters

That is the title of a field article kept on a branch, `c4d18834`. Its premise is that Brainfuck is small enough to be a ruler. Whenever the language gained something, the same eight commands measured it.

| Historical name | What it proved | First appearance |
| --- | --- | --- |
| **Kaki Papi** | The program is written as overloaded RFL operators. | [3bd77f08](https://github.com/Ahineya/rfl/commit/3bd77f084305108505b9ab01de65787307719e77) |
| **Foopoo Voodoo** | The interpreter is a state transformer. Nine later commits that evening name it. | [17086982](https://github.com/Ahineya/rfl/commit/170869820fc25f3406a202b0d7c4ce524300adbf) |
| **Bzzt-Fzzt** | A native interpreter, which booted without an operating system 41 minutes after its first commit. A serial prompt and an ARM64 version followed. | [6cf8553b](https://github.com/Ahineya/rfl/commit/6cf8553b545bfa2c104a4df2fa88f7b5bd176326) · [4ecad95a](https://github.com/Ahineya/rfl/commit/4ecad95a934896a424dd27e482986cbcc39ea5fa) · [bd19304e](https://github.com/Ahineya/rfl/commit/bd19304e6096e3254948e0b54c0513130be115ae) |
| **Typoon Typhoon** | The type checker executes the program. The resulting type contains the output. | [50a86f04](https://github.com/Ahineya/rfl/commit/50a86f04c9f9081c2368c06afc426dd0565a1c54) |
| **Machu-Peepchu** | A procedural macro compiles Brainfuck during expansion. | [f218d824](https://github.com/Ahineya/rfl/commit/f218d824cb9358f8d2aac9fdb9ec9a1afef2b3be) |
| **Chompy-Wompy** | One instruction loop, with the tape and the input and output supplied as traits. | [c5ab9483](https://github.com/Ahineya/rfl/commit/c5ab9483dbe068da07107d505edcb3e78bdb7198) |
| **Glowy-Blowy** | Batches on the GPU, through Metal and later SDL3. | [c52e46ef](https://github.com/Ahineya/rfl/commit/c52e46ef942fdcbd19ac97d24a477bbc628b1d60) · [70f78555](https://github.com/Ahineya/rfl/commit/70f78555f1d5d8f1fe9bb723a284c1b8027ebaf9) |
| **Scribbly-Wibbly** | Handwritten commands, recognised by a classifier trained in RFL. | [7867ba35](https://github.com/Ahineya/rfl/commit/7867ba3548a099bd80d1891e04267ddd7e7ca377) |
| **Poopsville** | A debugger that can step backwards, with Vim controls. | [f2b663c7](https://github.com/Ahineya/rfl/commit/f2b663c7bf5659dd76756c58a3415d438afafa5a) |
| **Simulacra-2** | An optimiser written with pattern rewriting. | [c265ca0a](https://github.com/Ahineya/rfl/commit/c265ca0a29eee3bd542fb00be68bcd2f2df58db2) |
| **Brainfuck Notebook** | A web application with accounts, SQLite and isolated workers. | [830bc1e5](https://github.com/Ahineya/rfl/commit/830bc1e5e2114472e28761bb4319d98a1f5a9680) |
| **Gasoline Rush** | A Befunge program, built by an RFL macro, interprets Brainfuck. | [aa1d8201](https://github.com/Ahineya/rfl/commit/aa1d8201fe2902e972f764565fa8cbe2bda59275) |
| **Asspyrine Chompy** | Chompy-Wompy's engine in a browser. | [c58e8dfb](https://github.com/Ahineya/rfl/commit/c58e8dfb060fd86fb90affe67f339174d9114143) for the runtime |

### Light, sound and algebra

| Project | History and relationship | First appearance |
| --- | --- | --- |
| **Foost** | Began as one second of sine and a WAV file. Became a modular rack with live cables, 26 module families after Mutable Instruments, and signal equations for describing them. Its history exists twice: as commits, and as an "operator's journal" written like a 1996 strategy guide. | [46e58183](https://github.com/Ahineya/rfl/commit/46e58183e1633851e0cee0bc54aee6bd63e6e289) · [5c8135b6](https://github.com/Ahineya/rfl/commit/5c8135b694e1150b2d9da744d3f0c9e3490df310) · `a0f2168d` |
| **Lacquer** | A step-sequencer synth with an AppKit panel. | [13e77a82](https://github.com/Ahineya/rfl/commit/13e77a82102e06d5cda47b4b7d7ee89d4dc32a0c) |
| **Metal experiments** | Dither-Twister, Bouncy-Flouncy, Grainy-Brainy, Swishy-Fishy, Fuzzy-Wuzzy, Hex-Trek and Grave-Signal all first appeared on November 20. | [b69540a8](https://github.com/Ahineya/rfl/commit/b69540a85d21b28d7fca2827dc857be38ebe0092) · [2615626c](https://github.com/Ahineya/rfl/commit/2615626c3173c555865a3479ab944ffa8b3a89ee) · [5e05a936](https://github.com/Ahineya/rfl/commit/5e05a936abda027f7d04777aa32409360069303e) · [abdc7457](https://github.com/Ahineya/rfl/commit/abdc7457088649a3f1e45ed97e8dd855486fa0ec) · [1ae9ca55](https://github.com/Ahineya/rfl/commit/1ae9ca55677a5c4ce9ce6933eecd8cd55c178ffa) · [117fd89f](https://github.com/Ahineya/rfl/commit/117fd89f64827767842d6825210ecb9745ab95d7) · [65ae5159](https://github.com/Ahineya/rfl/commit/65ae5159f8f4257a12f2ab4ffa23b5e0a638c6ee) |
| **Shooply** | Translates one shader source for Metal and the browser, so that Hex-Trek could be played in both. Its history was told on a branch as a vampire western. | [d706861e](https://github.com/Ahineya/rfl/commit/d706861e8384e838ae888d263223e050808ff523) · [2a1294d8](https://github.com/Ahineya/rfl/commit/2a1294d8972c5cea71288038fe2d5f139f31d4a5) · `51d0e895` |
| **Asspyrine** | The browser runtime. TodoMVC, first written for Braintease's browser backend, was restored on it. | [c58e8dfb](https://github.com/Ahineya/rfl/commit/c58e8dfb060fd86fb90affe67f339174d9114143) · [5386c449](https://github.com/Ahineya/rfl/commit/5386c449db607da77c3050f71060b7d6a5758923) |
| **GoldFairy** | Typed symbolic algebra. A notebook about a character called Mira derives a solver and recovers missing sensor readings with it. | [ef88085e](https://github.com/Ahineya/rfl/commit/ef88085e0faff1e8f3b0e2b51cdfff7ddd62e301) · [c278eac3](https://github.com/Ahineya/rfl/commit/c278eac3d6247134e1da6464b1320f9c2d931a6b) · [2c933b5d](https://github.com/Ahineya/rfl/commit/2c933b5dfcaaf52d80c68ba05c1383ace5deb2f8) |
| **Simulacra** | The matching experiments, inspired by Syma, whose C16 port is in the first archive. | [1eec0d5d](https://github.com/Ahineya/rfl/commit/1eec0d5d2228687c964255656196a9fa77589578) · [d606d3c4](https://github.com/Ahineya/rfl/commit/d606d3c4073fcfb0c6514f68fdcb634abaf8c5c2) |
| **Mushy-Bushy** | Code golf. New `for`, `if` and ternary syntax followed within 75 minutes. | [e844cbbf](https://github.com/Ahineya/rfl/commit/e844cbbfdbf6ca3d8ab09eb02a31216ba8655310) · [18e736ef](https://github.com/Ahineya/rfl/commit/18e736effc4f4b7c9331ef26cc874047227cd58b) · [04c9a923](https://github.com/Ahineya/rfl/commit/04c9a9234e0749f00495eaa4d1ba724a41e6bd85) |

### Jerk the Ripper

The codename is in the repository: the Rod's documentation calls it "the JavaScript app host for Jerk the Ripper". Underneath is a port of QuickJS written in RFL, compared at every step with the original C engine. The scores below come from the commits themselves. They measure different scopes, so the numbers go down whenever the question gets larger.

| November | Scope | RFL | QuickJS 2026-06-04 | Evidence |
| --- | --- | ---: | ---: | --- |
| 20, 12:42 | The complete pinned QuickJS suite | passed | | [a3043e39](https://github.com/Ahineya/rfl/commit/a3043e3900b08366f54109dc01afd401cac8adfd) |
| 20, 18:40 | First Test262 slice, 2,763 variants | 61.9% | 99.3% | [c2985bd2](https://github.com/Ahineya/rfl/commit/c2985bd23166150d4aa1956c12bf67e2a90a7803) |
| 20, 19:08 | The same slice | 83.7% | 99.3% | [34ee4099](https://github.com/Ahineya/rfl/commit/34ee409993f4a3bef6ace27c173e5a6d689dd2ce) |
| 20, 19:49 | The same slice | **92.0%** | 99.3% | [528541fa](https://github.com/Ahineya/rfl/commit/528541fa25e1931166143298f3f6c38eab088700) |
| 20, 20:34 | The same slice | 100.0% | 99.3% | [860131c9](https://github.com/Ahineya/rfl/commit/860131c99e471d028e70eca8aa848881580a5023) |
| 20, 21:13 | ES2025, 68,733 synchronous variants | **53.28%** | 99.59% | [7499aef7](https://github.com/Ahineya/rfl/commit/7499aef7d4bedc0844a3d07da67a2a323e375e83) |
| 21, 03:10 | ES2025 scripts, 78,739 variants | 94.91% | 99.60% | [332ef295](https://github.com/Ahineya/rfl/commit/332ef295d043e85932eb5014fb3d6148b1fa1638) |
| 21, 06:01 | The same, after replaying timeouts | 99.97% | 99.60% | [a88e4178](https://github.com/Ahineya/rfl/commit/a88e417858a284c2da01a0483cec77a56846987b) |
| 21, 07:10 | The same, after replaying timeouts | 100% | 99.60% | [18ce5da8](https://github.com/Ahineya/rfl/commit/18ce5da8b52eba257404bed460b1fa38f9174160) |
| 21, 16:58 | ES2025 with modules, 79,426 variants, projected | 100% | 99.58% | [ca3eec1a](https://github.com/Ahineya/rfl/commit/ca3eec1a8c0510da49726f644e72590e89ce385e) |

Read the last line with its conditions. It adds a new module run to the earlier script results. The scope leaves out ECMA-402, the staging tests and features later than ES2025. "After replay" means that tests which ran out of time in parallel were given longer on their own.

**Project Speedster** is the other half of the story. It compares speed with the C engine and says plainly where it loses: at its first report, closure calls took 11.64 times as long. The work that followed went as much into the RFL compiler as into the engine. [9949425c](https://github.com/Ahineya/rfl/commit/9949425cedb4fec69aa05196886be9e1ebdc4dc1) · [04b8fd5c](https://github.com/Ahineya/rfl/commit/04b8fd5c1d5b2e5f59091030b047a929becfa8f8)

### The Rod

The host arrived at 20:50 on November 21, about four hours after the module work. It was not a new engine but a loader, a scheduler and a packager around the one that now passed. It could turn a locked npm project into one native executable. In the next four hours it ran published software that knew nothing about it.

| What it ran | Evidence |
| --- | --- |
| A pnpm-locked module with a timer | [0997a902](https://github.com/Ahineya/rfl/commit/0997a902cfb1747587962cffbe0317f80ceadfee) |
| Hono, over RFL's own HTTP server | [b1c4983f](https://github.com/Ahineya/rfl/commit/b1c4983f984698743642e5a9ee377aa66433cfa0) |
| A Brainfuck playground in JavaScript | [353eb38a](https://github.com/Ahineya/rfl/commit/353eb38ad3711638493e7fc8fefafe1d236f5775) |
| Existing `node:http` servers, then CommonJS packages | [81fb10e0](https://github.com/Ahineya/rfl/commit/81fb10e007828c842ceedc7ab34899ae3125b6e8) · [a8f28763](https://github.com/Ahineya/rfl/commit/a8f28763f615fdc9dfb32a34c481e6b1526803e2) |
| An Express application, unchanged | [c580ae08](https://github.com/Ahineya/rfl/commit/c580ae08dd77e08b7d70967f93e5e253ca79768c) |
| The published JSON Server, Prettier and csvtojson command-line tools | [215db9f8](https://github.com/Ahineya/rfl/commit/215db9f84e147654f3f0c5f18976f450c791ba27) · [15f00dfb](https://github.com/Ahineya/rfl/commit/15f00dfbf470edc0ee768b5e45693d371f336595) · [5bff9409](https://github.com/Ahineya/rfl/commit/5bff94090aa9588fae8ed0be8001b88527a96bf4) |

## Mischievous Mike

Mike is a program, a machine and a character. "Mike wanted to escape the basics," says his README. He is an ARM64 computer in QEMU that starts with a Forth written in RFL, shown on a Mac through a simulated tube. The rules were written down on the first day: what Mike uses, Mike builds, inside the running machine, with the tools he already has. [c9e362d5](https://github.com/Ahineya/rfl/commit/c9e362d52e5d35ff5e4f684cf4168639c9244d40) · [73311e95](https://github.com/Ahineya/rfl/commit/73311e9545851f6ed21606cce989e62c7d8dce4f)

| Step | What Mike could do afterwards | Evidence |
| --- | --- | --- |
| First boot | Share a Forth prompt that can be checkpointed and replayed. | [c9e362d5](https://github.com/Ahineya/rfl/commit/c9e362d52e5d35ff5e4f684cf4168639c9244d40) |
| Native boot | Boot his successor, Mike3, from the running guest. | [b3fb32b5](https://github.com/Ahineya/rfl/commit/b3fb32b5ec75f76995c91c9998f08dbb33fbd59a) |
| BASIC | Paint a sunset through the terminal. | [5fe19afc](https://github.com/Ahineya/rfl/commit/5fe19afcfc6d6282d9c0977b6ed3ff55eff347d8) |
| First native program | Two machine words, typed in as hexadecimal. The documented session ends with `Exit status 42`. | [91acf3d0](https://github.com/Ahineya/rfl/commit/91acf3d03377ca7328c970bb866909c5eb0d2f06) |
| Assembler | Assemble the assembler. | [0e7bdde0](https://github.com/Ahineya/rfl/commit/0e7bdde0d30d5d5490855b112cad8189153660fe) |
| Oberon | Bootstrap a first compiler, and an hour and forty minutes later one that writes ARM64 binaries. | [0b9bcc68](https://github.com/Ahineya/rfl/commit/0b9bcc687457b1df7444e3f636b61e8a17a87c3a) · `09bd2d1a` |
| Self-hosting | Compile the Oberon compiler with itself. The plan records that two generations matched byte for byte. | `c4d8a6de` |
| His own system | A BIOS and file services in Oberon, then a cold boot into an Oberon shell. | `d1c9a2ae` · `5801e072` · `63dcb521` |
| A life | A game, a disk magazine called *Escape the Basics*, and an adventure, *The Unlit Sky*, which the player can edit. | `ea44b6a4` · `1a68df29` · `55a9fa63` |
| Multitasking | Jobs that take turns on a timer, then compiling in the background while he edits. | `781561fc` · `557e5655` |
| Last entry | Retry a failed build from the shell. | `47bea019` |

At the snapshot, `main` had only the beginning of this. It stopped at [86b10429](https://github.com/Ahineya/rfl/commit/86b104295f0e96e54143a0d093648ee55052f224), with the program disk and a recovery boot. The next 67 commits, from `5cb13418` to `47bea019`, form one unbroken line of local branches. Self-hosting, the Oberon system, the magazine and the adventure were all in it, and anyone who read only `main` would have thought that Mike never escaped.

**He did.** Writing this archive brought the branch to light, and the author asked for "poor mike" to be merged. He reached `main` on December 10, 2026, seventeen days after his last commit, without a conflict and with his acceptance tests passing. [7f0f8f91](https://github.com/Ahineya/rfl/commit/7f0f8f9)

## Old machines on new firmware

On November 23 the freestanding work met real old software. The order matters: the Atari program went first, because it was small.

| Project | What the record shows | Evidence |
| --- | --- | --- |
| **Atari GEM** | One rectangle program, then the published Fontdisp application. Musashi executes the 68000 instructions and RFL answers the GEM calls. | [3090078e](https://github.com/Ahineya/rfl/commit/3090078e3acf1e89f41bfe1067e8524098579981) · [f671602b](https://github.com/Ahineya/rfl/commit/f671602bcc0fd9c4c259f3b8de1baade8bd12713) |
| **System 7.5.3** | A Quadra 800 ROM and Basilisk II's interpreted 68040 on x86-64 UEFI. Finder, SimpleText, shutdown, restart and a saved document were checked in QEMU. | [6675632f](https://github.com/Ahineya/rfl/commit/6675632f5aaa1bde6540c932d55deb461d6dd8b2) · [afc439a0](https://github.com/Ahineya/rfl/commit/afc439a09dcfc2e262eb328096e2a4847537a1f3) · [4f90c76d](https://github.com/Ahineya/rfl/commit/4f90c76d4feab43951a03cc9af17f98aef0d3deb) |
| **The same, on the HP Envy** | Its README records a physical boot from a USB stick. Display scaling and a touch probe came out of it. Raw multi-touch was decoded and replayed, with no finger on the panel during the Linux capture. | [afdec599](https://github.com/Ahineya/rfl/commit/afdec599f4592d154f0816a97d90ae18ce430664) · [66848ff3](https://github.com/Ahineya/rfl/commit/66848ff3645bb30ae940c3020ea48749fa9d975c) · [83e6481f](https://github.com/Ahineya/rfl/commit/83e6481f07922870f6bffc2f5e4bba62c5f0278b) |
| **Touch keyboard** | First a preview drawn by the host, then a real 68k application built for the Mac Toolbox. | [3a2208fe](https://github.com/Ahineya/rfl/commit/3a2208fed21ffd4975972a0e4049f0421de8b0c0) · [96d1beb9](https://github.com/Ahineya/rfl/commit/96d1beb9899263e6ea4d1a8d711eaf389e8cf76d) |

The trip is also told as a space opera in six transmissions. Its first lines are a fair description of its method: "The crew is fictional. The boots happened." [13b4fcea](https://github.com/Ahineya/rfl/commit/13b4fcea16e64e2520c626d4ff90fcd913b1d9a9)

The HP Envy is the same model that closes the first archive. There it had booted Riplix, joined the Wi-Fi and lost its connection. The museum's plan for the machine removes the Riplix partition. `1dca2015`

## The museum

The first commit, at 05:33 on November 22, calls it **The Mike**: "an RFL project for an interactive museum of computers that boot". Seventy minutes later the README says **Mikuseum**. The program inside is still called `the-mike`. The CRT was taken from Mischievous Mike. The name looks like *Mike* and *museum* run together. No document says so, and this sentence is an inference. `c144a417` · `80e73e78`

| Phase | What changed | Evidence |
| --- | --- | --- |
| A window on a Mac | PC-MOS/386 as the first exhibit, with the keyboard shared between a visitor and an agent. | `78070502` · `80e73e78` |
| The Field Guide | A resident agent with its own tools. It learned to fetch disks, read the screen, aim the mouse and write the museum's history cards. | `b24b8741` · `0a8a169d` · `38e13a88` |
| More kinds of machine | Quadra 800, Bochs recipes, classic Mac disk conversion, reusable disk templates. | `2fd9a212` · `5efab0b7` · `12e4110d` · `f32ee064` |
| Mikuseum OS | A GTK gallery on Ubuntu, then a session of its own with a splash screen, trial boots and rollback. | `4919e322` · `1dca2015` · `9f54beac` |
| Machines without a screen | Paper, lamps, keypads, cassettes and an operator's notebook beside them. | `2aae8068` · `9924d13d` · `64ff7467` |

### Exhibits in order of arrival

| Arrived | Exhibit | Evidence |
| --- | --- | --- |
| November 22 | PC-MOS/386 4.10 | `80e73e78` |
| November 22 | Macintosh Quadra 800 | `2fd9a212` |
| November 24 | HP Visualize B160L | `204c7e81` |
| December 4 | Apple II Plus with DOS 3.3, then ProDOS | `12ac6f31` · `dadde266` |
| December 4 | CERN WorldWideWeb on the NeXT, written up with steps to reproduce | `5d165177` |
| December 4 | PDP-7 Unix, PDP-11 Unix of June 1972, Fourth Edition Unix | `2aae8068` · `84193700` · `80054808` |
| December 4 | MIT ITS on a KS10 | `1eee41f3` |
| December 6 | Rockwell AIM-65, with its printer | `9924d13d` |
| December 8 | MOS KIM-1, first with its keypad, then a teletype | `0314c399` · `7242a2c2` |
| December 8 | BBC Micro Model B and Commodore 64 | `f15f0e98` · `dd70497b` |
| December 8 | Altair 8800, switches first | `2f812004` |
| December 9 | KIM-1 Expanded Workstation | `b4e884e4` |
| December 9 | **Ripple I** | `49390168` |

The last row is the only computer in the gallery that was less than a day old.

### The handheld

On December 7 an AIM-65 ran on an M17, a small game console. The record separates what worked from what did not. BASIC started. The Lights Out cassette played audibly and the physical A button entered a digit. The console could also present itself to a Mac as a USB device. Using it as a USB *host*, for a keyboard and a thermal printer, did not work in any of the recorded arrangements, and the commits describe each failed cable. `0be97079` · `fe97c269` · `77820300` · `b2de62b3` · `fdb3e231`

## Ripple I, one evening

Braintease had been quiet since October 22. The RVM was finished, in the sense that everybody had gone to live somewhere else. Then it became the subject.

| December | What changed | Evidence |
| --- | --- | --- |
| 9, 18:24 | A resident monitor in assembly, under the name Riplix16. | `e7f9ffa2` |
| 9, 19:33–19:43 | STOP, warm reset and single steps from outside the program. | `f6ee7a19` · `a7904fdc` |
| 9, 19:59 | Banks of 64,000 addresses, the older size. | `33413a69` |
| 9, 20:53 | First draft of an owner's manual, treating the VM as a real computer. | `0a4bbb55` |
| 9, 22:07 | A specification for a front panel with three keys. The codename was replaced by **Ripple I**. | `80ec9766` |
| 9, 23:13 | The panel ran on the native RVM. Two minutes earlier, by author time, the museum's exhibit had been committed. | `c54618c1` · `49390168` |
| 10, 00:11 | Covers for the manual. | `9f42c61e` |
| 10, 00:38 | A 300-baud cassette modem, and routines in the monitor to save and load. | `460f9940` |
| 10, 01:53–01:56 | The manual typeset, then corrected by one word. | `403ba8db` · `c162b694` |
| 10, 02:17 | rOS forked into its own tree for Ripple II. Its `TAPE GET` command copies a Ripple I recording to a file on a DOS disk. | `e64bd434` |

From the first prompt to the printed manual took seven and a half hours. What made that possible took sixteen months: the processor and the disk cells date from August 2025, the mailbox from October 2026, and the rOS that moved to Ripple II from August 2026. [8f7f9214](https://github.com/Ahineya/braintease/commit/8f7f9214733e89cebeb707d10e84e1e939ee8949) · [865e363e](https://github.com/Ahineya/braintease/commit/865e363e66fd88b2a3896ef146c65115063c8db7) · [ea28cb9e](https://github.com/Ahineya/braintease/commit/ea28cb9e421bd01eadaf061720c0468dbf00b96d) · [3bd55263](https://github.com/Ahineya/braintease/commit/3bd55263a471c2bbd81dc7b8fd883a44f6013982)

Every program in the manual is run by its build, on the VM and through the monitor. The build also operates the panel and the cassette recorder, and compares its first recording with the reference tape. [book/README.md](../book/README.md)

## AhiBasic, the other beginning

AhiBasic was begun on December 2 in a repository of its own, which was not part of the first survey. Nothing in its history derives it from Braintease. Eight days later it was running on both Ripples.

| December | What changed | Evidence |
| --- | --- | --- |
| 2, 01:51 | A BASIC in TypeScript with a playground in the browser. "Sane basic dialect" followed within the hour. | `3d186aeb` · `e6eada55` |
| 2, 21:12 | Records, vectors and the example shelf. A Brainfuck interpreter is on it. | `6ff4550d` |
| 3, 00:48 | A book, whose programs are run while it is being built. The Ripple I manual was made the same way. | `7af6a972` |
| 8, 14:47 | AhiCardiac, a simulator of the cardboard computer from Bell Labs, with a book of its own. | `14c44165` |
| 8, 19:51 | A translator into the BASIC of the Rockwell AIM-65: numbered lines, two-letter variables, and a listing that a person can type in. | `1a1cb844` |

## The rest of December 10

The first version of this archive was committed at 02:58. The machine it described as a fork then had a busy day.

### A DOS that makes its own programs

| December 10 | What Ripple II could do afterwards | Evidence |
| --- | --- | --- |
| 02:41 | Run the early Ripple C collection from its disk, with BF and FORTH among the commands. | [8cb4db20](https://github.com/Ahineya/braintease/commit/8cb4db2007b090a8524cb1155c9fc57472d2aceb) |
| 03:30 | Manage files in two panels, in NC. | [11a39bcc](https://github.com/Ahineya/braintease/commit/11a39bcc43d362980fe215939828bfab2d63baae) |
| 04:03 | Edit source in Rift, from DOS or with F4. | `6013f0ee` |
| 04:35 | Assemble and link on the machine itself, with RedAs and LINK. | `26bc344b` |
| 05:31–06:03 | Run AhiBasic, written again in Ripple assembly. Half an hour later a BASIC script rebuilt the interpreter that was running it. | `7c72d2e0` · `dabaa181` |
| 06:46–07:05 | Compile Oberon modules, then local variables and control flow. | `3718b2fd` · `e2daf028` |
| 07:25–07:50 | Play Ripple Freight, a warehouse puzzle in Oberon, and then 107 SokEvo levels from a file. | `fc808ec0` · `deea3d7a` |
| 08:28 | Survive bad arithmetic and runaway recursion in guest programs. | `428caf56` |
| 18:08 | Correct a Brainfuck program at the cursor, and interrupt one that doesn't end. | `46f07abc` |

In between, at 16:05, the younger machine's BASIC went back to the older one. A Ripple I without a disk loads the same interpreter from a cassette, and the museum got the cassettes in the same minute. `8d56acb5` · `25843c3e`

### The Ripple I, inside its successor

At `C:\>`, the command `RIPPLE1` starts a complete Ripple I as an ordinary DOS program. The machine inside it runs its stock monitor, whose first version had booted 26 hours earlier. Its instructions run on the Ripple II's processor.

| December 10 | What the Ripple I could do in there | Evidence |
| --- | --- | --- |
| 20:26 | Start its monitor, load a cassette record from a DOS file, add 21 + 21, and be stopped, stepped and patched. `Q` returns to DOS. | `36e5a347` |
| 21:07 | Take interrupts and timer ticks. Boot AhiBasic from its original cassette records, load Lights Out, and save a listing as a new recording. | `ec75693e` |
| 21:52 | Draw on its text and colour screens, use a disk of its own, and set up memory maps and a user mode, with programs of its own underneath. | `73bbf978` |

**It doesn't find out.** A user program on RVM could always read which mode it was in, and that would have given the game away. The processor therefore gained one new feature bit. With it the host catches the question, and answers as a Ripple I would. [docs/arch/mmu.md](../docs/arch/mmu.md)

**The manual was the test.** All 73 assembly listings from the owner's manual were typed into the hosted monitor, each on a disposable disk. Seventy finished and agreed with the standalone machine as far as each lesson could be compared. Two are endless loops, and gave the monitor back when they were stopped. The last one asks the machine what hardware it has, and reports the hosted profile. There is no network and no audio device in there, because those stay with the outer machine. [ripple-ii/HOSTED-BOOK.md](../ripple-ii/HOSTED-BOOK.md)

**Checked for this archive.** The integration test was run once interpreted and once with the JIT, and passed both times: monitor, debug controls, interrupts, timer, AhiBasic, and a cassette saved and loaded again.

Counted from the bottom, a program in the last lesson runs under a Ripple I supervisor, which runs as a DOS program, which runs on a virtual machine, which began as a reference for a processor made of Brainfuck.

### Eight commands on a Rockwell

At 22:22, while this addition was being written, the museum's repository received a BASIC listing and a cassette. The listing is a Brainfuck interpreter for the AIM-65, forty lines long. The cassette lasts twenty seconds. Both are in `external-programs/aim65/brainfuck`. `4f8e3606`

- Loops are written with `(` and `)` in place of the square brackets.
- A line of input that ends with `&` is continued on the next one. The whole program can have 255 characters, the longest string that the BASIC can hold.
- The matching brackets are found once, before the run, and kept in a table. There are 128 cells, and loops can be 32 deep.
- Letters are printed as capitals, so "Hello World!" comes out louder than it was written.

It was run for this archive on an emulated 6502 with Rockwell's original BASIC ROM. `++++++++(>++++++++<-)>+.` printed A, the customary greeting printed `HELLO WORLD!` after fifteen seconds at the AIM's 1 MHz, and an open loop and a step off the tape were both refused politely.

AhiBasic's example shelf has had a Brainfuck interpreter since December 2. The AIM-65 translator can't carry that one over, because it uses records, growing vectors and SELECT CASE, all of which are outside what the translator supports.

## Threads

**42.** Mike's first native program returns 42. The Altair's notebook begins with "21 + 21 by hand", and its BASIC instructions suggest `PRINT 21+21`. The KIM-1's notebook teaches the same sum. The Ripple I's panel specification, its reference cassette and its manual all use the same sum, and Ripple II's README greets the visitor with `21 21 + .` in Forth. Nobody appears to have planned this, at first. [91acf3d0](https://github.com/Ahineya/rfl/commit/91acf3d03377ca7328c970bb866909c5eb0d2f06) · `64ff7467` · `0a191e5e` · `3e465394` · `8b33810f` · `e64bd434`

By evening the sum had reached the second level. Under DOS, the hosted Ripple I loads the same cassette record, runs it, and stops with 002A in its register. `36e5a347`

**The tube.** Mike's console credits its CRT treatment to Grave-Signal. The museum took the tube from Mike, and gave it to its exhibits. [65ae5159](https://github.com/Ahineya/rfl/commit/65ae5159f8f4257a12f2ab4ffa23b5e0a638c6ee) · [c9e362d5](https://github.com/Ahineya/rfl/commit/c9e362d52e5d35ff5e4f684cf4168639c9244d40) · `9eb3517f`

**The operator's notebook.** It was made for the Altair, reused for the KIM-1 and then for the Ripple I. `64ff7467` · `3e465394` · `3699b9ad`

**The cassette.** Decks were built for the AIM-65, shared with the Altair, and became the Ripple I's recorder. Ripple II reads its tapes, and a Ripple I running inside it loads and records them as files. `2cb81a24` · `defb62aa` · `2b0f764b` · `e64bd434` · `ec75693e`

**The monks.** "All Hail the Code Monk" is a commit subject from August 12, 2025, on the day of the 32-register migration. It is the earliest occurrence in Braintease, and the author confirmed in December 2026 that the joke began there. [480de524](https://github.com/Ahineya/braintease/commit/480de524ab434dac860474958d1b6ee7466e15d1)

## The Institute's record, against the clock

The Royal Institute of Unnecessary Computing keeps its own archive, recovered from conversations. Those conversations are not in any repository. This section places its dated quotations beside the commits of the same hours. A neighbour in time is not a cause. UTC times have been converted.

| The Institute says | What the repositories say |
| --- | --- |
| November 20: "I am also cooking something delicious under the codename 'jerk-the-ripper'". | The port had begun at 01:46 that night. [b5b8518c](https://github.com/Ahineya/rfl/commit/b5b8518ccb802227d2320cf4779470b7b86d8f10) |
| A few hours later: "Only 92% so far, which will feel like 60 ahahah." | At 19:49 the first Test262 slice stood at **92.0%**. At 20:34 it was complete. At 21:13 the larger run gave 53.28%, so the prediction of 60 was generous. [528541fa](https://github.com/Ahineya/rfl/commit/528541fa25e1931166143298f3f6c38eab088700) · [860131c9](https://github.com/Ahineya/rfl/commit/860131c99e471d028e70eca8aa848881580a5023) · [7499aef7](https://github.com/Ahineya/rfl/commit/7499aef7d4bedc0844a3d07da67a2a323e375e83) |
| November 21, the Great Prophecy: "ONCE THE BEAST WILL BE SLAYED". | The Beast is Test262. Its ES2025 scripts fell at 07:10 and its modules at 16:58. The hour of the prophecy is not recorded, so it can't be said how much of the Beast was left. [18ce5da8](https://github.com/Ahineya/rfl/commit/18ce5da8b52eba257404bed460b1fa38f9174160) · [ca3eec1a](https://github.com/Ahineya/rfl/commit/ca3eec1a8c0510da49726f644e72590e89ce385e) |
| Later that day: "STAGE TWO IS DONE AND WORKING", and the Rod is announced. | The Rod's first commit is at 20:50. [0997a902](https://github.com/Ahineya/rfl/commit/0997a902cfb1747587962cffbe0317f80ceadfee) |
| November 22, 00:44 local time: the Eagle produces the Egg. | At 00:31 Mike received recoverable files. At 00:47 he booted into recovery. The repositories contain no egg. [416ddea7](https://github.com/Ahineya/rfl/commit/416ddea7220630fd475f9216d78d4271dddb1a95) · [5ce22324](https://github.com/Ahineya/rfl/commit/5ce2232424449dc7ac7c35c0fa925f009d551488) |
| November 22, 20:49 local time: the permanent cast is accepted, with Mike the Sysadmin. | At 20:46 the other Mike's compiler learned records, and the museum gave its guests Ethernet. Nothing identifies the two Mikes with each other. `a9819f33` · `938f0605` |

The Egg remains unexplained. On the evidence, the gates of Hell were opened by a module loader.

## Commit register of the continuation

Every commit reachable from the local refs, once per repository. In RFL, + marks ancestors of `main` and ~ marks everything else.

<details>
<summary>Standalone RFL · 2026-11 · 535 commits</summary>

````text
2026-11-18 20:42  + a4feb83a  Extract modern RFL and Commander into a standalone native toolchain
2026-11-18 20:45  + 5204990c  Ignore native compiler outputs beside source files
2026-11-18 21:17  + 1a70ef0e  Native macro
2026-11-19 10:55  + 199923b7  Make vector methods discoverable and show lambda type hints
2026-11-19 12:47  + b77dc19a  Support shared element borrows in for loops
2026-11-19 12:55  + 17525128  Add consuming vector iteration
2026-11-19 13:26  + 07cd81a2  Infer ownership transfers in by-value contexts
2026-11-19 13:50  + b425ce2b  Support symbolic methods and infix calls
2026-11-19 13:58  + 5986ae66  Allow custom operators as free functions
2026-11-19 14:19  + 46e58183  Generate a sine wave with a separate WAV writer
2026-11-19 14:19  ~ 73835f3a  Generate a sine wave with a separate WAV writer
2026-11-19 14:21  + ff8e4641  Support partial application and calling expressions
2026-11-19 14:25  + ed9831cf  Link standard sine and rounding on macOS
2026-11-19 14:25  ~ 7fb1d32c  Link standard sine and rounding on macOS
2026-11-19 14:26  + b53fcd60  Thingies
2026-11-19 14:31  + e0bdaa67  Merge branch 'codex/partial-application'
2026-11-19 14:35  + 50b74152  Export forward function composition from std/fp
2026-11-19 14:46  + 2c507835  Add forward pipeline call syntax
2026-11-19 14:49  + b92b41ba  Add triangle, sawtooth, and square waves to foost
2026-11-19 14:49  ~ c0a33c85  Add triangle, sawtooth, and square waves to foost
2026-11-19 14:52  ~ 28485499  On main: foost draft before waveform update to main
2026-11-19 14:52  ~ 2a0e5406  index on main: 2c50783 Add forward pipeline call syntax
2026-11-19 15:27  + 78f8d332  Link the bundled POSIX adapter on macOS
2026-11-19 15:36  + cc103669  Allow punctuation in compound operator names
2026-11-19 15:48  + b163b613  Name unresolved type parameters in call diagnostics
2026-11-19 16:00  + fbae7eb3  Resolve overloaded free functions by argument types
2026-11-19 16:10  + e286b263  Separate associated type cycles from depth exhaustion
2026-11-19 16:20  + ece08907  Add a short-circuiting foost oscillator example
2026-11-19 16:22  + 294d372b  Support variadic generic tuple packs
2026-11-19 16:28  + 1039fae0  Separate foost wire selection from evaluation
2026-11-19 17:22  + 004be282  Add native templates and shared value formatting
2026-11-19 17:32  + 2432929c  Support named unary postfix calls
2026-11-19 17:39  + ff6ae5c5  Allow mutable method calls on temporary receivers
2026-11-19 17:46  + 781ce775  Support symbolic unary postfix calls
2026-11-19 17:53  + 4b4d91de  Allow spaced chains of symbolic postfix calls
2026-11-19 18:03  + 2df0cfba  Add vector concatenation and compound assignment methods
2026-11-19 18:19  + 4ca30e37  Match copyable vectors with slice rest patterns
2026-11-19 18:31  + 9b1fa0fc  Allow bracket comma and dot punctuation in operator names
2026-11-19 18:48  + c4a5af81  Search multiple vector rests and match integer pins
2026-11-19 19:03  + 27f2116e  Support bracketed symbolic postfix chains
2026-11-19 19:14  + 3bd77f08  Execute Kaki Papi programs with pinned loop matching
2026-11-19 19:18  + dbe7c266  Give Kaki Papi loops their own executors
2026-11-19 19:25  + bd98792c  Match slices directly and run Kaki Papi Hello World
2026-11-19 19:37  + 26324c1f  Share backing storage for slice views and support slice concat
2026-11-19 19:46  + 17086982  Add monadic Foopoo Voodoo Brainfuck interpreter
2026-11-19 19:58  + 6b40b641  Parameterize Foopoo Voodoo StateT over its base monad
2026-11-19 20:03  + 57615309  Use pipelines in Foopoo Voodoo
2026-11-19 20:18  + efd29dd0  Speed up editor trait inference and link assignment targets
2026-11-19 20:28  + 64803afd  Support kind-aware partial constructors and nominal HKT impls
2026-11-19 20:39  + 06602cd6  Infer comprehension constructors from expected result types
2026-11-19 20:49  + 2b61e203  Support transformer kinds and assemble Voodoo with persistent lists
2026-11-19 20:57  + 6173b371  Run Voodoo instructions over one machine state
2026-11-19 21:03  + 4098bb0d  Run Voodoo with a stack-safe generic tailRecM
2026-11-19 21:10  + 022754fc  Keep the Voodoo execution loop in StateT
2026-11-19 21:19  + 6a83a7f8  Run Voodoo through MachineState and a pure byte port
2026-11-19 21:34  + ccb38491  Support named parameters on constructor traits
2026-11-19 21:43  + 5eabb92f  Express the Voodoo assembler and replay as monadic folds
2026-11-19 22:06  + 6cf8553b  Add Bzzt-Fzzt native Brainfuck interpreter
2026-11-19 22:07  + c95204a0  Build RFL monadic folds on constructor supertraits
2026-11-19 22:10  + a846cf2f  Support explicit raw pointer casts
2026-11-19 22:16  + d78187d1  Bundle Voodoo execution capabilities in an Interpreter supertrait
2026-11-19 22:28  + f1462339  Add native layout and typed bit-field primitives
2026-11-19 22:41  + 1e395539  Make trait proof search iterative, memoized and work-budgeted
2026-11-19 22:47  + 4ecad95a  Boot Bzzt-Fzzt with freestanding x64 and typed port I/O
2026-11-19 22:53  + 50a86f04  Run Brainfuck in the type checker with Typoon Typhoon
2026-11-19 22:54  + 8a4ae393  Merge the trait solver and Typoon Typhoon
2026-11-19 22:59  + 042dc8ff  Add module-level assembly and boot Bzzt-Fzzt from RFL
2026-11-19 23:08  + b884da59  Merge codex/module-assembly into main
2026-11-19 23:09  + f218d824  Add Machu-Peepchu Brainfuck compiler macro
2026-11-19 23:15  + 6a7ff0e1  Pass byte vectors through Machu-Peepchu
2026-11-19 23:18  + b0e6532a  Merge Machu-Peepchu into main
2026-11-19 23:19  + 23fd050f  Evaluate recursive associated types with projected impl bounds
2026-11-19 23:21  + 51329a6f  Add typed freestanding x86 inline assembly
2026-11-19 23:33  + d6c259a3  Support outlined asm and use it in the Bzzt-Fzzt tape
2026-11-19 23:35  + 80669f08  Add checker-backed type reflection notes and assertions
2026-11-19 23:36  + c5ab9483  Add Chompy-Wompy trait-based Brainfuck interpreter
2026-11-19 23:40  + 0cfb965e  Choose assembly placement automatically by default
2026-11-19 23:43  + 20923329  Show type reflection reports in the editor
2026-11-19 23:46  + cfe338cd  Merge type reflection and IntelliJ integration into main
2026-11-19 23:51  + e945e53c  Support macOS ARM64 inline assembly
2026-11-19 23:55  + bd01addc  Merge codex/inline-assembly into main
2026-11-19 23:56  + 98417efa  Open full type reports in IntelliJ
2026-11-20 00:04  + c52e46ef  Run Glowy-Blowy Brainfuck batches on Metal
2026-11-20 00:06  + abde63e2  Merge Glowy-Blowy into main
2026-11-20 00:09  + af9dc31f  Add typed linker addresses and a Bzzt-Fzzt serial monitor
2026-11-20 00:12  + 80923857  Merge codex/bzzt-serial-monitor into main
2026-11-20 00:24  + 2b4e70cc  Render checked types with typed report macros
2026-11-20 00:28  + bd19304e  Boot Bzzt-Fzzt on ARM64 QEMU with typed volatile MMIO
2026-11-20 00:29  + 7867ba35  Train Scribbly-Wibbly in RFL and recognize handwritten Brainfuck on Metal
2026-11-20 00:39  + 540eaf0a  Merge typed type reports into main
2026-11-20 00:43  + 97fd19ff  Merge codex/bzzt-arm64-virt into main
2026-11-20 01:02  + 1c3537b4  Add a local drawing workspace for Scribbly-Wibbly
2026-11-20 01:15  + 6db60277  Make Scribbly-Wibbly drawing edits reversible
2026-11-20 01:19  + b67f9e9e  Derive Printable for algebraic data types
2026-11-20 01:26  + 886f1753  Merge Scribbly-Wibbly web app and editor into main
2026-11-20 01:37  + 70f78555  Run Glowy-Blowy through SDL3 GPU
2026-11-20 01:40  + 260028ca  Resolve and highlight procedural macros in IntelliJ
2026-11-20 01:43  + f0818626  Merge IntelliJ macro resolution into main
2026-11-20 01:45  + 119613f7  Merge Glowy-Blowy SDL3 backend into main
2026-11-20 01:46  + b5b8518c  Start the native QuickJS port and upstream parity harness
2026-11-20 02:06  ~ c4d18834  Trace RFL’s Brainfuck experiments in a field article
2026-11-20 02:08  + 9e7c02a2  Run upstream QuickJS closure tests in RFL
2026-11-20 02:11  + b69540a8  Build Dither-Twister Metal graphics experiment
2026-11-20 02:20  + 1341ba26  Run upstream QuickJS control-flow tests in RFL
2026-11-20 02:33  + 2615626c  Share GPU adapters and build the Bouncy-Flouncy Metal ray tracer
2026-11-20 02:36  + e45750ae  Pass the upstream QuickJS language suite in RFL
2026-11-20 02:56  + 5aade3df  Share an RFL regex engine between UTF-8 scanning and QuickJS
2026-11-20 03:04  + 5e05a936  Build Grainy-Brainy with interactive Metal sand and dust
2026-11-20 03:10  + 15184d56  Add a right-click eraser to Grainy-Brainy
2026-11-20 03:13  + 6aa7b233  Expose the shared ECMAScript engine through std/regex and regex!
2026-11-20 03:20  + 83ae5210  Pass the upstream QuickJS BigInt suite in RFL
2026-11-20 03:26  + 7343e0be  Retire the Riplix native target and SDK linker
2026-11-20 03:29  + 2b3868bd  Merge branch 'codex/std-regex' into codex/merge-std-regex
2026-11-20 03:37  + d4789b15  Pass upstream QuickJS cyclic imports with ES modules
2026-11-20 03:44  + abdc7457  Build Swishy-Fishy with GPU schooling and indexed instancing
2026-11-20 03:54  ~ ca0bc556  Support ECMAScript Unicode sets in the shared regex engine
2026-11-20 03:59  + bda9e228  Give Swishy-Fishy a swim-through castle and live shader looks
2026-11-20 03:59  + 58a5c98c  Allow 32 KiB of declared macro inputs
2026-11-20 03:59  + 21f1edcd  Pass the upstream QuickJS std suite with native host modules
2026-11-20 04:02  ~ f0c4135b  Integrate shared Unicode sets with the QuickJS port
2026-11-20 04:09  + 7a15a870  Make Swishy-Fishy hover through the arch and soften film looks
2026-11-20 04:13  + 871f797d  Merge Swishy-Fishy aquarium into the current RFL tree
2026-11-20 04:13  + 16106fdb  Pass upstream QuickJS read and write handler parity
2026-11-20 04:37  + 38491b78  Pass upstream QuickJS worker parity on native threads
2026-11-20 04:45  + e2ee98e0  Gate experimental struct and vector spread and add a reducer
2026-11-20 04:48  + f2b663c7  Build Poopsville as a reversible native Brainfuck workbench
2026-11-20 04:54  + 6638e213  Pass the opening QuickJS built-in test groups
2026-11-20 04:55  + 1645db6c  Use a review inbox for the spread reducer demo
2026-11-20 05:00  + 0fc8ce57  Give Poopsville a Retina glass workbench and typed layout macro
2026-11-20 05:07  + 23a13223  Enable QuickJS Unicode sets and pass test_number
2026-11-20 05:16  + 7dc754de  Pass QuickJS eval parity with call argument spread
2026-11-20 05:21  + a667c77d  Port Rift Vim mode to the native Poopsville editor
2026-11-20 05:31  + 537f6b55  Refract an engraved tape and route Vim through its text view
2026-11-20 05:39  + ab8b634b  Experiment with immutable match reconstruction
2026-11-20 05:41  + d2dd0bcb  Pass QuickJS typed array parity
2026-11-20 05:45  + 1b1e15f3  Unify Poopsville in graphite and give Vim its own status bar
2026-11-20 05:56  + fb3aa5da  Pass QuickJS JSON, Date, and RegExp built-in groups
2026-11-20 05:59  + 5a64abea  Build native RFL Tasks with an AppKit sidebar
2026-11-20 06:01  + 6999f4e4  Open the macOS Save sheet from Poopsville Vim
2026-11-20 06:05  + 5975de89  Track the pointer throughout Poopsville and start with Hello World
2026-11-20 06:20  + cdf9cae4  Pass QuickJS Symbol and Map built-in groups
2026-11-20 06:34  + 5f700577  Pass QuickJS WeakMap parity with tracing collection
2026-11-20 06:45  + c006d945  Pass QuickJS WeakRef and finalization groups
2026-11-20 06:47  + c265ca0a  Compile Simulacra-2 with pattern alternatives and ADT pins
2026-11-20 11:52  + d95575e3  Implement QuickJS generator suspension and yield delegation
2026-11-20 12:25  + 1eec0d5d  Document Syma matching and Simulacra priorities
2026-11-20 12:32  + eb39cae2  Allow omitted fields in struct patterns
2026-11-20 12:40  + 0f248660  Add optional RFL manifests and target-aware editor analysis
2026-11-20 12:42  + a3043e39  Pass the complete pinned QuickJS JavaScript suite
2026-11-20 12:50  + 49e404fe  Infer struct spread types from context and base
2026-11-20 13:07  + 002f44c2  Use bare dot-dot for anonymous vector rests
2026-11-20 13:16  + 8d221194  Add a QuickJS rope benchmark and Test262 pilot
2026-11-20 13:23  + 32b09c54  Add an opt-in fast compiler profile for app builds
2026-11-20 13:28  + cc5c0a82  Document the fast compiler refresh at handoff
2026-11-20 13:36  + 774ce8bf  Add dependent with clauses to match arms
2026-11-20 13:40  + bc3e706c  Reduce native ownership cleanup overhead
2026-11-20 13:55  + 64882716  Match nonempty rests and pinned slices
2026-11-20 13:59  + 880f311a  Eliminate empty native temporary releases
2026-11-20 14:03  + 36c99f4a  Vendor local RFL libraries through project manifests
2026-11-20 14:13  + 9ef1181f  Lower native matches and projected vector reads directly
2026-11-20 14:50  + 9369043c  Embed immutable native string literals
2026-11-20 14:54  + 1212def8  Centralize the implicit RFL library prelude
2026-11-20 15:05  + 8cd85b06  Fuse QuickJS operand stack reads
2026-11-20 15:07  + 0038b413  Add explicit borrowed cloning to the standard library
2026-11-20 15:13  + a2158dfe  Add Callable and reusable match pairs
2026-11-20 15:23  + 4aa44fbd  Benchmark QuickJS dispatch and binding lookup
2026-11-20 15:25  + 2869db63  Add typed match pair literals
2026-11-20 15:26  + 9645b36a  Support receiverless functions in ordinary RFL traits
2026-11-20 15:30  + caf22f0e  Spell match pair literals mfn
2026-11-20 15:33  + 99345c86  Merge main into experimental spread
2026-11-20 15:34  + bfa1983a  Derive Clone for RFL records and algebraic types
2026-11-20 15:39  + 202581f1  Use native arithmetic for QuickJS number paths
2026-11-20 15:49  + e2951bdf  Add Deser serialization traits and a native JSON codec
2026-11-20 15:50  + 022c3f86  Reuse scalar wildcards in match replacements
2026-11-20 15:54  + 1e489658  Flatten ordinary QuickJS loops into bytecode jumps
2026-11-20 16:08  + 7acd484a  Pack Number and Boolean QuickJS operands directly
2026-11-20 16:08  + 446a06fc  Keep unaddressed native scalar locals in SSA
2026-11-20 16:13  + b8883725  Add json macro and typed Deser derives
2026-11-20 16:25  + ca823ded  Add Deser field renames and typed defaults
2026-11-20 16:33  + 70684eeb  Resolve QuickJS function locals to direct bytecode slots
2026-11-20 16:37  + 8b058337  Merge branch 'main' into codex/rfl-deser-settings
2026-11-20 16:44  + 850de7cc  Add Simulacra graph search and SAT benchmarks
2026-11-20 16:48  + 2903b143  Transfer native temporaries into stores and returns
2026-11-20 16:57  + 056a2984  Add a native async HTTP server with typed Deser routes
2026-11-20 16:59  + f37d1e9b  Reuse SAT clauses and lower MatchPair calls directly
2026-11-20 17:09  + c2a4640e  Add proof search and dependency provenance experiments
2026-11-20 17:11  + 4a488478  Speed up QuickJS rope loops and string calls
2026-11-20 17:14  + d8478b6c  Support persistent HTTP connections and chunked requests
2026-11-20 17:25  + 3df8e9de  Generate native vector reads without redundant checks
2026-11-20 17:28  + 96b3daa5  Add rfl-serve and streaming static HTTP mounts
2026-11-20 17:34  + e887388f  Enable rfl-serve directory listings by default
2026-11-20 17:38  + fbc739fb  Add derived structural equality and native fast paths
2026-11-20 17:38  + 664562c8  Serve Markdown as inline text in rfl-serve
2026-11-20 17:43  + 26be7da2  Reduce QuickJS dispatch and native variant overhead
2026-11-20 17:52  + 1f339f3e  Add a Simulacra symbolic polynomial experiment
2026-11-20 17:57  + e5ebbad4  Merge the RFL-native QuickJS port
2026-11-20 17:57  + 193973f4  Stuff
2026-11-20 18:09  + c5703720  Give QuickJS errors their intrinsic prototypes
2026-11-20 18:12  + b3d69425  Add async closures and inline typed HTTP routes
2026-11-20 18:14  + a17dee55  Support Eq-backed pins in match patterns
2026-11-20 18:18  + 5bc1ed26  Provide the intrinsics required by Test262 property helpers
2026-11-20 18:24  + 5b774fdc  Normalize symbolic derivatives with match-pair rules
2026-11-20 18:31  + 0cbe7a52  Implement QuickJS object rest destructuring
2026-11-20 18:32  + fb17dd75  Add single-use HTTP middleware and JSON body parsing
2026-11-20 18:34  + 49dc67e0  Share bottom-up rewriting across math and Simulacra-2
2026-11-20 18:39  + e615cb73  Merge the native HTTP server and middleware
2026-11-20 18:40  + c2985bd2  Infer QuickJS function names and report Test262 pass rates
2026-11-20 18:48  + 0af8e197  Add an explainable build planner and simplify rewrite demos
2026-11-20 18:52  + 2c2bad50  Run QuickJS tail calls on bounded stack and add Boolean
2026-11-20 18:55  + 0866aac3  Add a one-command Simulacra demo launcher
2026-11-20 19:07  + 84fe9c9f  Add a native AppKit build planner
2026-11-20 19:08  + 34ee4099  Implement iterator destructuring and Unicode identifiers in QuickJS
2026-11-20 19:14  + 06be6e90  Derive typed command-line options for RFL apps
2026-11-20 19:17  + 314d2874  Merge Simulacra search and the native build planner
2026-11-20 19:20  + d60976c3  Resume QuickJS generator destructuring across yield
2026-11-20 19:26  + 793c6ec1  Run QuickJS embedding checks only in the dedicated suite
2026-11-20 19:26  + aed06e5e  Run QuickJS embedding checks only in the dedicated suite
2026-11-20 19:30  + 032d7bf2  Model build planner requirements as nested module data
2026-11-20 19:34  + 8d4bc8ca  Merge main into the CLI branch
2026-11-20 19:37  + a762d170  Implement QuickJS String intrinsics and coercion
2026-11-20 19:41  + bba18181  Remove build plan modules with named reducer rules
2026-11-20 19:46  + 64097d7f  Mount HTTP routers with match-pair routes and typed queries
2026-11-20 19:49  + 528541fa  Match ECMAScript loop syntax and completions in QuickJS
2026-11-20 19:53  + 83c0a2aa  Match notes routes with structural token patterns
2026-11-20 20:01  + f78a69cd  Restore macro routes for the notes API
2026-11-20 20:03  + 3bf43972  Support private class members in QuickJS compound assignments
2026-11-20 20:08  + 12ee7b28  Merge typed CLI arguments and HTTP router groups
2026-11-20 20:17  + dd2e3a3a  Preserve computed assignment references and object bindings in QuickJS
2026-11-20 20:20  + 9fb28ca9  Match QuickJS coercion hooks and intrinsic property descriptors
2026-11-20 20:23  + a71e6154  Support associated type equalities and Callable vector maps
2026-11-20 20:31  + 2190afb7  Accept borrowed and value Callable collection predicates
2026-11-20 20:34  + 860131c9  Complete the QuickJS Test262 slice with for-of, reduce, and Proxy has
2026-11-20 20:38  + dbcd1836  Make spread and match reconstruction available by default
2026-11-20 20:44  + 1ae9ca55  Add Fuzzy-Wuzzy fullscreen Metal shader workbench
2026-11-20 20:48  + e93f5f21  Run HTTP and SQLite on a shared async application runtime
2026-11-20 20:54  + d606d3c4  Document Project Simulacra and add a runnable matching tour
2026-11-20 21:02  + 2a0230fa  Adapt the vgpu homepage prism to Metal
2026-11-20 21:12  + 82e8e9df  Add isolated RFL workers and move SQLite onto typed channels
2026-11-20 21:13  + 7499aef7  Add an opt-in broad ES2025 Test262 comparison
2026-11-20 21:19  + 83c51b29  Give the Fuzzy-Wuzzy prism independent lamp and camera controls
2026-11-20 21:31  + e78e38b0  Replay Test262 gaps and unblock numeric typed-array cases
2026-11-20 21:36  + 830bc1e5  Build a local Brainfuck notebook with SQLite and isolated execution
2026-11-20 21:46  + 5b7f697f  Tell the story of the Brainfuck Notebook stack
2026-11-20 21:50  + 053e1553  Preserve the match-pair constructor in macro expansions
2026-11-20 22:10  + 117fd89f  Add the Hex-Trek fullscreen Metal labyrinth
2026-11-20 22:12  + dc310e5a  Complete the ES2025 typed-array Test262 slice
2026-11-20 22:18  + ef88085e  Experiment with typed symbolic rewriting in GoldFairy
2026-11-20 22:25  + 5c2d5119  Name GoldFairy operators and captures for readability
2026-11-20 22:26  + 4cccb0a5  Keep fullscreen Metal windows sized after mounting their views
2026-11-20 22:31  + 0ddc4674  Complete the ES2025 Array callback and search slice
2026-11-20 22:46  + 6ae13bce  Complete class method destructuring in Test262
2026-11-20 22:46  ~ f04bf011  Add Asspyrine Wasm runtime and browser framework
2026-11-20 22:46  + c58e8dfb  Add Asspyrine Wasm runtime and browser framework
2026-11-20 22:47  + d989dc0e  Add native RFL tests and test-only configuration
2026-11-20 22:54  + dd3341b2  Embed RFL blocks in GoldFairy quotations
2026-11-20 22:57  ~ 319b076d  Restore TodoMVC on Asspyrine Web
2026-11-20 22:57  + 5386c449  Restore TodoMVC on Asspyrine Web
2026-11-20 23:03  + 65ae5159  Add Grave-Signal retro labyrinth and CRT demo
2026-11-20 23:03  ~ eac8b46f  Share the bounded Chompy-Wompy engine with browser apps
2026-11-20 23:04  + d9e68a4c  Merge branch 'codex/asspyrine-todomvc' into codex/rfl-milestones-main
2026-11-20 23:10  + ae03e81d  Build Mira’s mixed-type GoldFairy objective
2026-11-20 23:16  + 17481acb  Merge Grave-Signal and the Metal demo stack
2026-11-20 23:17  + 0122a9c8  Implement Object reflection and integrity for Test262
2026-11-20 23:19  + 570f53f8  Merge main into GoldFairy Mira
2026-11-20 23:22  + 697e8392  Merge Metal demo stack from main into GoldFairy Mira
2026-11-20 23:30  + f657168b  Complete focused Date coverage in Test262
2026-11-20 23:38  + 98459d11  Bring fullscreen WebGPU effects to Asspyrine Web
2026-11-20 23:40  + 6afa8f8c  Derive Mira’s stationary system and tridiagonal bands
2026-11-20 23:47  + 9aaeefb8  Document the native RFL audio roadmap
2026-11-20 23:52  + 9be298c8  Run Mira’s tridiagonal solver in native RFL
2026-11-20 23:53  ~ 59ce5a49  Document the Asspyrine WebGPU and Hex-Trek handoff
2026-11-21 00:05  + 9e2bc03d  Expand Array, String, and numeric Test262 coverage
2026-11-21 00:07  + c278eac3  Recover missing sensor readings in Mira’s notebook
2026-11-21 00:07  ~ ec6addb9  Make full Asspyrine application tests opt-in
2026-11-21 00:15  + 0fa52eb4  Give Grave-Signal a frame-timed RFL soundtrack
2026-11-21 00:25  + 0f5a9f2a  Merge branch 'main' into codex/goldfairy-mira-web
2026-11-21 00:26  + 5595b931  Play a full Impulse Tracker module in Grave-Signal
2026-11-21 00:32  + 48888710  Score Grave-Signal with a horror tracker module
2026-11-21 00:34  + 05119d30  Expand collections and iterator Test262 coverage
2026-11-21 00:39  + 2c933b5d  Build Mira’s interactive GoldFairy notebook in Asspyrine Web
2026-11-21 00:41  + 34b43eee  Set the audio roadmap around RFL-owned playback and DSP
2026-11-21 00:52  + 1424c795  Present Mira’s tour as executable notebook cells
2026-11-21 00:58  + 9f36a2f2  Render a live RFL beep directly through Core Audio
2026-11-21 01:02  + b5cc0a68  Expand Test262 coverage for expressions and built-ins
2026-11-21 01:03  ~ 71199146  Remove vector snapshots and scalar variant staging in native codegen
2026-11-21 01:22  + 23bfbfa2  Decode and play Grave-Signal’s tracker soundtrack in RFL
2026-11-21 01:25  + dbc4afeb  Optimize QuickJS dispatch, binding lookup, and activation
2026-11-21 01:28  + 292e58f7  Merge GoldFairy and Mira’s executable notebook tour
2026-11-21 01:30  + f7f38dad  Expand Promise and async Test262 coverage
2026-11-21 01:30  + 464356b7  Lead QuickJS performance reports with upstream timings
2026-11-21 01:42  + 8ebe4940  Send sample-timed events to RFL’s live audio callback
2026-11-21 01:51  + 5c8135b6  Add Foost Rack with state-preserving live cable edits
2026-11-21 01:54  + 3bb5bea7  Remove retired Riplix target references
2026-11-21 01:58  + 26b83632  Run eligible QuickJS loops in unboxed numeric batches
2026-11-21 02:03  + bc4cc41e  Merge Foost Rack and live cable edits
2026-11-21 02:06  + 13e77a82  Build Lacquer, an AppKit modular synth with RFL DSP
2026-11-21 02:08  + 75f2e22a  Complete focused Test262 iteration and generator coverage
2026-11-21 02:18  + 9949425c  Project Speedster: read aggregate fields without copying parents
2026-11-21 02:20  + edad2349  Expand Lacquer’s modular patch bay and harden panel redraws
2026-11-21 02:25  + 03699e8e  Merge Lacquer modular synth and realtime audio events
2026-11-21 02:40  + 3652780e  Complete focused Test262 class coverage
2026-11-21 02:47  + 6e6805aa  Project Speedster: trim rope operands and closure call setup
2026-11-21 03:02  + edc15e11  Define the Foost instrument and build its first DSP primitives
2026-11-21 03:10  + 332ef295  Preserve Test262 module fixtures and record the broad ES2025 run
2026-11-21 03:12  + 300c3d3d  Merge Foost DSP primitives and instrument north star
2026-11-21 03:20  + 77e68aec  Project Speedster: avoid closure activations and batch captured reads
2026-11-21 03:23  + 7bde1252  Add named Foost cable graphs and editable patch files
2026-11-21 03:25  + eedba4d5  Complete dynamic import and control-flow Test262 coverage
2026-11-21 03:26  + cb50a0bf  Merge Foost named cable graphs and patch files
2026-11-21 03:34  + c1d3cb7b  Project Speedster: profile stateful closure overhead
2026-11-21 03:37  + aa1d8201  Run Brainfuck inside Befunge in Gasoline Rush
2026-11-21 03:37  + 87307eea  Add typed Foost jacks and a playable modular voice
2026-11-21 03:40  + c6c88648  Merge Gasoline Rush Befunge experiment
2026-11-21 03:54  + 31e7966f  Complete Atomics and growable shared-buffer Test262 coverage
2026-11-21 03:56  + cd7e0205  Build the native Foost Rack patch bay
2026-11-21 04:13  + 1f170e5e  Project Speedster: fuse guarded stateful closure loops
2026-11-21 04:24  + b7916a4d  Eliminate generated Unicode RegExp Test262 timeouts
2026-11-21 04:35  + 2f1329d0  Document Foost faceplate and cable design references
2026-11-21 04:46  + 5d3139ee  Project Speedster: cut scalar call and rope read overhead
2026-11-21 04:47  + 868b92ad  Complete Annex B eval declaration coverage
2026-11-21 04:52  + c9e362d5  Boot Mischievous Mike with Forth and a replayable Metal console
2026-11-21 04:54  + b3d65bf2  Build Foost's two-row rack and live CV bus
2026-11-21 04:57  + 9d1096cd  Merge Project Speedster and QuickJS checkpoint
2026-11-21 05:12  + 395469af  Document and extract VCV faceplate layouts for Foost
2026-11-21 05:26  + cc98a623  Add clocked CV utilities and the Stepped color preset
2026-11-21 05:26  + 4184860c  Close focused Test262 compatibility gaps
2026-11-21 05:27  + 48d73df1  Project Speedster: link captures and batch live closure calls
2026-11-21 05:32  + 4c7f123b  Use Mutable’s original Tides artwork for the Foost port
2026-11-21 05:40  + 5e7d27b0  Evaluate async modules and finish focused Test262 replay
2026-11-21 05:47  + 95a4a5ba  Give Mischievous Mike a guest disk and Forth editor
2026-11-21 05:48  + 6819a205  Lower non-escaping closures to direct stack calls
2026-11-21 05:48  + 7174d89a  Add a live two-channel oscilloscope to Foost Rack
2026-11-21 06:01  + a88e4178  Record full ES2025 comparison and timeout replay
2026-11-21 06:13  + 5a8036a3  Fit external Eurorack panels and bring Tides to Foost
2026-11-21 06:14  + 1fc1069d  Merge main’s compiler and QuickJS fast paths into codex/test262
2026-11-21 06:18  + ec307a0e  Project Speedster: batch variable bounds and toggle branches
2026-11-21 06:25  + 2dd4ac11  Complete Scope controls and typed pass-through in Foost
2026-11-21 06:39  + 4467c092  Add persistent trackpad pan and zoom to Foost Rack
2026-11-21 06:58  ~ 6b36082a  Project Speedster: share UTF-16 rope edges
2026-11-21 07:07  ~ f3a45e2f  Project Speedster: profile QuickJS rope scans
2026-11-21 07:10  + 18ce5da8  Clear the ES2025 Test262 timeout backlog
2026-11-21 07:14  + 34ec8dab  Add Foost variable saw and Mutable Rings modal resonator
2026-11-21 07:20  + 1e8ef34e  Merge QuickJS ES2025 Test262 milestone
2026-11-21 07:33  + 168dc6f7  Project Speedster: inspect borrowed enums in place
2026-11-21 07:33  ~ ee98b739  Project Speedster: inspect borrowed enums in place
2026-11-21 07:35  + 1bfcdb21  Bring original Mutable Plaits panel and firmware to Foost
2026-11-21 07:42  + b3fb32b5  Boot Mike3 natively from the running Mike guest
2026-11-21 07:44  + eae1bc10  Handle missing fonts while drawing Foost Rack labels
2026-11-21 07:51  + 94d4d5e0  Project Speedster: switch on constructor tags before payload tests
2026-11-21 07:51  ~ 70efa54a  Project Speedster: switch on constructor tags before payload tests
2026-11-21 08:00  + 3ec3f193  Support import.meta and run Test262 module cases
2026-11-21 08:06  + 16ad172d  Add Mutable Warps, Shades, and Veils to the Foost Playground
2026-11-21 08:20  + b6c7fad0  Batch guarded QuickJS string scans in register loops
2026-11-21 08:22  + 5fe19afc  Paint a BASIC sunset through Mike's sixel terminal
2026-11-21 08:28  + f0136323  Add Mutable Peaks, Kinks, and Ripples to Foost
2026-11-21 16:07  + db8e86b5  Add Mutable Marbles and Clouds to Foost
2026-11-21 16:49  + 73311e95  Define the Mischievous Mike game rules
2026-11-21 16:58  + ca3eec1a  Close the pinned ES2025 Test262 module gaps
2026-11-21 16:58  + 932feccd  Speed up Foost rack panning and zooming
2026-11-21 17:00  + 8f9dc531  Merge QuickJS Test262 module conformance
2026-11-21 17:04  + a1130c08  Keep Foost window ownership under ARC on quit
2026-11-21 17:14  + 3ba7754c  Flatten ordinary QuickJS conditional expressions
2026-11-21 17:16  + 8c67648d  Read guarded QuickJS array elements directly
2026-11-21 17:19  + 4408b1b7  Share QuickJS rope edge storage after register scans
2026-11-21 17:30  + 0558ac3b  Bulk copy QuickJS ropes into the scan cache
2026-11-21 17:34  + 73293366  Add allocation-free Core Audio buffer validation
2026-11-21 17:35  + b74d05b3  Record and reproduce QuickJS fast-path measurements
2026-11-21 17:38  + aff6cef9  Give Mischievous Mike a boot ROM and a separate boot disk
2026-11-21 17:42  + bb5739c8  Store scalar Result payloads inline
2026-11-21 17:45  + a09ccea6  Test Core Audio buffer validation in the native suite
2026-11-21 17:45  + fb5342ca  Merge allocation-free Core Audio validation and scalar Results
2026-11-21 17:50  + 55cc763b  Complete the Mutable module lineup in Foost Playground
2026-11-21 17:58  + d97da767  Merge branch 'main' into codex/foost-patch-bay
2026-11-21 18:02  + 04b8fd5c  Merge QuickJS Speedster fast paths
2026-11-21 18:12  + 2c51dd12  Fit fixed-width CV banks across the Foost rack
2026-11-21 18:12  + e39c03e4  Use the allocation-free Foost buffer validator
2026-11-21 18:21  + a77d19fd  Hide idle Mischievous Mike input markers
2026-11-21 18:23  + cfbe4d83  Inline vector assignment checks and profile dense QuickJS reads
2026-11-21 18:25  + 58d5aa6e  Merge Speedster dense-read profiling and vector bounds checks
2026-11-21 18:39  + 922fa5b0  Describe the live Mischievous Mike software layers
2026-11-21 18:47  + 0724d3d3  Tame replayed strikes in the Foost Playground
2026-11-21 18:50  + 748b12b2  Merge branch 'codex/foost-patch-bay'
2026-11-21 19:04  + 4a4bba9f  Enable Test262 host hooks and runtime-negative scripts
2026-11-21 19:15  + 514618ce  Match Frames knob proportions and show keyframe feedback
2026-11-21 19:17  + b233c15b  Batch dense array reads in QuickJS numeric loops
2026-11-21 19:22  + e56f1611  Merge Test262 host hooks and runtime-negative scripts
2026-11-21 19:22  + e850612e  Merge QuickJS dense-array register loops
2026-11-21 19:39  + 18e1402a  Match Foost knob sizes to original module hardware
2026-11-21 19:52  + 2600face  Use original knob cap colors across Foost Rack
2026-11-21 19:57  + 795edd0d  Serve JavaScript ES modules on the RFL HTTP runtime
2026-11-21 19:58  + 08c9270a  Merge branch 'codex/foost-patch-bay'
2026-11-21 20:04  + 5864636b  Merge JavaScript HTTP runtime
2026-11-21 20:14  + cf477c97  Merge branch 'main' into codex/mike-boot-rom
2026-11-21 20:23  + 017dcec5  Save Mischievous Mike's guest sources and editable BASIC sunset
2026-11-21 20:39  + fd3e688f  Port the Plaits variable saw to Foost
2026-11-21 20:50  + 0997a902  Run and package pnpm-locked ES modules with Rod
2026-11-21 20:52  + e5104db4  Merge The Rod JavaScript runtime
2026-11-21 20:53  + ad292550  Plan Mischievous Mike's first program disk
2026-11-21 21:06  + 91acf3d0  Run Mike's first ARM64 program from disk
2026-11-21 21:19  + 86c01b2a  Copy the full Mischievous Mike command history
2026-11-21 21:25  + b1c4983f  Serve pnpm-locked Hono apps through Rod HTTP
2026-11-21 21:26  + 43419ed3  Lower the Plaits variable saw from a Foost signal graph
2026-11-21 21:29  + 156c5dcb  Merge Rod HTTP and Hono support
2026-11-21 21:29  + cef995f9  Teach Mike's assembler MOVZ and RET
2026-11-21 21:38  + 6a84dee1  Give Mike's assembler labels and branches
2026-11-21 21:44  + a497bd09  Build Mike's first native countdown loop
2026-11-21 21:48  + 15094055  Express the Plaits saw as Foost signal equations
2026-11-21 21:49  + 353eb38a  Package Rod static assets and serve a JavaScript Brainfuck playground
2026-11-21 22:07  + 0fa1a99e  Merge Rod static assets and Brainfuck playground
2026-11-21 22:08  + 804b8837  Let Mike's native programs write to the console
2026-11-21 22:18  + 81fb10e0  Run existing Node HTTP servers through Rod
2026-11-21 22:26  + 69d14b70  Let Mike's native programs read files with TYPE
2026-11-21 22:28  + 62c10b5a  Port the complete Plaits virtual-analog model to Foost
2026-11-21 22:32  + a8f28763  Run and package pnpm-locked CommonJS apps in Rod
2026-11-21 22:36  + b8bfde49  Merge Rod Node HTTP and CommonJS support
2026-11-21 22:39  + 7a6bac41  Build Mike's native hex viewer
2026-11-21 22:52  + 3b8bbdef  Port Plaits Waveshaping to Foost
2026-11-21 22:55  + c580ae08  Run and package the Express Snippet Board in Rod
2026-11-21 23:03  + 40f26118  Merge Foost signal equations and Plaits DSP ports
2026-11-21 23:06  + 9e0f2adf  Run Mike's disk programs by name and reopen source files
2026-11-21 23:11  + 7b5dd500  Keep late requests alive and retry Snippet Board saves safely
2026-11-21 23:12  + 2c98c98c  Give Mike's native tools a file-writing service
2026-11-21 23:12  + 896769cb  Merge Express support and Snippet Board save fix
2026-11-21 23:33  + a04d630b  Let Mike erase work-disk files and reclaim their slots
2026-11-21 23:54  ~ a0f2168d  Record the Foost saga as an operator’s journal
2026-11-21 23:54  + 215db9f8  Run and package the published JSON Server CLI in Rod
2026-11-21 23:55  + 0e7bdde0  Let Mike assemble his own native assembler
2026-11-22 00:13  + 0b9bcc68  Bootstrap Mike’s first Oberon compiler
2026-11-22 00:26  + 15f00dfb  Run and package the published Prettier CLI in Rod
2026-11-22 00:31  + 416ddea7  Give Mike recoverable chunked files
2026-11-22 00:47  + 5ce22324  Boot Mike into recovery Forth and load tools from disk
2026-11-22 00:48  + 86b10429  Merge Mischievous Mike's program disk and recovery boot
2026-11-22 00:54  + d706861e  Compile Hex-Trek’s shared shader with Shooply
2026-11-22 00:58  + 5bff9409  Run csvtojson with descriptor-driven Node stream backpressure
2026-11-22 01:02  + 437a40e0  Merge Rod JSON Server, Prettier, and CSV streams
2026-11-22 01:08  + 0b0d22e0  Sketch the Shooply renderer and playable Hex-Trek roadmap
2026-11-22 01:09  ~ 5cb13418  Build Mike’s WC command in Oberon
2026-11-22 01:19  ~ 53284fa7  Name Oberon system calls Services
2026-11-22 01:37  ~ 89d31859  Write a recoverable REPLACE command in Oberon
2026-11-22 01:42  + 2a1294d8  Make Hex-Trek playable with a shared Shooply renderer
2026-11-22 01:52  ~ 09bd2d1a  Bootstrap a native Oberon compiler that writes ARM64 binaries
2026-11-22 02:18  + 1270210a  Cast a volumetric cyber flashlight in Hex-Trek
2026-11-22 02:19  ~ 90752e4e  Compile Oberon variables and arithmetic to native code
2026-11-22 02:23  + ab5d9ea3  Merge Shooply and playable Hex-Trek
2026-11-22 02:31  ~ c3367c55  Teach Oberon native branches and grow the COM launch region
2026-11-22 02:44  ~ cc6c5c46  Compile native Oberon procedures with checked stack frames
2026-11-22 02:57  ~ 51d0e895  Tell the Shooply saga as a vampire western
2026-11-22 03:01  ~ de19764c  Give native Oberon module data, character arrays, and a larger stack
2026-11-22 03:12  + e844cbbf  Add Mushy-Bushy RFL code golf experiment
2026-11-22 03:15  ~ c4d8a6de  Self-host the native Oberon compiler in the guest
2026-11-22 03:24  ~ 1cf55a00  Rebuild WC with the self-hosted Oberon compiler
2026-11-22 03:33  + d1b6489e  Allow top-level statements in RFL entry scripts
2026-11-22 03:39  ~ 6c4422c1  Build a resident Oberon shell with ANSI prompt colors
2026-11-22 03:47  ~ 69c4c53b  Build the directory listing as a native Oberon program
2026-11-22 03:50  + 181cbdc2  Accept all integer types in checked collection indexing
2026-11-22 03:56  ~ 3e44f590  Page the Oberon directory listing
2026-11-22 04:10  + 18e736ef  Add compact for and if syntax
2026-11-22 04:10  ~ bcbcbf4c  Resolve work-drive prefixes in guest filenames
2026-11-22 04:21  ~ 9f502fc8  List work drives explicitly and update Mike’s roadmap
2026-11-22 04:27  + 04c9a923  Add ternary conditional expressions
2026-11-22 04:34  ~ d1c9a2ae  Build and verify Mike’s native serial and disk BIOS
2026-11-22 04:43  + 43e8347d  Keep RFL language server requests scoped to their document
2026-11-22 04:54  ~ 5801e072  Build read-only BDOS in guest Oberon
2026-11-22 05:01  + a48fb4b3  Resolve canonical Eq when checking its source directly
2026-11-22 05:04  ~ 1270f708  Commit and erase files through Oberon BDOS
2026-11-22 05:18  + d3f4fc64  Propagate fulfilled QuickJS export conversion errors
2026-11-22 05:27  ~ 63dcb521  Cold-boot Mike into the Oberon shell
2026-11-22 05:42  ~ 64fd93ab  Run work-disk command files from obsh
2026-11-22 06:08  ~ 5b73aeaa  Add Oberon procedure parameters and streaming copy
2026-11-22 06:19  ~ 153693af  Compile and import separate Oberon modules
2026-11-22 06:34  ~ 56ef3bf9  Share Oberon buffers across multiple imports
2026-11-22 06:50  ~ 96810cbe  Link shared Oberon library dependencies
2026-11-22 07:03  ~ 2ab0f34a  Give Oberon libraries private data and startup blocks
2026-11-22 07:17  ~ c1d99a28  Seek by byte offset in native guest files
2026-11-22 14:32  ~ 7a3186ba  Add offset and length to Mike's hex dump
2026-11-22 14:51  ~ 627c1fef  Share Oberon image validation between inspector and loader
2026-11-22 15:13  ~ e0862dfe  Declare entry and memory sizes in COM v2 images
2026-11-22 15:31  + 862ae8e5  Add common control-flow sugar and stdlib conveniences
2026-11-22 15:39  ~ 0ebf6512  Keep one installed find on Mike's work disk
2026-11-22 15:57  ~ f683436a  Reuse native program RAM and pin a resident utility
2026-11-22 16:20  ~ 86406a45  Add recoverable directories to Mike’s work disk
2026-11-22 16:47  ~ 7ad33612  Give obsh a working directory and bin search
2026-11-22 17:03  ~ 5bf38170  Tidy Mike’s root and restore inline reads in recovery
2026-11-22 17:20  ~ f3ebfc9a  Build and check guest tools before installing them
2026-11-22 17:52  ~ 009cb07d  Distinguish missing commands from executable and read errors
2026-11-22 18:08  ~ b8acad5a  Retry stalled disk reads once and add obsh clear commands
2026-11-22 18:35  ~ e6b520bf  Stream long files in Mike’s type command
2026-11-22 18:56  ~ ea44b6a4  Play Volley in the Mischievous Mike terminal
2026-11-22 20:01  ~ e799fe8e  Diagnose failed Oberon build stages in Mike
2026-11-22 20:12  ~ a125d3fa  Teach Mike’s Oberon compiler integer constants
2026-11-22 20:27  ~ 6363084e  Add Oberon FOR loops and use them in Mike’s text scanner
2026-11-22 20:36  ~ a11bc69c  Give Mike’s Oberon compiler named types
2026-11-22 20:46  ~ a9819f33  Add integer records to Mike’s Oberon compiler
2026-11-22 20:57  ~ 00944066  Pass Mike’s Oberon records by reference
2026-11-22 21:04  ~ 7cad82f7  Set Oberon-07 source compatibility as Mike’s language target
2026-11-22 21:15  ~ e328ad89  Add Oberon array fields and decode Mike’s directory entries
2026-11-22 21:36  ~ f1e90df7  Grow Mike’s Oberon compiler workspace on demand
2026-11-22 21:47  ~ 01f286fd  Add local open arrays to OBC and build Signal Loom
2026-11-22 22:19  ~ ae35ecf8  Load large COM v2 executables directly into Mike’s arena
2026-11-22 22:31  ~ c7d4c140  Link Oberon open-array signatures and share Signal Loom buffers
2026-11-22 23:04  ~ f26e4c8e  Read into open Oberon buffers and share wc chunk counting
2026-11-22 23:11  ~ 4798b846  Give Mischievous Mike playable episode goals
2026-11-22 23:28  ~ 1a68df29  Publish Escape the Basics with open-buffer writes
2026-11-22 23:43  ~ 55a9fa63  Build The Unlit Sky as an editable guest adventure
2026-11-23 00:15  ~ 3be96cda  Give Mike cooperative native tasks with resume and stop
2026-11-23 00:50  ~ ebe2b8e1  Share resident Oberon modules between Mike jobs
2026-11-23 01:12  ~ 781561fc  Preempt Mike jobs with the guest timer
2026-11-23 01:32  ~ 0996d8d5  Give Mike jobs independent BDOS readers
2026-11-23 01:46  ~ 6a858d73  Let Mike publish and cancel background writes
2026-11-23 02:00  ~ 557e5655  Give Mike background compiler workspaces
2026-11-23 02:15  ~ 970a9c7e  Retain Mike build diagnostics after job exit
2026-11-23 02:32  ~ 6b2114b0  Sort Mike directories and relocate boot sources
2026-11-23 02:52  ~ daf37656  Move Mike boot images and libraries into dedicated directories
2026-11-23 15:12  + 83523031  Add hosted Linux x64 compilation and macro execution
2026-11-23 15:27  + 3090078e  Boot an Atari GEM application through native RFL services
2026-11-23 16:25  + f671602b  Run the published Atari Fontdisp app in RFL
2026-11-23 17:19  ~ 59a88088  Document the Next for Mike episode format
2026-11-23 17:46  + 6675632f  Boot System 7.5.3 through the shared x64 UEFI host
2026-11-23 18:13  + afc439a0  Exercise Finder folders and SimpleText in the System 7 smoke test
2026-11-23 18:21  ~ 062dc608  Let Mike rebuild and reload obsh live
2026-11-23 18:53  + 1049b281  Honor Mac shutdown and reserve F12 for emulator exit
2026-11-23 19:09  ~ 47bea019  Let Mike retry and run recorded builds
2026-11-23 19:14  + b7da532f  Restart the QEMU VM from System 7 Finder
2026-11-23 19:33  + 4f90c76d  Verify SimpleText saves survive Finder Restart
2026-11-23 20:00  + 51316ed6  Verify cold disk reopen and USB boot in QEMU
2026-11-23 22:12  + afdec599  Fit System 7 to the firmware display
2026-11-23 22:43  + 8ceb71d7  Add System 7 RAM options, transfer disk and touch probe
2026-11-23 23:03  + 66848ff3  Route firmware touch contacts to the System 7 mouse
2026-11-23 23:34  + 83e6481f  Decode ELAN touchscreen multi-contact reports
2026-11-24 00:19  + 13b4fcea  Tell the System 7 landing as a space opera
2026-11-24 00:26  + f416bfdc  Merge Atari GEM and System 7 UEFI experiments
2026-11-24 01:05  + 3a2208fe  Preview a System 7 touch keyboard in QEMU
2026-11-24 01:21  + 526ac2ee  Add a Macintosh keypad to the System 7 touch keyboard
2026-11-24 02:02  + 96d1beb9  Add a native Mac Toolbox touch keyboard
2026-11-24 03:35  + e7f80221  Redraw only changed keys in the native touch keyboard
````

</details>

<details>
<summary>Standalone RFL · 2026-12 · 4 commits</summary>

````text
2026-12-08 03:32  + 015d1536  Give experiment folders descriptive names and record their origins
2026-12-08 03:43  + b0bdcebc  Catalogue RFL applications, experiments, compiler tools and libraries
2026-12-08 03:49  + 8c5037d9  Index historical experiment names by their current paths
2026-12-08 04:00  + aef46214  Restore Mischievous Mike as the experiment name
````

</details>

<details>
<summary>Mikuseum · 2026-11 · 83 commits</summary>

````text
2026-11-22 05:33  c144a417  Bootstrap The Mike with an RFL QEMU controller
2026-11-22 05:59  78070502  Add a native PC-MOS viewer and agent keyboard handoff
2026-11-22 06:43  80e73e78  Open Mikuseum with a persistent PC-MOS exhibit and live guide
2026-11-22 06:52  ac71a4c4  Animate the Mikuseum guide and share the guest keyboard
2026-11-22 07:13  9eb3517f  Add Mikuseum display presets and preserve the original CRT
2026-11-22 14:44  2aa481ba  Align Mikuseum CRT presets to the Classic picture
2026-11-22 15:12  b24b8741  Give Mikuseum a persistent Codex field guide and a live exhibit catalog
2026-11-22 15:45  86022444  Animate the Field Guide while Codex is thinking
2026-11-22 15:55  567ca37c  Keep Mikuseum guests running in the gallery
2026-11-22 16:11  995a9972  Give Mikuseum’s guide downloads, rich chat, and saved conversations
2026-11-22 16:40  c0e80db8  Import archived museum disk images from the Field Guide
2026-11-22 16:49  40dd0d92  Queue and steer Mikuseum chat messages during a reply
2026-11-22 17:03  c68b9861  Teach Mikuseum guides about exhibits and improve guest input
2026-11-22 17:08  c39913ee  Use a valid label for Codex exhibit context
2026-11-22 17:16  8607e574  Keep the Mikuseum chat composer steady during replies
2026-11-22 17:26  af17d6aa  Move guest controls into the toolbar and add monitor full screen
2026-11-22 17:47  b1fafe71  Give the museum guide a writable guest transfer floppy
2026-11-22 17:58  de5f15e3  Make the Field Guide a resizable sidebar with exhibit-specific context
2026-11-22 18:08  38e13a88  Add guide-curated OS metadata and Markdown history to the gallery
2026-11-22 18:12  009fdaf8  Make guide announcements prominent and move agent reset to the toolbar
2026-11-22 18:32  2a46c123  Polish gallery controls and make guide text size adjustable
2026-11-22 18:53  d861aadd  Author boot media, support CD swaps, and streamline the guide composer
2026-11-22 20:23  0a8a169d  Read graphical guest frames and forward guest mouse input
2026-11-22 20:46  938f0605  Add persistent guest Ethernet and configurable guest RAM
2026-11-22 21:35  fd2a5dd0  Add gallery modes and uncaptured PS/2 pointer support
2026-11-22 21:53  d812a7ad  Add opt-in mouse lock for relative-pointer guests
2026-11-22 21:58  f0ec116d  Release guest mouse lock when keyboard focus leaves
2026-11-22 22:09  0e486c08  Ignore queued pointer motion from before recentering
2026-11-22 22:14  de6bca97  Resume macOS mouse events after recentering
2026-11-22 22:17  fa954b10  Keep the macOS cursor hidden during mouse lock
2026-11-22 22:57  06cf9bb5  Run Mikuseum Dev alongside the regular museum
2026-11-22 23:10  f32ee064  Add reusable guest disk templates to Mikuseum
2026-11-22 23:38  f8d6b852  Track relative guest pointers for Field Guide gestures
2026-11-22 23:58  2fd9a212  Boot classic Mac exhibits on QEMU’s Quadra 800
2026-11-22 23:58  9981f3ba  Dither the CRT output at drawable resolution
2026-11-23 00:28  84fa17ad  Add guest audio and persist Quadra PRAM
2026-11-23 00:54  859f54b5  Give Field Guides emulator and boot-media diagnostics
2026-11-23 01:28  bedc290f  Add native machine settings and Quadra HFS data disks
2026-11-23 01:42  81e745d7  Let saved Field Guide chats discover current museum tools
2026-11-23 02:04  5efab0b7  Add Bochs guest control and hardware recipes
2026-11-23 02:08  9fd5aca4  Surface Bochs startup diagnostics
2026-11-23 02:16  2fe329d2  Import compact Toast HFS images from archives
2026-11-23 02:48  12e4110d  Convert Macintosh MFS floppies to HFS transfer disks
2026-11-23 02:52  9013e355  Preserve Finder icon positions on converted MFS disks
2026-11-23 14:52  c65e4bdd  Document the Mikuseum OS roadmap
2026-11-23 15:12  4919e322  Boot PC-MOS from an RFL GTK gallery
2026-11-23 16:06  4eb00323  Give Field Guides an HFS media authoring toolkit
2026-11-23 16:19  b115e371  Enable the Field Guide's local media workbench
2026-11-23 16:36  ee26455d  Merge branch 'codex/mikuseum-media-toolkit'
2026-11-23 16:38  efb8956d  Keep GTK exhibits running through the host controls
2026-11-23 17:00  d1da3e06  Add an F12 hold for Screen Sharing capture
2026-11-23 17:09  90e6abf4  Merge branch 'main' into codex/mikuseum-os-guide
2026-11-23 17:33  baf2c271  Bring the live Field Guide to Mikuseum OS
2026-11-23 17:51  a7ac2d29  Plan persistent installs and Field Guide exhibit creation
2026-11-23 17:54  c8c99ea6  Document the Ubuntu HTTPS trust bundle
2026-11-23 18:00  b0828530  Document the complete Codex tool runtime
2026-11-23 18:04  ae5d6346  Preserve overlapping key holds in the guest viewer
2026-11-23 18:22  6547ab81  Merge branch 'codex/mikuseum-held-keys'
2026-11-23 18:30  28bbdc56  Merge branch 'codex/mikuseum-os-installs'
2026-11-23 18:30  548aab68  Install PC-MOS on a persistent Mikuseum OS disk
2026-11-23 18:55  ff8357e3  Give the Mikuseum OS Field Guide full Ubuntu host access
2026-11-23 19:29  6604bba8  Send Ctrl+Alt+Del directly to the Mikuseum guest
2026-11-23 19:45  f0197d53  Move Mikuseum Linux builds and previews to the Mini
2026-11-23 19:56  c10f725a  Keep guest keyboard input available beside the Field Guide
2026-11-23 20:35  24fdd3be  Let the Linux Field Guide add and install exhibits
2026-11-23 21:20  0d7187d1  Keep guest clicks and vintage arrow keys working on Ubuntu
2026-11-23 21:52  59315087  Boot Quadra 800 exhibits from the Ubuntu gallery
2026-11-23 21:54  0df997a9  Wait for BIOS text mode in the PC catalog smoke test
2026-11-23 22:14  911d98d0  Route Ubuntu exhibit audio through PipeWire
2026-11-23 22:40  bb52ca46  Add opt-in Ethernet to the Ubuntu gallery
2026-11-23 23:02  753982fd  Share files between Ubuntu museum exhibits
2026-11-23 23:53  1dca2015  Boot a dedicated Mikuseum session and restore its last view
2026-11-23 23:56  87de03bf  Include the Envy speaker firmware and mixer profiles
2026-11-24 00:00  90f2d7fb  Select the Mikuseum splash in the Ubuntu initramfs
2026-11-24 00:04  91a52817  Let the museum account start its X session
2026-11-24 00:37  0ae1cb91  Bring the museum grid and Field Guide to Mikuseum OS
2026-11-24 00:43  992f287a  Forward Command modifiers to focused guests
2026-11-24 00:51  a4a2a78b  Boot Quadra data disks alongside Museum Inbox on Linux
2026-11-24 00:52  ae241c92  Merge branch 'codex/mikuseum-command-keys'
2026-11-24 02:20  204c7e81  Boot HP Visualize B160L exhibits in Mikuseum OS
2026-11-24 16:18  9f54beac  Add trial boots and rollback for Mikuseum OS updates
2026-11-24 16:57  ff3fdb1d  Add Mikuseum Wi-Fi, host sound, and touch input controls
2026-11-24 18:53  e462eab6  Support direct touch and held menus in System 7 exhibits
````

</details>

<details>
<summary>Mikuseum · 2026-12 · 58 commits</summary>

````text
2026-12-03 16:51  229f7cff  Add follow-ups and agent replacement to the native Field Guide
2026-12-03 17:32  d27d9cac  Support precise VGA retrace timing for DOS exhibits
2026-12-03 21:50  c3cf8f34  Use unaccelerated relative mouse input for captured PC exhibits
2026-12-03 22:27  4798bb51  Pace PS/2 motion for the OPENSTEP mouse driver
2026-12-03 23:21  c48321bb  Send modifier-aware key symbols to native exhibits
2026-12-03 23:50  ee0ef4fa  Make the native exhibit gallery searchable and simplify its cards
2026-12-04 00:23  12ac6f31  Boot Apple DOS 3.3 with a persistent Museum Inbox drive
2026-12-04 00:37  dadde266  Add the original ProDOS User’s Disk and a persistent ProDOS Inbox
2026-12-04 10:49  36233710  Handle panel brightness keys and make Wi-Fi Settings dismissible
2026-12-04 11:09  5d165177  Record the CERN WorldWideWeb exhibit and Mini reproduction steps
2026-12-04 19:38  2aae8068  Bring PDP-7 Unix to the native gallery with a shared teletype and persistent RB disk
2026-12-04 20:12  84193700  Bring the June 1972 PDP-11 Unix C workbench to Mikuseum OS
2026-12-04 20:51  80054808  Exhibit Fourth Edition Unix and its C kernel on a PDP-11/45
2026-12-04 21:37  1eee41f3  Bring MIT ITS to the gallery with a resumable KS10 console
2026-12-04 21:57  eb239820  Read PDP teletype scrollback from the F12 museum menu
2026-12-04 23:30  5f3e6a41  Open the PDP paper roll by holding F11
2026-12-06 22:28  9924d13d  Add the Rockwell AIM-65 LED and thermal printer exhibit
2026-12-06 22:30  7a0239a8  Reap AIM-65 processes when the exhibit closes
2026-12-06 23:00  574599f2  Show the AIM-65 printer tape beside the live panel
2026-12-06 23:21  2183e4ea  Fit the AIM-65 symbolic assembler beside BASIC and verify its paper countdown
2026-12-06 23:56  2cb81a24  Add reusable virtual cassette decks and demonstrate AIM-65 tape-to-tape assembly
2026-12-07 00:26  90647d4b  Label the AIM-65 automatic printing control by its action
2026-12-07 02:30  1f26e140  Let AIM-65 visitors mute the physical printer independently of the paper tape
2026-12-07 17:10  0be97079  Boot a one-shot Rockwell AIM-65 BASIC demo on the M17 handheld
2026-12-07 17:31  e8671ca2  Load the AIM-65 Lights Out cassette and check handheld input on M17
2026-12-07 18:02  fe97c269  Record the M17 cassette, physical input and USB hub tests
2026-12-07 18:06  77820300  Record live M17 USB control transfers with the MacBook Air
2026-12-07 18:13  4480f7b8  Record the M17 powered USB hub and keypad comparison
2026-12-07 18:24  158154de  Test Rockwell USB host mode and link M17 BASIC to the Mac
2026-12-07 18:51  436dc08c  Measure the M17 USB host role and PHY power sense on battery
2026-12-07 19:01  94db9286  Test a powered dock with the M17 already acting as USB host
2026-12-07 19:09  b2de62b3  Record direct Rongta USB attachment in both M17 plug orientations
2026-12-07 19:28  fdb3e231  Trace USB attachment on the powered M17 dock
2026-12-08 00:03  7262ca11  Wire the AIM-65 reset, RUN/STEP switch and function keys
2026-12-08 00:22  18626679  Port Jennings' Microchess to the AIM-65 display and keyboard
2026-12-08 00:39  1099ed09  Print the entire Microchess board from the AIM keyboard
2026-12-08 00:52  fe550351  Choose and exchange sides in AIM-65 Microchess
2026-12-08 01:12  451c2755  Recognize and print AIM-65 Microchess endgames
2026-12-08 01:47  0314c399  Add MOS KIM-1 keypad exhibit and native cassette demo
2026-12-08 01:58  7d83b4ef  Master original keypad Microchess on a two-record KIM-1 cassette
2026-12-08 02:05  7242a2c2  Connect the KIM-1 keypad exhibit to an interactive serial teletype
2026-12-08 02:20  2073ea9c  Keep serial paper at the reader's scroll position
2026-12-08 03:01  f15f0e98  Add BBC Micro Model B programming workstation to Mikuseum OS
2026-12-08 03:39  dd70497b  Bring a playable PAL Commodore 64 workstation to Mikuseum OS
2026-12-08 18:50  2f812004  Add a switch-operated Altair 8800 to Mikuseum OS
2026-12-08 20:03  64ff7467  Put the operator notebook beside the Altair front panel
2026-12-08 20:39  0a191e5e  Connect the Altair teletype, BASIC cassette deck and Rongta printer
2026-12-08 21:06  6f207b29  Give Altair switches a click, follow TTY output and clarify exhibit menus
2026-12-08 21:14  defb62aa  Use the shared cassette shelf and recorder for the Altair
2026-12-08 21:30  273468f8  Use a single pointer on the interactive exhibit panels
2026-12-08 21:41  3e465394  Teach 21 + 21 on the KIM-1 keypad with the operator's notebook
2026-12-08 22:30  f47dad6c  Add optional mechanical key clicks to the KIM-1 keypad
2026-12-09 03:29  b4e884e4  Add the KIM-1 Expanded Workstation with KIM-5 assembly and MTU graphics
2026-12-09 23:11  49390168  Add the live Ripple I touchscreen exhibit to Mikuseum
2026-12-10 00:03  3699b9ad  Give Ripple I an operator notebook, panel sounds and Rongta output
2026-12-10 00:38  2b0f764b  Give Ripple I the shared cassette deck, tape speaker and operator lesson
2026-12-10 00:50  89f5fa42  Give the shared cassette deck a legible page in light and dark GTK themes
2026-12-10 01:09  8c8fee6f  Load three Ripple I CRT demos from a graphics cassette
````

</details>

<details>
<summary>Braintease · 2026-12 · 38 commits</summary>

````text
2026-12-09 18:24  e7f9ffa2  Boot an assembly resident monitor on the Riplix16 TEXT40 console
2026-12-09 18:35  dac2e5da  Give the Riplix16 monitor a cell-zero serial console
2026-12-09 18:50  c393e2fd  Show the selected Ripple cell and advance after a deposit
2026-12-09 18:59  24eba83c  Use the selected bank for Ripple monitor addresses and GO
2026-12-09 19:33  f6ee7a19  Add out-of-band STOP and warm reset to the Riplix16 monitor
2026-12-09 19:43  a7904fdc  Single-step a stopped Ripple program from the resident monitor
2026-12-09 19:59  33413a69  Use historical 64,000-address banks in the Riplix16 resident machine
2026-12-09 20:27  fbf4e4b6  Run standalone book programs with Riplix16 peripherals
2026-12-09 20:53  0a4bbb55  Add the Ripple Machine owner's manual draft
2026-12-09 20:55  33e15850  Correct two architecture docs to match RVM
2026-12-09 20:55  6d66eb1e  Book: stop four programs relying on zeroed registers
2026-12-09 21:13  193d2655  Riplix16: exercise three book lessons through the resident monitor
2026-12-09 21:45  3d766433  Book: write for the resident monitor
2026-12-09 21:48  c785981e  Book: build the monitor driver separately from shared tools
2026-12-09 21:52  b2a7e07d  Riplix16: capture guest screens and STOP after a counted run
2026-12-09 21:56  440c16e7  Book: add the preface and chapters 1 and 2
2026-12-09 22:07  80ec9766  Specify the Ripple I front panel
2026-12-09 22:10  2bdf273e  Ripple I panel spec: the panel is part of a machine with a terminal and screen
2026-12-09 22:14  8b33810f  Ripple I panel spec: add the PANEL/TERMINAL switch and the exhibit
2026-12-09 22:22  30d2fe56  Book: add Part VI, working at the machine
2026-12-09 22:27  6acff42e  Sketch the Ripple I enamel faceplate and sculpted keys
2026-12-09 22:32  605068ee  Give the Ripple I sigil a little more space between signs
2026-12-09 23:13  c54618c1  Run the Ripple I binary front panel on the native RVM
2026-12-09 23:16  2a869358  Check the current math device at the former controller address
2026-12-09 23:36  6d24ca0e  Book: the reader types in the first program, and a colophon
2026-12-09 23:43  f0e69e58  Book: add the front panel chapter
2026-12-09 23:53  cc3151e7  Book: let the Institute's staff sign six epigraphs
2026-12-10 00:11  9f42c61e  Book: front and back covers
2026-12-10 00:14  cd26e541  Sketch the Ripple I cassette recorder and first tape lesson
2026-12-10 00:38  460f9940  Add the Ripple I 300-baud cassette modem and resident save/load firmware
2026-12-10 00:55  63038133  Book: the tape recorder
2026-12-10 01:23  bc8bb334  Report cassette results at the Ripple I terminal and connect the local recorder
2026-12-10 01:29  ecefcee4  Book: the monitor now says how the tape went
2026-12-10 01:36  17920f85  Reopen Ripple I cassettes at the end for recording
2026-12-10 01:40  1efe8ede  Book: a cassette can be added to on another evening
2026-12-10 01:53  403ba8db  Book: typeset the PDF
2026-12-10 01:56  c162b694  Book: the FULL manual
2026-12-10 02:17  e64bd434  Fork rOS for Ripple II and archive cassette records on its work disk
````

</details>

<details>
<summary>AhiBasic · 2026-12 · 11 commits</summary>

````text
2026-12-02 01:51  3d186aeb  Ahibasic
2026-12-02 02:47  e6eada55  Sane basic dialect
2026-12-02 15:25  c447a9be  More syntax extensions
2026-12-02 21:12  6ff4550d  Really nice basic
2026-12-03 00:20  cf388f84  More basic, reference, book
2026-12-03 00:48  7af6a972  The book
2026-12-03 01:25  644d77e6  Updates
2026-12-03 02:56  a25fc24a  Enough for today :)
2026-12-03 22:33  c4a60ab8  Funny additions
2026-12-08 14:47  14c44165  AhiCardiac
2026-12-08 19:51  1a1cb844  Translation
````

</details>

<details>
<summary>Mikuseum · 2026-12, after the survey · 2 commits</summary>

````text
2026-12-10 16:05  25843c3e  Give Ripple I protected BASIC cassettes and a notebook lesson
2026-12-10 22:22  4f8e3606  Preserve the AIM-65 Brainfuck interpreter and cassette
````

</details>

<details>
<summary>Standalone RFL · 2026-12, after the survey · 1 commit</summary>

````text
2026-12-10 03:23  7f0f8f91  Merge Mischievous Mike's escape from the basics
````

</details>

<details>
<summary>Braintease · 2026-12, after the survey · 22 commits</summary>

````text
2026-12-10 02:41  8cb4db20  Bring the early Ripple C collection to the Ripple II DOS work disk
2026-12-10 02:58  79ff1b92  Add the historical archive, continued to December 10, 2026
2026-12-10 03:01  86cc8a55  Organize Ripple II applications and resolve commands through ROS.INI PATH
2026-12-10 03:30  11a39bcc  Ripple II: add DOS file services and the NC two-panel file manager
2026-12-10 03:31  382a981c  Archive: Mike escaped
2026-12-10 03:34  ae66b789  Ripple II: keep Commander panels legible across terminal themes
2026-12-10 03:40  f438b893  Ripple II: align Commander shortcuts below the complete function-key bar
2026-12-10 04:03  6013f0ee  Ripple II: pass guest arguments and edit source in Rift from DOS and Commander
2026-12-10 04:35  26bc344b  Ripple II: ship RedAs and LINK for guest assembly development
2026-12-10 05:31  7c72d2e0  Ripple II: build AhiBasic in guest RedAs and run BASIC scripts from DOS
2026-12-10 06:03  dabaa181  Ripple II: let BASIC rebuild itself with a guest build script
2026-12-10 06:46  3718b2fd  Ripple II: bootstrap Oberon modules with guest RedAs
2026-12-10 07:05  e2daf028  Ripple II: compile local variables and control flow for the Oberon walking room
2026-12-10 07:25  fc808ec0  Ripple II: build graphical freight puzzle and compile part of OBC in Oberon
2026-12-10 07:31  8b40185b  RVM: reacquire raw keyboard input after switching to graphics
2026-12-10 07:50  deea3d7a  Ripple II: stream SokEvo levels from DOS files in Oberon
2026-12-10 08:28  428caf56  Ripple II: guard guest arithmetic and calls, improve DOS, and separate Freight
2026-12-10 16:05  8d56acb5  Ripple I: boot the shared AhiBasic interpreter from cassette
2026-12-10 18:08  46f07abc  Ripple II: edit Brainfuck input at the cursor and interrupt loops
2026-12-10 20:26  36e5a347  Ripple II: host the stock Ripple I monitor and cassette records under DOS
2026-12-10 21:07  ec75693e  Ripple II: host IRQs and boot the original AhiBasic cassette under DOS
2026-12-10 21:52  73bbf978  Run the Ripple I graphics, disk and inner-MMU lessons under rOS
````

</details>
