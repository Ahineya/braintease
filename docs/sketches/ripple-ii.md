# Ripple II: the design so far

Sketches, not specifications. The pictures are [the machine](ripple-ii.png), with its modules and keyboard, and [the side unit](ripple-ii-side-unit.png).

## The machine

- One body: gold roof, the Ripple I header with its three diagonal stripes, the screen, four slots in a gold belt, the keyboard.
- No rows of lamps. One lamp for power, and one on a module that needs it.
- The four slots are identical, and every module fits every slot. One disk drive and three covers come fitted.
- Modules: cover, disk drive, cassette recorder, line unit, operator's panel, cartridge slot, drawer.
- 73 keys. The arrows are half keys, with up and down sharing one whole key. `<[+-]>` with an arrow gives Home, End, PgUp and PgDn.

## The side unit

An optional controller for the [Ripple I that runs inside rOS](#a-ripple-i-inside-ros). It is not a computer, and does nothing without the Ripple II. It plugs into a socket on the right of the keyboard, or hangs on a cable with the same plug. rOS drives the lamps and the line, and receives the keys.

- All 46 lamps of the [front panel](ripple-i-panel.md), and 0, 1, Enter, Stop, Step and Reset in their familiar arrangement.
- New keys: the other hexadecimal digits, `:`, Space, I, W, G, PC, REGS, ?, View, Back. B, C and D are digits and also commands. There is no S, because Step does that.
- One line of 24 sixteen-segment characters: the monitor's line. The prompt `[I 1:0200]` is shortened to `I1:0200`, with two fixed dots for the colon.
- View changes between an instruction in words and its four cells. A HEX/DEC switch changes the values. Addresses stay hexadecimal.
- A second switch decides who gets the keys: the Ripple I, or rOS, for which they are a small hexadecimal numpad. The sketch still labels it PANEL and HOST, from when the unit was a machine of its own.

What fits after the prompt, which takes 7 places:

| | Places | |
| --- | --- | --- |
| Longest instruction in words, except ENTERU | 17 | fits exactly |
| Four cells in hexadecimal, as `0E 0007 0015 0000` | 17 | fits exactly |
| `ENTERU` with three long register names | 18 | one too long |
| Four cells in decimal | up to 20 | up to three too long |

A line that is too long gets a `>` marker, as on the AIM-65, and arrow keys move along it. The sketch does not show the marker or those keys yet.

## A Ripple I inside rOS

Both machines have the same processor, so the Ripple II needs no second one. rOS runs a Ripple I in user mode, as a guest that believes it has the whole machine. The [MMU](../arch/mmu.md) gives it other banks than the ones it asks for. Whatever it does to bank 0, and HALT, BRK and STORC, reaches the host, which does it on the guest's behalf.

It has two uses: running old Ripple I software, and developing for the Ripple I. The timer interrupts the guest regularly, so the host can look at its registers and memory while it runs.

### Tested

A very small host and guest, on RVM with and without JIT, on 10 December 2026. Not the Ripple I monitor, and not inside rOS.

- The guest ran in what it saw as code bank 0, and was really in bank 2.
- Its STORE to the terminal was caught, and done by the host.
- Its STORC changed its own code, through the host.
- Its BRK was caught, and it continued afterwards.
- The timer interrupted its endless loop, and the host knew where it had been.

### Known difficulties

- **The guest can find out.** A user program may read control registers 12, 26 and 28, and 26 gives the real mode. Reading it does not reach the host.
- **Every access to bank 0 is a visit to the host.** Text and the small pictures, which are written there cell by cell, will be slow. How slow has not been measured.
- **Mailbox forms hold physical addresses.** The host has to check and translate them.
- **Guests with their own interrupts, user mode and maps** (Chapters 22 to 25 of the manual) need a good deal more. A first version could refuse them.
- **The host can't use INT21 while it handles a trap.** INT21 is an interrupt, and interrupts don't nest.

## Not decided

- Whether the host is an ordinary program, such as `RIPPLE1.RXE`, or part of rOS.
- Whether it runs the Ripple I monitor unchanged.
- What is on the big screen while a Ripple I program runs, and how to get from one machine to the other.
- What the two positions of the key switch are called.
- Whether `FFFE` is 65534 or −2 in the DEC position.
- Whether a program may write on the line. It cannot use the lamps.
- Where the arrow keys go on the side unit.
