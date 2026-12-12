/** Turns the archive and map.ts into one self-contained page: bun docs/history-map/build.ts */
import { join } from "node:path";
import { entries, eras, links, threads, type Repo } from "./map";

const here = import.meta.dir;
const projects = join(here, "../../..");
const archive = await Bun.file(join(here, "../historical-archive.md")).text();
const problems: string[] = [];
const git = (repo: string, ...args: string[]) => Bun.spawnSync(["git", "-C", join(projects, repo), ...args]).stdout.toString().trim();

type Commit = { repo: Repo; hash: string; date: string; subject: string };
const known = new Map<string, Commit | null>();
/** Find a commit. Without a repository, look in all of them: the archive writes unpublished ones as bare hashes. */
function commit(hash: string, repo?: string): Commit | null {
  const key = `${repo ?? ""}:${hash}`;
  if (!known.has(key)) {
    let found: Commit | null = null;
    for (const r of (repo ? [repo] : ["braintease", "riplix", "rfl", "themike", "ahibasic", "syma-fe", "syma-website", "garrbagio", "differentially", "shady", "synth-tutorial", "faust-ide-next", "mephisto", "mephisto2", "vcv-myth-plugin", "dgaa"]) as Repo[]) {
      const line = git(r, "log", "-1", "--format=%h%x09%ad%x09%s", "--date=format:%Y-%m-%d %H:%M", hash, "--");
      if (line) { const [h, date, subject] = line.split("\t"); found = { repo: r, hash: h!, date: date!, subject: subject! }; break; }
    }
    known.set(key, found);
  }
  return known.get(key)!;
}

const plain = (s: string) => s.replace(/\\([_|*])/g, "$1")
  .replace(/\s*\[[^\]]*\]\(https?:[^)]*\)(?:\s*·\s*\[[^\]]*\]\(https?:[^)]*\))*/g, m => / (?:in|at|from) $/.test(m) ? m : "")
  .replace(/\*\*([^*]+)\*\*/g, "$1").replace(/`([^`]+)`/g, "$1").replace(/\*([^*]+)\*/g, "$1").replace(/\s+([.,;])/g, "$1").trim();

const table = new Map<string, string[]>();
for (const line of archive.split("\n")) {
  if (!line.startsWith("| ") || line.startsWith("| ---")) continue;
  const cells = line.slice(2, -2).split(/ \| /);
  const name = plain(cells[0]!).replace(/^\[(.*)\]$/, "$1");
  if (cells.length >= 3 && !table.has(name)) table.set(name, cells);
}

const order = new Map(entries.map((e, i) => [e.id, i]));
const nodes = entries.map(e => {
  const texts: { source: "archive" | "map"; title?: string; text: string }[] = [];
  const commits: Commit[] = []; const places: { label: string; url: string }[] = [];
  const add = (c: Commit | null, what: string) => { if (!c) problems.push(`${e.id}: no commit ${what}`); else if (!commits.some(x => x.hash === c.hash)) commits.push(c); };
  if (e.at) { const [repo, hash] = e.at.split(":"); add(commit(hash!, repo), e.at); }
  if (e.text) texts.push({ source: "map", text: e.text });
  for (const name of e.rows ?? []) {
    const row = table.get(name);
    if (!row) { problems.push(`${e.id}: the archive has no row "${name}"`); continue; }
    texts.push({ source: "archive", title: name, text: plain(row[1]!) });
    for (const m of row.slice(1).join(" ").matchAll(/\[([^\]]+)\]\(https:\/\/github\.com\/Ahineya\/(\w+)\/(commit|tree|blob)\/([0-9a-f]+)([^)]*)\)|`([0-9a-f]{8})`/g)) {
      if (m[6]) add(commit(m[6]), m[6]);
      else if (m[3] === "commit") add(commit(m[4]!, m[2]), m[4]!);
      else places.push({ label: m[1]!.replace(/\\/g, ""), url: `https://github.com/Ahineya/${m[2]}/${m[3]}/${m[4]}${m[5]}` });
    }
  }
  for (const h of e.more ?? []) add(commit(h), h);
  // What it is called after is where it first appeared, so the date comes from the first row or from `at`.
  const first = e.at ? commits[0] : commits.filter(c => (e.rows ?? []).length).sort((a, b) => a.date < b.date ? -1 : 1)[0];
  const date = e.date ?? first?.date;
  if (!date) problems.push(`${e.id}: no date`);
  commits.sort((a, b) => a.date < b.date ? -1 : 1);
  return { id: e.id, name: e.name, from: e.from, big: !!e.big, ended: !!e.ended, idea: !!e.idea, repo: e.repo ?? first?.repo, date: date ?? "", texts, commits: commits.slice(0, 9), places: places.slice(0, 5), era: 0, x: 0, y: 0 };
});
const at = new Map(nodes.map(n => [n.id, n]));
for (const n of nodes) {
  n.era = eras.findIndex(e => n.date <= e.until + (e.until.length === 10 ? " 24" : ""));
  if (n.date.startsWith("2026-10")) n.era = eras.findIndex(e => e.name === (n.repo === "riplix" ? "A real computer" : "Everything at once"));
  if (n.era < 0) problems.push(`${n.id}: no era for ${n.date}`);
  if (n.from) {
    const p = at.get(n.from);
    if (!p) problems.push(`${n.id}: unknown parent ${n.from}`);
    else if (order.get(n.from)! > order.get(n.id)!) problems.push(`${n.id} is listed before its parent`);
    else if (p.date.slice(0, 10) > n.date.slice(0, 10)) problems.push(`${n.id} (${n.date}) is older than its parent ${p.id} (${p.date})`);
  }
}
if (at.size !== nodes.length) problems.push("two entries have the same id");
for (const [a, b] of links) for (const id of [a, b]) if (!at.has(id)) problems.push(`link ${a} to ${b}: unknown ${id}`);
for (const [a, b] of links) if (at.get(b)?.from === a) problems.push(`link ${a} to ${b} repeats the family line`);
for (const t of threads) for (const id of Object.keys(t.stops)) if (!at.has(id)) problems.push(`thread ${t.id}: unknown ${id}`);
if (problems.length) { console.error(problems.join("\n")); process.exit(1); }

// Columns: each era is as many columns wide as its longest chain. Rows: subtrees are packed together without crossing.
// A beginning with `near` is packed among that entry's children, so it sits beside its relatives. It gets no family line.
const near = new Map(entries.filter(e => e.near).map(e => [e.id, e.near!]));
for (const [id, p] of near) if (!at.has(p)) problems.push(`${id}: unknown near ${p}`); else if (at.get(id)!.from) problems.push(`${id}: near is only for beginnings`);
if (problems.length) { console.error(problems.join("\n")); process.exit(1); }
const children = new Map<string, typeof nodes>(); const roots = nodes.filter(n => !n.from && !near.has(n.id));
for (const n of nodes) { const p = n.from ?? near.get(n.id); if (p) children.set(p, [...(children.get(p) ?? []), n]); }
const depth = new Map<string, number>(); const width = eras.map(() => 2); // at least two, so that its name fits
for (const n of nodes) {
  const p = n.from ? at.get(n.from)! : undefined;
  const d = p && p.era === n.era ? depth.get(p.id)! + 1 : 0;
  depth.set(n.id, d); width[n.era] = Math.max(width[n.era]!, d + 1);
}
const start = width.map((_, i) => width.slice(0, i).reduce((a, b) => a + b, 0));
for (const n of nodes) n.x = start[n.era]! + depth.get(n.id)!;
type Shape = { rows: Map<string, number>; top: Map<number, number>; bottom: Map<number, number> };
function pack(n: (typeof nodes)[number]): Shape {
  const shape: Shape = { rows: new Map(), top: new Map(), bottom: new Map() };
  const kids = children.get(n.id) ?? [];
  const spots: number[] = [];
  for (const k of kids) {
    const s = pack(k); const line = s.rows.get(k.id)!;
    if (k.from) for (let c = n.x + 1; c < k.x; c++) { s.top.set(c, Math.min(s.top.get(c) ?? line, line)); s.bottom.set(c, Math.max(s.bottom.get(c) ?? line, line)); }
    let shift = -Infinity;
    for (const [c, t] of s.top) if (shape.bottom.has(c)) shift = Math.max(shift, shape.bottom.get(c)! + 1 - t);
    if (shift === -Infinity) shift = spots.length ? spots.at(-1)! + 1 - line : 0;
    if (!k.from) shift += 1; // a beginning placed with `near` has no line to it, so give its label a free row above
    for (const [id, y] of s.rows) shape.rows.set(id, y + shift);
    for (const [c, t] of s.top) shape.top.set(c, Math.min(shape.top.get(c) ?? Infinity, t + shift));
    for (const [c, b] of s.bottom) shape.bottom.set(c, Math.max(shape.bottom.get(c) ?? -Infinity, b + shift));
    spots.push(line + shift);
  }
  const y = spots.length ? (Math.min(...spots) + Math.max(...spots)) / 2 : 0;
  shape.rows.set(n.id, y); shape.top.set(n.x, y); shape.bottom.set(n.x, y);
  return shape;
}
let below = 0;
for (const r of roots) {
  const s = pack(r); const top = Math.min(...s.top.values()); const bottom = Math.max(...s.bottom.values());
  for (const [id, y] of s.rows) at.get(id)!.y = y - top + below;
  below += bottom - top + 2;
}

const data = { eras: eras.map((e, i) => ({ name: e.name, when: e.when, start: start[i], width: width[i] })), rows: below, nodes, links, threads, published: { braintease: "https://github.com/Ahineya/braintease", riplix: "https://github.com/Ahineya/riplix", rfl: "https://github.com/Ahineya/rfl", themike: "https://github.com/Ahineya/themike", "syma-fe": "https://github.com/SymaLang/syma", "syma-website": "https://github.com/SymaLang/syma-website", garrbagio: "https://github.com/Ahineya/garbaggio", shady: "https://github.com/Ahineya/shady", dgaa: "https://github.com/Ahineya/dgaa" } };
const page = (await Bun.file(join(here, "page.html")).text()).replace("/*DATA*/null", () => JSON.stringify(data).replace(/</g, "\\u003c"));
await Bun.write(join(here, "index.html"), page);
// The same map for readers without eyes: the graph in Mermaid, and then the story behind every name in it.
const label = { uses: "is used by", idea: "idea comes back in", moved: "gave something to", story: "tied by history to" };
const arrow = { uses: "-.->", idea: "-.->", moved: "==>", story: "-.-" };
const when = (d: string) => d.slice(0, 16);
const name = (id: string) => `${at.get(id)!.name} (\`${id}\`)`;
const state = (n: (typeof nodes)[number]) => n.ended ? ", ended" : n.idea ? ", still an idea" : "";
const road = (n: (typeof nodes)[number]): string[] => n.from ? [...road(at.get(n.from)!), n.from] : [];
const md = `# Brainteaseverse

A history of one person's projects as a graph: ${nodes.length} things, ${nodes.filter(n => n.from).length} family lines and ${links.length} other connections, from ${nodes.map(n => n.date).sort()[0]!.slice(0, 10)} to ${nodes.map(n => n.date).sort().at(-1)!.slice(0, 10)}. Generated by \`build.ts\` from \`map.ts\` and the [historical archive](../historical-archive.md). Do not edit it here.

How to read it:

- Every thing has a short id, such as \`rvm\`, which is the same in all sections.
- In the graph, \`A --> B\` is the family line: B grew out of A. Each thing has at most one such parent. Who descends from whom is partly a matter of judgement.
- The other arrows are labelled. ${Object.entries(label).map(([k, v]) => `"${v}" (${k})`).join(", ")}. The reasons are under [Other connections](#other-connections).
- Dates are those of the first commit, in local time. "Ended" means that it was removed or stopped. "Still an idea" means that it isn't built.

## The graph

\`\`\`mermaid
flowchart LR
${eras.map((e, i) => `  subgraph era${i + 1}["${e.when}: ${e.name}"]\n${nodes.filter(n => n.era === i).map(n => `    ${n.id}["${n.name}"]`).join("\n")}\n  end`).join("\n")}
${nodes.filter(n => n.from).map(n => `  ${n.from} --> ${n.id}`).join("\n")}
${links.map(([a, b, how]) => `  ${a} ${arrow[how]}|${label[how]}| ${b}`).join("\n")}
\`\`\`

## The things

${eras.map((e, i) => `### ${e.when}: ${e.name}\n\n${nodes.filter(n => n.era === i).map(n => `- **${n.name}** (\`${n.id}\`), ${when(n.date)}, ${n.repo}${state(n)}. ${n.from ? `From: ${[...road(n)].reverse().slice(0, 1).map(name)}. ` : "A beginning. "}${n.texts.map(t => (n.texts.length > 1 && t.title && t.title !== n.name ? `${t.title}: ` : "") + t.text).join(" ")}${n.commits.length ? ` First commit: "${n.commits[0]!.subject}" (${n.commits[0]!.hash}).` : ""}`).join("\n")}`).join("\n\n")}

## Other connections

${links.map(([a, b, how, why]) => `- ${name(a)} ${label[how]} ${name(b)}. ${why}`).join("\n")}

## Threads

Things that keep coming back. They are in the order in which each thing first appeared, which is not always when the thread reached it. Two neighbours in a thread are not connected by that.

${threads.map(t => `- **${t.name}.** ${t.text} \n${Object.entries(t.stops).sort(([a], [b]) => at.get(a)!.date < at.get(b)!.date ? -1 : 1).map(([id, why], i) => `  ${i + 1}. ${name(id)}: ${why}`).join("\n")}`).join("\n")}
`;
await Bun.write(join(here, "map.md"), md);
console.log(`Wrote docs/history-map/map.md, ${Math.round(md.length / 1000)} thousand characters`);
console.log(`${nodes.length} things, ${nodes.filter(n => n.from).length} family lines, ${links.length} other lines, ${threads.length} threads. ${start.at(-1)! + width.at(-1)!} columns, ${Math.ceil(below)} rows. Wrote docs/history-map/index.html`);
