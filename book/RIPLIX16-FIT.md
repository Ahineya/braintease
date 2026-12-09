# Does the book fit the Riplix16 machine?

Compared on 9 December 2026 with the handoff for commit `33413a69` (`docs/Riplix16-book-handoff-33413a69.zip`). That configuration is a snapshot and may change. This page describes what the book's 67 programs need. It does not propose changes to the machine.

## What was tested

Every program was placed at `I1:0200`, where the handoff suggests visitor programs go, and run on RVM from the same commit with the book's own runner. Pieces with an explicit address (`AT`) kept it. The runner gives a program 64,000-address banks and four data banks, but **no resident monitor**, so the sharing problems below come from comparing addresses with the handoff's memory map, not from running under the monitor.

- **63 programs gave exactly the results printed in the book.**
- **3 differ only in an address they report:** "A program that knows where it is", "A subroutine that doubles" and "The same address, twice". The machine is right, and the printed number depends on where the program lives.
- **1 fails:** "Where did it go?" (chapter 9). It uses `PC` as a bank number on purpose. At `I1:0202` that asks for data bank 514, which does not exist, and the machine stops.
- **1 passes but proves nothing:** "Moving house" (chapter 11) copies itself to bank 1. Starting in bank 1, it copies itself onto itself.

## What the programs need

| Need | Programs | On the snapshot configuration |
| --- | --- | --- |
| An ending that returns | all 67 end in HALT | HALT stops the whole machine until a warm RESET. RET goes back to the prompt. BRK stops with the registers on view |
| The way back kept safe | 20 use CALL | With RET as the ending, these must save `RA` and `RAB` first |
| Two free code banks | 4: "The same address, twice", "Writing a subroutine, then calling it", "Moving house", "Saving a subroutine..." | Only `I1` is free. All but "Moving house" work from `I1:0200`, but they overwrite the demo at `I1:0000` |
| The last slots of code bank 0 | 2: "Over the edge", "A CALL in the last place" | Those slots are free, but running on into `I1:0000` replaces the demo |
| User mode beside a supervisor | 4, chapters 22 and 23 | The guest code replaces the demo at `I1:0000` |
| Data bank 3 | 2: "Two guests in the same room", "The copy that waits" | `D3:0000` to `0003`, `0040`, `0041` and `0100` to `0121` belong to the monitor. "The copy that waits" overwrites all of them |
| Text screen | 3 | Uses `D0:0020` to `0407`, which the terminal monitor leaves alone |
| Small picture (mode 3) | 3, chapter 16 | The display covers `D0:0020` onwards. "A carpet" and "Sunset" reach over the monitor's data, which starts at `D0:0408`. "Two dots, allegedly" does not |
| Large picture (mode 4) | 2: "Ripples", "The sketching machine" | Pixels in `D2`, which is free. They need a graphics window |
| Keys being held, key events | 2: "The sketching machine", "Taking dictation" | Need a source of key events, such as the graphics window |
| Their own interrupt handler | 4, chapters 20 and 21 | They replace the handler address and the enabled bells, and never put them back |
| Typed input | 3 | Same input cells as the monitor |
| Disk | 3 | Use blocks 1 and 5. The launcher's disk is temporary, so nothing survives a new launch |
| Programs that never end | 2 | External STOP is the way out |
| Data in place before starting | every program with a DATA line | Deposits at `D 1:...` |

Sound and networking are only mentioned as supplements. The launcher has them switched off.

## Text that would change if this became final

- Appendix C calls `0:0408` onwards ordinary memory. The monitor's data is there.
- Chapter 12 and Appendix D call cell 11 "not connected". It is now the front panel.
- Chapter 11, exercise 4 asks the reader to move a program to code bank 2. There are only code banks 0 and 1.
- Chapter 8 keeps its stack in data bank 1, which still works.
- `BRK` on the instruction card says "pause for inspection", which fits.

## Choices for the book

1. **How should programs end?** HALT, RET or BRK. It touches every listing, so it should be settled once.
2. **Where should programs live?** At `0:0000`, as printed now, or at the visitor's address. This changes every address on a coding sheet.
3. **What about the four programs listed under "What was tested"** that print their address, use `PC` as a bank, or move house?
