# The book and the Riplix16 machine

The comparison that used to be here led to the conventions in [OUTLINE.md](OUTLINE.md), and the manuscript now follows them.

`bun book/prepare.ts` types every listing that ends into the real resident monitor, through `rvm/examples/riplix16/book_monitor.py`, and compares the registers, memory, output and single-frame pictures with the book's own run. Not covered yet:

- **Two programs that never end**, "A subroutine that forgets" and "The visitor who will not leave". They need a way to press STOP after a while.
- **Text screens.** The book's own runner checks what is on them. The monitor tool does not capture them.
- **Programs that show several pictures.** The tool keeps only the first. "Two dots, allegedly" and "The sketching machine" are checked by the book's own runner.
