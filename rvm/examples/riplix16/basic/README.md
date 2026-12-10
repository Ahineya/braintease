# AhiBasic on a Ripple I cassette

Start Ripple I in TERMINAL and choose CRT. On the cassette shelf select
**AhiBasic**, choose **Load in 1**, rewind, and arm **Play**. **Fast tape**
plays the same 300-baud recording at up to 32× speed. The interpreter master
runs about 20 minutes at normal speed.

1. Type `G 0:4` and wait for `Tape OK.` at the monitor.
2. Type `G 1:0200` and leave the tape playing. The bootstrap loads the remaining
   two records. The CRT prints `AhiBasic / Ripple I` and `READY`.
3. Try `PRINT 20.5+21.5`. To play Lights Out, mount **Lights Out**, rewind,
   arm Play, then type `LOAD`. Use `LIST` to read the program and `RUN` to play.
4. Change a numbered line or enter a new program. Mount a blank visitor cassette
   and arm **Record**. Type `SAVE` and wait for `READY`. To append to an
   existing recording, choose **To end** before arming Record.
5. On the next cold boot, load the interpreter again, mount your visitor
   cassette, rewind, arm Play and use `LOAD`. Each `LOAD` reads one listing.
   `BYE` returns to the resident monitor.

Program cassettes hold editable numbered lines. A load checks the record
destination and checksum, then validates the entire listing in staging before
replacing your program. A transport or format error returns to READY.
The DOS edition owns the disk, file-management and child-process commands.

## Build and verify

From the braintease root, using the release rasm, rlink and ripple-i binaries:

```sh
python3 rvm/examples/riplix16/basic/build.py /tmp/ripple-basic-masters
python3 rvm/examples/riplix16/basic/check.py target/release/ripple-i /tmp/ripple-basic-masters
```

The builder takes the interpreter, parser, fixed-point arithmetic, strings and
control flow from the Ripple II RedAs sources in `ripple-ii/basic`. The
`layout` annotations select bank operands and limits for this edition. The
host assembler emits the recording, and the hardware executes its instructions.
The shared source still assembles inside DOS with RedAs. No OS or DOS entry
stub is on the master.

| Visitor memory | Use |
| --- | --- |
| I 1:0200 onward | Bootstrap and destination-checked RIT1 driver, then the interpreter |
| D 1:0000–17F7 | Initialized data, BASIC state and input buffers |
| D 1:17F8–17FD | Monitor return context and bootstrap stage |
| D 1:1800–3FFF | Upward-growing stack |
| D 1:4000–5FFF | Up to 192 named variables and descriptors |
| D 1:6000–BFFF | Array storage |
| D 1:C000–CFFF | 16 temporary strings |
| D 1:D100–F8FF | Up to 40 allocated strings |
| D 2:0000–7FFF | Line count and up to 127 editable lines of 254 characters |
| D 2:8000 onward | Staging for the current program cassette record |

Each master record uses the monitor's RIT1 framing. The interpreter cassette
has three consecutive records (bootstrap code, interpreter code, static data).
The bootstrap checks each destination and length before loading it. A BASIC
program is one RIT1 data record addressed to D 2:8000. Its first words are
4241 hex, 0131 hex, and the line count. Each line contains a 16-bit line
number, a character count, then two characters per word, low byte first,
with zero padding for an odd length. Line numbers are strictly increasing.
SAVE writes through the resident monitor's TSAVE vector. LOAD uses the same
RIT1 decoder with a destination check before the first deposit.
