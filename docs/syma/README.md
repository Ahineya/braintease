# How Syma grew

The history of Syma, the term-rewriting language, from its first night in September 2025 to the C port and RFL's borrowing in 2026.

- `index.html` shows it step by step, with the code of each commit, what Syma can do, and what its book said against the record. Open it in a browser; it needs no server. Every page has a “Copy for an LLM” button.
- `history.md` is the same as text. Give this to a language model.
- `story.ts` says which commits belong here and what happened in each. `intro.md` is the beginning of `history.md`. `page.html` is the page without its data.

```sh
bun docs/syma/build.ts
```

The build reads `syma-fe`, `syma-website`, `braintease` and `rfl` beside each other in one folder. It stops if a commit, a file or a quoted line is missing, or if the steps are out of order. Links to RFL commits work only for people who can see that repository.
