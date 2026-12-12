# 80BF88 tape travel and arithmetic fusion

The CPU at `791bc00f` expands to 82,298,098 pointer commands. Its macros often
return to a row origin and immediately walk back across the same cells. Going
directly to the next cell access cuts the image to 36,827,428 pointer commands
while retaining the original cell layout. The experiment uses the 690-cell
16-bit CPU tape and the motherboard byte protocol. Every CPU image uses the
standard eight Brainfuck commands.

## Literal tape travel

These are **executed** `<` and `>` commands. The first trace runs the original
IBM BIOS from reset through its first read of physical address `FE0B0h`. The
second runs the separate RAM and port ROM in `fixtures/check-byte-bus.py`. It
sets AL, writes and reads RAM, outputs AL to port 80h and stops. Every variant
produced byte-identical output on both traces.

| Layout | Pointer commands in image | BIOS prefix | RAM and port ROM |
|---|---:|---:|---:|
| Original | 82,298,098 | 56,927,223 | 3,335,890 |
| Direct routes, original cells | 36,827,428 | 18,565,073 | 1,633,916 |
| One contiguous array per bit lane | 245,531,728 | 35,079,910 | 3,508,566 |
| Scratch placement fitted to the expanded image | 31,787,772 | 18,282,969 | 1,597,586 |
| Scratch placement fitted to the BIOS trace | 33,375,138 | **11,334,797** | **1,366,820** |

The linker checks every pointer excursion and verifies that each loop returns
to its entry cell. It then retains all arithmetic, I/O and bracket commands,
routes directly between them and restores the final pointer. In the lane-major
trial, physical cell `70 + 31 * bit + lane` becomes `70 + 20 * lane + bit`.
The host's register initialization and probes use that same formula for this
trial. Both scratch-placement variants preserve the normal machine interface.

The fitter minimizes the sum of edge frequency times physical distance. It
tries all permitted two-cell swaps and applies the largest improvement until
no pair improves the objective. The static fit fixes the header. The
trace-guided fit also allows private header scratch to move. There are 316
movable cells in the static fit and 365 in the guided fit. Both pin the
architectural register bits, host-visible header cells and four-cell halving
groups. Training uses the BIOS prefix alone. The RAM and port ROM is
a held-out check.

With those pins, **9,497,172 moves is a lower bound** for the BIOS trace.
For each fixed cell, assign its most frequent movable neighbors the nearest
distinct available slots. Count the exact lengths of fixed-to-fixed edges
and charge one cell for each movable-to-movable edge. Different fixed cells
may claim the same slot in this relaxation. Even a globally optimal placement
can therefore save at most another 16.2% of the fitted layout's moves on
this trace. The tool exports the weighted graph and accepts a permutation
from a different solver. In the direct layout, 375,219 trips between the
low clock word and its copy scratch alone cost 4,877,847 moves. After fitting,
the most expensive remaining pair is the bus data byte and bit zero of the
halving input lane. Their 23,251 trips cost 1,697,323 moves. Both cells are
pinned in this experiment.

## Cold boot and DIR

Release JIT on ARM64 macOS, 32 KiB configured RAM, original IBM BIOS and
PC DOS 1.00. The date and command came through the emulated keyboard.
Each interval ends after COMMAND.COM prints its prompt and the BIOS is
waiting for a key. Timers start after loading the expanded image and
preparing the JIT. On the clean release build, loading and parsing the
original image took 0.360 s and preparing the JIT took 0.032 s. Hot
compilation and motherboard service are included in the phase timers.

| JIT and tape layout | Cold reset to first `A>` (s) | `DIR` to next `A>` (s) |
|---|---:|---:|
| Previous JIT, original layout (two runs) | 104.805–122.722 | 29.991–35.891 |
| Previous JIT, direct routes | 105.380 | 24.788 |
| Previous JIT, lane-major | 93.893 | 23.630 |
| Previous JIT, static placement | 96.645 | 28.457 |
| Previous JIT, trace-guided placement | 101.069 | 23.089 |
| Fused JIT, original layout | 74.578 | 20.051 |
| Fused JIT, trace-guided placement | 62.214 | 16.384 |

Taking direct routes reduced full-run BF dispatches by 0.36%. Starting from
those routes, all four placements produced identical BF and native dispatch
counts in each phase. The runner collapses contiguous pointer moves during
parsing, so a long walk can cost one dispatch. The lane-major image produced over six
times as many pointer commands as the direct image. Cold boot times varied
even on the same binary. The table gives one full-machine run per layout
comparison except where marked.
The fitted placement is available as an offline experiment.

The shipped JIT fuses consecutive arithmetic, pointer updates and common
cell-transfer loops in its Rust fallback. It preserves the dispatch budget,
tape bounds and checkpoint representation. In an interleaved on/off test on
the original layout, the BIOS 16 KiB FF-to-55 RAM pass took a median of
5.961 s without fusion and 4.150 s with it (30.4% less wall time, four
runs per setting). Median whole-process CPU time, including setup, fell from
6.354 to 4.635 s. Each run executed 1,966,073 guest clocks and 561,102,252 BF
dispatches, with 16,384 parity reads.

Across all cold runs, reset to the first prompt took 50,363,259 guest clocks,
followed by 11,694,807 for `DIR`. All four phase digests matched, with
70,857,118 outgoing BF bytes and final digest `15d5ef0e2c958802`.
The original and trace-guided layouts each passed
3,007,000 hardware captures across all 323 opcode groups, including retired
registers, defined flags, final queue and per-clock bus samples.

### Clock carry on the BF tape

The experimental branch `codex/80bf88-clock-carry` increments the clock's low
word in place and uses a short scan to select the carry into the high word.
A literal BF check covered every low word with two high words, including
wraparound, for 131,072 cases. Each increment took 60–66 pointer commands
including the trip from and back to the tape origin. This reduced travel in
the BIOS prefix to 21,375,289 moves with the original cell layout.

With the previous JIT and its scan cache, this version took 141.611 s to the
first prompt and 36.377 s for `DIR`. Checking the next two cells for zero
before initializing the scan cache yielded 111.871 s and 29.850 s.
On the separate FF-to-55 RAM pass this short-scan check reduced the
median from 6.720 to 5.964 s (two runs per setting). Both clock variants
passed the 656-case timing fixture and produced the same clocked boot and
command bus digests.

## Reproduce the placement experiment

These commands run from the repository root with the three normal boot images
in `build/80bf88/media`.

```sh
scripts/run-80bf88.sh --jit --build-only
out=build/80bf88
lab=$out/layout
mkdir -p "$lab"
rustc --edition 2021 -O 80BF88/experiments/tape-layout.rs -o "$lab/tape-layout"
tool=$lab/tape-layout
"$tool" trace "$out/run-io.bf" "$lab/reset.edges" "$out/media/5700051.bin" > "$lab/reset.bus"
"$tool" emit direct "$out/run-io.bf" "$lab/direct.bf"
"$tool" emit static "$out/run-io.bf" "$lab/static.bf"
"$tool" emit guided "$out/run-io.bf" "$lab/guided.bf" "$lab/reset.edges"
"$tool" trace "$lab/guided.bf" "$lab/guided.edges" "$out/media/5700051.bin" > "$lab/guided.bus"
cmp "$lab/reset.bus" "$lab/guided.bus"
"$out/cargo-jit/release/bf8088-check" --profile-boot --jit "$lab/guided.bf" \
    "$out/media/5700051.bin" "$out/media/BASIC100.rom" "$out/media/PCDOS100.img"
```

The `edges` subcommand writes static access weights. Each line of an edge
file gives two logical cell indices and their frequency. Placement files
contain `logical physical` pairs and cover all 690 cells. `emit mapped`
applies a saved placement to another image. Use the boot image's placement
on the independent timing probe to replay the hardware captures.

```sh
"$out/cargo/release/bfm" expand 80BF88/timing.bfm --strip-comments -o "$lab/timing.bf"
"$tool" emit mapped "$lab/timing.bf" "$lab/guided-timing.bf" "$lab/guided.bf.map"
python3 80BF88/check-corpus.py --jit --timing-image "$lab/guided-timing.bf"
```

`trace` without a BIOS consumes recorded reply bytes on stdin and emits the
CPU's request bytes on stdout. It follows data-dependent pointer movement
and counts executed moves even when successive moves cancel. The following command
replays the held-out check against its golden stream.

```sh
python3 80BF88/fixtures/check-byte-bus.py "$lab/guided.bf" \
    sh -c 'exec "$1" trace "$3" "$2"' sh "$tool" "$lab/port-rom.edges"
```
