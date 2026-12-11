# How the Brainfuck CPU grew

Every version of the Brainfuck and BFM listings from the first experiments to the CPU of today.

- `index.html` shows them one after another with diffs, and follows one macro through all versions. Open it in a browser; it needs no server.
- `history.md` is the same as text, with the timeline, the measurements and the listings. Give this to a language model.
- `story.ts` says which commits belong here and what happened in each. `intro.md` is the beginning of `history.md`. `page.html` is the page without its data.
- `runs.json` has the tapes from running the old versions again in December 2026. The build doesn't make it.

```sh
bun docs/brainfuck-cpu/build.ts
```

The listings come straight out of git. The build stops if a commit is missing or out of order, and warns if a commit changed one of these files and isn't in the story.
