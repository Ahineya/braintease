# Ripple I cassette recorder

The implemented addresses, wire format, reference WAV and tested key sequences are in the [cassette reference](../arch/ripple-i-cassette.md).

Original design brief for the exhibit and the book. The first experiment is to save a
program entered by hand, cold-start an empty machine, and recover it from a
recording that also plays on an ordinary computer.

## The first cassette

1. Enter the notebook's three instructions at `I 1:0200`, run them and find
   42 at `D 3:0105`.
2. Open **Cassettes** (Alt+C). Make a blank labeled *My first 42*, load it in
   recorder 1, and press **Record**. Return to the machine. Record arms the
   deck. The counter waits for the guest to switch on the motor.
3. Enter four words in the tape routine's parameter block: instruction space,
   bank 1, offset 0200, count 3. Call the resident save routine. The motor
   starts, the leader sounds, the data follows, and the motor stops on
   completion. Press **Stop** to release Record.
4. End the exhibit and cold-start it. Examine `I 1:0200`: its opcode is
   `0042` hex, the empty NOP. Warm RESET would have preserved the program.
5. Mount the tape, rewind it and press **Play**. Call the resident load routine.
   The recording supplies the destination. The routine returns the loaded
   space, bank, offset and count. Leave execution to the operator.
6. Examine the three instructions. Run from `I 1:0200` and inspect `D 3:0105`
   again. For a stronger test, change the immediate from 0015 to 0014, append
   a second recording, and land on 42 or 40 depending on which one you play.

The paper label names the physical cassette. Each save lays down one recording
at the counter. **To end** and Record append. Recording in the middle replaces
the samples the head travels over. Rewind, Eject, the moving reels, the counter
and write protection use the museum's existing cassette controls. **Listen**
lets visitors hear the tape independently of panel clicks.

## What software can operate

The operator controls the transport. A dedicated cassette modem connects to
the existing device mailbox in data bank 0 at words 27–31. A guest program
can use the modem directly. The terminal remains available for prompts and
errors while the tape runs. See the [mailbox](../arch/mmio.md).

| Proposed modem operation | Effect |
| --- | --- |
| Sense | Report the deck and medium, armed transport, motor, read/write readiness, end of tape, and faults. Also serves as a presence probe on older runners. |
| Motor on/off | Start an armed transport or stop tape motion at the current counter. |
| Receive one octet | Deliver the next decoded byte or report that it is not ready. Silence in the middle of a tape is distinct from reaching its end. |
| Transmit one octet | Accept a byte when the transmitter is ready. Expose a drained indication so the guest can finish the last stop bit before turning the motor off. |

The guest polls or yields between retries. Empty deck, write protection, a
stopped transport and a bad recording should each give a recognizable result.
A cold boot or warm RESET releases the motor and any pending operation. An
interrupted recording can leave an incomplete final block. Entering the deck
screen must allow a running guest to keep transferring. Headless tests should
advance a deterministic tape clock without waiting for the speaker or wall time.

## What lives in firmware

Two small assembly routines, provisionally called **TSAVE** and **TLOAD**, live
in instruction bank 0. Give each a published callable entry. The binary panel
can select that address and run it. The terminal can use its existing `G`
command. TLOAD is there at cold boot, even with visitor memory empty.

Reserve a small parameter/result block in monitor-owned memory, visible from
either console. Use hex 0000 for instruction space and 0001 for data space.
Counts are instructions in I and sixteen-bit words in D. A tape call reports
success or a specific failure in memory so a panel-only operator can read it.
The serial console can also print a short result. Calling a tape routine with
`G` starts a new call and discards any suspended continuation, as it does today.
The example saves the three program instructions.

TSAVE uses LOADC for instruction space and LOAD for data. TLOAD checks each
block before depositing with STORC or STORE. Validate the whole destination
range before the first deposit. For the first version, offer visitor code in
bank 1 below the return sentinel, and ordinary data in banks 1 and 2. The
monitor, I/O registers and saved processor state stay outside the loader's
destinations. Other software can still use the raw modem.

Choose entry addresses, scratch space and the result codes with the book
author after checking **both** linked monitor images. Preserve the published
[visitor reservations](../../rvm/examples/riplix16/README.md#addresses-reserved-for-visitors).

## What travels on the tape

The portable medium is one mono 16-bit PCM WAV. Propose 44,100 Hz, 300 baud,
1,200 Hz for zero, and 2,400 Hz for one. Each bit lasts 147 samples at this
rate. Frame each byte with a zero start bit, eight data bits least-significant
first, and a one stop bit. Start a recording with a recognizable mark-tone
leader and sync. The modem supplies the leader when recording starts and converts
bytes to tones. The firmware writes the sync, header, payload and CRC bytes.
Playback must decode the samples, including after the WAV
has been renamed or copied to a fresh shelf. Other exhibits can play the
audio; each machine's firmware defines which records it understands.

One recording describes one contiguous range in one bank. Its header gives
the format version, I/D space, bank, starting offset and element count.
Use Ripple's existing eight-octet instruction layout and two little-endian
octets per data word. For example, the 24 payload octets of the first tape follow.

```text
0e 00 07 00 15 00 00 00    LI  A0, 21
01 00 05 00 07 00 07 00    ADD RV0, A0, A0
19 00 00 00 00 00 00 00    BRK
```

Protect the header and each numbered payload block with a CRC. Small blocks
let the assembly routine verify a block in scratch RAM before writing it. A
damaged or truncated block reports failure and how many elements were
restored. Earlier verified blocks remain in memory. Freeze the exact leader,
sync, block length, CRC parameters and byte sequence against a golden WAV
and an independent decoder before printing them in the book. See the
[existing instruction encoding](../arch/bulk-io.md#descriptor).

## Proof for the exhibit and book

- Operate the save/load round trip entirely with the panel, then repeat via
  the terminal. Produce the notebook's address, hex, binary and keypress rows
  from the same checked example.
- Move only the WAV to a second empty library and recover 42. Repeat with two
  sequential recordings and with a data word containing different high and
  low octets at the same numerical address as code.
- Exercise a wrong transport setting, a protected master, an interrupted save,
  a corrupted payload and a truncated tape. An incomplete load never reports
  success or starts the program.
- Compare the headless counter, decoded bytes and resulting memory with the
  interactive deck, once with its speaker muted and once audible.
