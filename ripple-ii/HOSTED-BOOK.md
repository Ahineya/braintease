# The Ripple book on the hosted Ripple I

The December 10 draft contains 73 assembly listings. For this check we assembled
its actual coding sheets, entered them at the stock serial monitor in
`RIPPLE1.RXE`, and compared what came back with the author's standalone runner.
Each run booted a disposable Ripple II DOS volume. The draft tested had SHA-256
`b1445d2936b648d909c4187718fcf4c80de361e9608464adbd9e663519afe1c1`.

| Result | Listings | What was checked |
| --- | ---: | --- |
| Matched the available observations | 51 | Output through BRK or RET, requested registers, and requested code and data cells. Some listings promise only a stop or a return. |
| Deliberately endless | 2 | Both responded to STOP. The unacknowledged IRQ handler accumulated visits in S0 while the interrupted program made zero progress in S1. The STOP point depends on keyboard timing. |
| Host-specific capability result | 1 | “What can you do?” succeeds and reports a 256-key namespace. Its capability word is 2002 hex for the beat and HOST_IDLE. |
| Require other hardware or semantics | 19 | See the groups below. |

“An interruption” printed `A*B`. “Five visits” reached five interrupts after
243 iterations of its work instruction. “Two programs at once” changed the
saved return address on each context switch. Its complete A/B output and both
memory notebooks matched the standalone machine. The alternating output was
also checked with the Rust interpreter. “One second, please” observed 35 beats
and 1,000 milliseconds. The debug instruction timer and the beat clock are
independent.

## Remaining 19 listings

| Count | Examples | What is needed |
| ---: | --- | --- |
| 8 | Hello, in the middle; The paint chart; A carpet; Two dots, allegedly; Sunset; A thousand cells in one go; Ripples; The sketching machine | Guest TEXT40 and bitmap scanout, followed by bounded framebuffer and bulk-memory forms. The sketch also uses input events. |
| 5 | Remember me; Saving a subroutine, and loading it somewhere else; The saver; The loader; Four cells to the disk, in one go | An independent guest block device. Back its sector and commit operations with a DOS image file. Translate and bound both ends of bulk transfers. Keep the outer FAT volume private. |
| 1 | Taking dictation | A guest key-event queue with deterministic tick-based replay. This lesson reads structured events. Ordinary serial input already works in AhiBasic. |
| 4 | A guest, and a host; A bad guest, and a patient host; Two guests in the same room; The copy that waits | Guest-controlled supervisor/user mode, traps and map roots, including precise copy-on-write retry. |
| 1 | A CALL in the last place | Bare mode can fetch I 0:FA00 as the first instruction of bank 1 while still exposing the original PC. The physical user MMU rejects that offset. The RXE reports the fault and returns to DOS. Data offsets spilling into a valid adjacent bank already work. |

## Running a resolved listing

After building the DOS images, pass the same single-listing JSON used by
`book_monitor.py`. This types the data and instruction deposits, runs the
visitor, issues the requested monitor commands, and returns the serial
transcript. The temporary disk is discarded afterward.

```sh
python3 ripple-ii/tools/hosted_book.py listing.json --then REGS --then 'D 2:0000'
```

Use `--rit first42.rit` for decoded cassette input, `--interpreter` for a
second execution engine, or `--stop` for a keyboard STOP during a running
listing. This last option exercises the visitor control and does not select
a precise retirement count. Structured key replay and frame capture belong
with the upcoming input and display devices.

## How the four inner-MMU lessons could stay on one CPU

Give the hosted Ripple I its own virtual supervisor state, exception frame,
fault address and map roots. Build validated shadow mappings that compose an
inner virtual address with the hosted Ripple I's physical address, then with
the actual Ripple II bank. A guest table entry can only name memory belonging
to that Ripple I. Intersect the permissions at both levels and invalidate
the shadows when guest tables or map controls change.

Deliver inner SYSCALL, protection and copy-on-write faults to the inner handler.
Preserve its interrupted registers and its retry PC until IRET. Ordinary
arithmetic, branches and mapped memory accesses can continue to retire on the
real Ripple II CPU. DOS must still be able to stop execution while an inner
handler is active.

Two hardware details need their own design review. CSRR MODE currently reads
the outer user bit without a trap. An optional per-guest intercept for
sensitive reads would let the RXE return the inner mode and features. The
out-of-bank CALL lesson needs a precisely defined fetch alias that preserves
the guest-visible PC until the instruction retires. These are proposals.
Neither requires an interpreter for the entire instruction set.
