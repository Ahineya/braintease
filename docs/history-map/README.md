# How one thing led to another

An explorable map of the [historical archive](../historical-archive.md). Open `index.html` in a browser. It is one file and needs no server.

- `map.md` is the same map as text, with the graph in Mermaid. Give this to a language model.
- `map.ts` says what grew out of what, how else things are connected, and which threads can be followed. Edit this to add something.
- `build.ts` takes the descriptions and the evidence from the archive, and dates and subjects of commits from the repositories, which it expects beside this one: `riplix`, `rfl`, `themike` and `ahibasic`.
- `page.html` is the page without its data.

```sh
bun docs/history-map/build.ts
```

The build stops if an archive row or a commit doesn't exist, or if something is older than its parent. Links to commits in `riplix`, `rfl` and `themike` work only for people who can see those repositories.
