# Ripple I cassette recorder

Ripple I has one cassette modem on the device mailbox and two resident assembly
entry points. Both console configurations use this ABI. The panel starts in
the empty visitor work bank as before.

## First recording

With the notebook’s 21 + 21 already at I 1:0200, open **Cassettes** (Alt+C).
Enter a name, choose **New blank tape**, **Load in 1**, and **Record**.
Return to the machine. On the terminal, enter one command per line.

```text
D 3:80
W 0
W 1
W 200
W 3
G 0:3
D 3:84
```

The last command should show 0000. Enter advances to 0085, which should
show 0003.

On a direct terminal call to TSAVE or TLOAD, the return message is followed
by `Tape OK.` or `Tape error HHHH.`, with the four hex digits from D 3:0084.
The standalone [monitor launcher](../../rvm/examples/riplix16/README.md#local-cassette-recorder)
has an empty recorder by default. An explicit WAV can be mounted before boot.

The same deposits through the front panel follow. E means Enter.

```text
1101 11 E   10 10000000 E                  select D 3:0080
0 0 E   0 1 E   0 1000000000 E   0 11 E   write the four parameters
1100 0 E   10 11 E   1110 E                call TSAVE
1101 11 E   10 10000100 E                  inspect status, then E for count
```

Stop the transport. Close and reopen Ripple I for empty RAM. Open Cassettes,
load the tape, rewind and arm Play. On the terminal enter `G 0:4`; on the
panel use `1100 0 E   10 100 E   1110 E`. The tape supplies its destination.
Inspect the restored instructions and run `G 1:200`. BRK leaves 002A in the
saved RV0 at D 3:0105. To append the 40 variant, change the LI immediate
from 0015 to 0014, choose **To end**, **Record**, then save the same range.
Rewind and run TLOAD once for the first program and again for the second.

## Firmware

| Location (hex) | Meaning |
| --- | --- |
| I 0:0003 | TSAVE. Record must be armed. |
| I 0:0004 | TLOAD. Play must be armed. Returns to the caller. |
| D 3:0080 | Space, 0 for code, 1 for data |
| D 3:0081 | Bank |
| D 3:0082 | First offset |
| D 3:0083 | Element count, in instructions or 16-bit data words |
| D 3:0084 | Result. FFFF during a call; 0000 on success. |
| D 3:0085 | Number of elements transferred in complete, verified blocks |
| D 3:0088–008B | Mailbox descriptor |
| D 3:008C–008D | Firmware return link |
| D 3:0090–00CF | One block’s staging buffer |
| D 3:00D0–00D3 | Candidate header |

TSAVE and TLOAD clobber working registers and preserve the return link. Only
I bank 1 offsets 0000–F9FE and D banks 1–2 offsets 0000–F9FF are accepted.
The count must be nonzero and fit entirely in one bank. TLOAD checks the
header, publishes its four words, then checks each complete block before
depositing it. A later error leaves earlier verified blocks in place.
Warm RESET preserves visitor RAM and the mounted tape and releases the motor.
After STOP, continuing an interrupted byte transfer can return a transport
error. Reposition and call the routine again to repeat the transfer.

| Result (hex) | Meaning |
| --- | --- |
| 0001 | Modem command unavailable on this runner |
| 000A | File I/O error |
| 000B | Empty deck |
| 000C | Wrong or stopped transport |
| 000D | Write protection |
| 000E | End of tape, including an incomplete final record |
| 000F | Bad tone or serial framing within an octet |
| 0010 | Wrong sync/version or block number |
| 0011 | CRC mismatch |
| 0012 | Invalid space, bank, offset or count |

## Raw modem

The device command is 0400 hex. Select the descriptor bank and offset in
D 0:001B and 001C, issue the command at 001D and read status at 001E.
The version-1 descriptor is four words: `1, 4, operation, value`. An absent
device reports the existing unknown-command status. An unready octet
reports 0008 and the caller retries. RX returns an octet in value; TX takes
an octet in value. TX success means that its stop bit has passed the head.

| Operation | Action |
| --- | --- |
| 0 | Sense, returning a bit mask in value |
| 1 | Motor on with Play armed |
| 2 | Motor on with Record armed, starting a mark leader |
| 3 | Motor off, leaving the arm and counter in place |
| 4 | Receive one octet |
| 5 | Transmit one octet (0–255) |

Sense bits from least significant upward: medium present, Play armed,
Record armed, motor, write protected, end of medium, receive ready,
transmit ready, transmitter drained, latched fault, silence detected.
The synchronous transmitter has no queued stop bits. The independent
Listen switch monitors the samples that pass the head; fast mode mutes it.

## WAV and record format, version 1

Mono signed 16-bit little-endian PCM, 44,100 samples/second. A bit occupies
147 samples. Space has four 1,200 Hz cycles; mark has eight 2,400 Hz cycles.
The leader is 300 mark bits (one second). Every octet has one space start bit,
eight data bits in least-significant-first order, and one mark stop bit.
All words below are little-endian. There is no inter-block leader.

1. Header: ASCII `RIT1`, then space, bank, offset, count (four words), then
   a CRC word over those 12 octets.
2. Each block: sequence word starting at zero, up to 128 payload octets,
   then a CRC word over the sequence and payload. The header count determines
   the exact last block length. A data word takes two octets. An instruction
   takes eight (opcode, operand 1, operand 2, operand 3, each a word).
3. Each CRC starts at FFFF, uses polynomial 1021 with no reflection and no
   final XOR (CRC-16/CCITT-FALSE), and is written low byte first.

The [reference cassette](../../rvm/examples/riplix16/first-42.wav) is a
guest TSAVE made from front-panel entries. It is exactly 105,840 samples
(2.400 seconds). Its complete 42-octet stream follows.

```text
52 49 54 31 00 00 01 00 00 02 03 00 1a 7c
00 00
0e 00 07 00 15 00 00 00
01 00 05 00 07 00 07 00
19 00 00 00 00 00 00 00
94 ed
```

SHA-256 of the WAV is
`5755bd8b9e15ad1a11f04feffadc1a2a9d9d9a568edca111edf81d43aebdef29`.

## Headless check

`ripple-i --serve` accepts an optional `tape` object per request. Examples:

```json
{"tape":{"op":"mount","path":"/path/to/recording.wav","read_only":true}}
{"tape":{"op":"rewind"}}
{"tape":{"op":"play"}}
{"tape":{"op":"fast"}}
{"advance":64000,"tape_samples":1470}
```

The other operations are record, stop, end, eject, normal, listen and mute.
The clock grant is elapsed 44,100 Hz samples; fast mode multiplies it by 32.
The reply gives the actual tape position and length in samples, arm, motor,
medium name, protection and speed. With Listen on at normal speed it also
returns signed PCM samples in `tape_pcm`. Copies of the WAV need no sidecar.
The current modem targets digital cassette images at their recorded sample
rate. Analog speed drift and arbitrary-rate microphone captures are untested.

From the repository root, the independent decoder and two-console exercise run with:

```sh
cargo build --release --locked -p rvm --bin ripple-i
python3 rvm/examples/riplix16/test_cassette.py target/release/ripple-i
```
