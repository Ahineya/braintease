/** Takes every version of the listings out of git and writes index.html and history.md: bun docs/brainfuck-cpu/build.ts */
import { mkdtemp, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { bench, eras, follow } from "./story";

const here = import.meta.dir, repo = join(here, "../..");
const git = (...args: string[]) => {
  const r = Bun.spawnSync(["git", "-C", repo, ...args]);
  if (r.exitCode > 1 || (r.exitCode && args[0] !== "diff")) throw new Error(`git ${args.join(" ")}: ${r.stderr}`);
  return r.stdout.toString();
};
const GAP = "⋯⋯⋯⋯⋯⋯ the assembled program goes between the two files ⋯⋯⋯⋯⋯⋯";
const runs: Record<string, { chars: number; steps: number; output: string; tape: [number, number, number][] }> = await Bun.file(join(here, "runs.json")).json();

const steps = eras.flatMap((e, era) => e.steps.map(s => {
  const paths = typeof s.path === "string" ? [s.path] : s.path;
  const code = paths.map(p => git("show", `${s.commit}:${p}`).replace(/\s*$/, "\n")).join(`${GAP}\n`).replace(/\n$/, "");
  const [hash, date, subject] = git("log", "-1", "--format=%h%x09%ad%x09%s", "--abbrev=8", "--date=format:%Y-%m-%d %H:%M", s.commit).trim().split("\t") as [string, string, string];
  if (hash !== s.commit) throw new Error(`${s.id}: ${s.commit} is ${hash}`);
  return { ...s, era, paths, code, lines: code.split("\n"), date, subject };
}));
type Full = (typeof steps)[number];
const byId = new Map(steps.map(s => [s.id, s]));
steps.forEach((s, i) => {
  if (s.prev && !byId.has(s.prev)) throw new Error(`${s.id}: no step ${s.prev}`);
  if (i && s.date < steps[i - 1]!.date) throw new Error(`${s.id} is older than the step before it`);
});
// Every commit that touched one of these files must be in the story, or be a deletion or a file that only points elsewhere.
const told = new Set(steps.flatMap(s => s.paths.map(p => `${s.commit}:${p}`)));
for (const path of [...new Set(steps.flatMap(s => s.paths))])
  for (const c of git("log", "--format=%h", "--abbrev=8", "--diff-filter=AMR", "--", path).trim().split("\n"))
    if (!told.has(`${c}:${path}`) && `${c}:${path}` !== "bcb01fab:src/cpu/template.ts") console.warn(`not in the story: ${c}:${path}`);

const dir = await mkdtemp(join(tmpdir(), "bfcpu-"));
for (const s of steps) await Bun.write(join(dir, s.id), s.code + "\n");
const diff = (a: string, b: string) => git("diff", "--no-index", "-U2", "--minimal", join(dir, a), join(dir, b)).split("\n").slice(4).map(l => l.replace(/^(@@ [^@]+ @@).*/, "$1")).join("\n").trimEnd();
const count = (a: string, b: string) => git("diff", "--no-index", "--numstat", "--minimal", join(dir, a), join(dir, b)).split("\t").slice(0, 2).map(Number) as [number, number];
const changes = new Map(steps.map(s => [s.id, s.prev ? count(s.prev, s.id) : [s.lines.length, 0] as [number, number]]));

// ---- the page
const pool = new Map<string, number>();
const at = (l: string) => { if (!pool.has(l)) pool.set(l, pool.size); return pool.get(l)!; };
const speed = new Map(bench.map(([c, chars, hello, fizz]) => [c, { chars, hello, fizz }]));
const data = {
  eras: eras.map(({ name, when, text }) => ({ name, when, text })), follow,
  steps: steps.map(s => ({ id: s.id, commit: s.commit, paths: s.paths, title: s.title, text: s.text, ran: s.ran, prev: s.prev ?? null, big: !!s.big, era: s.era, date: s.date, subject: s.subject,
    lines: s.lines.map(at), run: s.path === "src/cpu/template.ts" ? undefined : runs[s.commit], speed: Array.isArray(s.path) ? speed.get(s.commit) : undefined })),
  pool: [] as string[],
};
data.pool = [...pool.keys()];
const page = await Bun.file(join(here, "page.html")).text();
await Bun.write(join(here, "index.html"), page.replace("/*DATA*/null", () => JSON.stringify(data).replace(/</g, "\\u003c")));

// ---- the text
const n = (x: number) => x.toLocaleString("en-US");
const fence = (body: string, lang: string) => `\`\`\`\`${lang}\n${body}\n\`\`\`\``;
const name = (s: Full) => s.title.replace(/`/g, "");
const files = (s: Full) => s.paths.map(p => `\`${p}\``).join(" + ");
const md: string[] = [await Bun.file(join(here, "intro.md")).text().then(t => t.trim()), "", "## Timeline", "", "| # | Date | Commit | File | Lines | + / − | What happened |", "| --- | --- | --- | --- | ---: | ---: | --- |"];
steps.forEach((s, i) => { const [a, d] = changes.get(s.id)!; md.push(`| ${i + 1} | ${s.date} | \`${s.commit}\` | ${s.paths.map(p => p.split("/").at(-1)).join(" + ")} | ${s.lines.length} | ${s.prev ? `+${a} −${d}` : "new"} | ${s.title} |`); });
md.push("", "## Speed and size", "", "The same two programs on every version that can take them. “Steps” are Brainfuck instructions executed and “size” is the expanded CPU with the greeting, in Brainfuck characters. The greeting is “Hello, Ripple!”, read from memory. FizzBuzz counts to 100. From `4ad26c63` on, its calls have to name the return register, so five targets were edited for those versions.", "", "| Commit | Date | Size | Greeting | FizzBuzz |", "| --- | --- | ---: | ---: | ---: |");
for (const [c, chars, hello, fizz] of bench) { const s = steps.find(x => x.commit === c)!; const silent = hello === null && fizz === null; md.push(`| \`${c}\` | ${s.date.slice(0, 10)} | ${n(chars)} | ${hello ? n(hello) : silent ? "silent" : "–"} | ${fizz ? n(fizz) : silent ? "silent" : "–"} |`); }
md.push("", "## The story", "");
let k = 0;
for (const e of eras) {
  md.push(`### ${e.name} (${e.when})`, "", e.text, "");
  for (const _ of e.steps) {
    const s = steps[k++]!;
    md.push(`**${k}. ${name(s)}** · ${s.date} · \`${s.commit}\` “${s.subject}” · ${files(s)}`, "", s.text, "");
    if (s.ran) md.push(`*Run again in 2026:* ${s.ran}`, "");
  }
}
md.push("## The listings", "", "Every version, in the same order and with the same numbers. Landmarks are complete. The others are diffs against the version named in the heading. To see any of them complete, use the `git show` command under its heading.", "");
steps.forEach((s, i) => {
  const before = s.prev ? byId.get(s.prev)! : null;
  md.push(`### ${i + 1}. ${name(s)}`, "", s.paths.map(p => `\`git show ${s.commit}:${p}\``).join(" · "), "");
  if (before) md.push(`Changes since ${steps.indexOf(before) + 1} (\`${before.commit}\`):`, "", fence(diff(before.id, s.id), "diff"), "");
  if (s.full) md.push(...(before ? ["Complete:", ""] : []), fence(s.code, "brainfuck"), "");
});
await Bun.write(join(here, "history.md"), md.join("\n") + "\n");
await rm(dir, { recursive: true });
console.log(`${steps.length} versions, ${pool.size} different lines, ${new Set(steps.map(s => s.commit)).size} commits`);
