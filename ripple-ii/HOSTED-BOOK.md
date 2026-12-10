# The Ripple book on the hosted Ripple I

All 73 assembly listings in the December 10 draft run from the original serial
monitor inside RIPPLE1.RXE. The audit used coding sheets from manuscript SHA-256
`b1445d2936b648d909c4187718fcf4c80de361e9608464adbd9e663519afe1c1`.
Each listing started on a disposable Ripple II DOS disk.

| Result | Listings | Observation |
| --- | ---: | --- |
| Finished with the available observations | 70 | Compared the requested output, registers, code, data and pictures with the standalone runner. Some lessons specify only that the visitor returns or stops. |
| Ran until STOP | 2 | The monitor regained control of both intentional loops. The keyboard STOP is asynchronous. |
| Reported the hosted hardware profile | 1 | The capability request succeeds, with 256 keys and capability word `261F` hex when the private disk is installed. |

## Observations worth repeating

- The bank-end CALL returns with offset FA00 still in the link register. Its
  target runs twice and leaves T0 equal to 2.
- The text pages matched in all 1,000 cells, including attributes. The RGB565
  checks compare the actual device frames byte for byte, including the second
  frame of “Two dots, allegedly” and frame 91 of “The sketching machine.”
  Tick-based keyboard replay produces HELLO in “Taking dictation.”
- The storage ports and DMA share the guest disk. “Remember me” goes from dirty
  to clean on COMMIT. The DOS integration test writes CAFE via the block port,
  commits it, exits and reads FE CA directly from the backing file.
- An inner system call prints HI, protection faults produce 32551, and two
  inner maps send the same virtual address to different data banks. Retrying
  the write in “The copy that waits” changes 30 to 31 in the copy and leaves
  the original at 30.

## Running a resolved listing

Build the current RVM and DOS application, then supply the single-listing
JSON used by the standalone book monitor. These commands start the stock
monitor, type the deposits, run the visitor, and return to DOS.

```sh
make -C ripple-ii tools
make -C ripple-ii images
python3 ripple-ii/tools/hosted_book.py listing.json --then REGS --then 'D 2:0000'
python3 ripple-ii/tools/hosted_book.py sketch.json --raw-frame last.rgb565 --capture-frame 91
```

Use `--interpreter` for reference execution, `--rit` for a decoded cassette
and `--stop` for a keyboard STOP. The tool accepts the book's structured key
events. Frame capture runs on a separate copy of the same disposable disk.
The independent standalone runner still supplies per-instruction traces.

## What the two levels own

The outer DOS process owns the real exception vector, interval timer, shadow
tables and physical disk. The hosted Ripple I owns its virtual supervisor
state, interrupt frame and maps. A page miss walks those tables in Ripple I
RAM, checks permissions and installs a hardware mapping to that guest's bank.
The faulting instruction retries on the same CPU. Inner exceptions instead
enter the Ripple I program's own vector. A supervisor can repair a read-only
page, flush and IRET. STOP saves the inner execution mode with the rest of the
visitor state, and temporarily restores the monitor's console and maps.

The hosted profile includes terminal output, a tick clock, structured input,
TEXT40, legacy and extended RGB565, bounded memory transfers, a cassette and
the private work disk. The capability word describes that profile. The DOS
volume, network and audio devices remain under the outer machine's control.
