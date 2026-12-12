/** Takes code, dates and sizes out of git and writes index.html and history.md: bun docs/syma/build.ts */
import { join } from "node:path";
import { eras, features, promises, runs, threads, type Code, type Repo } from "./story";

const here = import.meta.dir, projects = join(here, "../../..");
/** Where each repository is on this machine and on GitHub. RFL is private. */
const repos: Record<Repo, { dir: string; url: string; name: string }> = {
  syma: { dir: "syma-fe", url: "https://github.com/SymaLang/syma", name: "Syma" },
  website: { dir: "syma-website", url: "https://github.com/SymaLang/syma-website", name: "syma-lang.org" },
  braintease: { dir: "braintease", url: "https://github.com/Ahineya/braintease", name: "Braintease" },
  rfl: { dir: "rfl", url: "https://github.com/Ahineya/rfl", name: "RFL" },
};
const problems: string[] = [];
const git = (repo: Repo, ...args: string[]) => { const r = Bun.spawnSync(["git", "-C", join(projects, repos[repo].dir), ...args]); return r.exitCode ? null : r.stdout.toString(); };
const sum = (s: string | null) => (s ?? "").split("\n").reduce((a, l) => a + (Number(l.split(":").at(-1)) || 0), 0);
const language: Record<string, string> = { syma: "syma", lisp: "syma", md: "markdown", rs: "rust", rfl: "rfl" };

/** Consecutive lines, without the indentation they share. A Markdown excerpt stops before its code fence ends. */
function excerpt(c: Code, repo: Repo, commit: string, id: string) {
  const at = c.at ?? commit, text = git(repo, "show", `${at}:${c.file}`);
  if (text === null) { problems.push(`${id}: no ${c.file} in ${at}`); return null; }
  const lines = text.split("\n"), start = lines.findIndex(l => l.includes(c.from));
  if (start < 0) { problems.push(`${id}: "${c.from}" isn't in ${c.file} at ${at}`); return null; }
  let part = lines.slice(start, start + c.lines), kind = language[c.file.split(".").at(-1)!] ?? "";
  if (kind === "markdown") {
    let open = "", fence = /^\s*```(\w*)/; for (const l of lines.slice(0, start)) { const m = fence.exec(l); if (m) open = open ? "" : m[1] || "syma"; }
    const end = part.findIndex(l => fence.test(l)); if (end >= 0) part = part.slice(0, end);
    if (open) kind = ["lisp", "syma"].includes(open) ? "syma" : open;
  }
  while (part.length && !part.at(-1)!.trim()) part.pop();
  const indent = Math.min(...part.filter(l => l.trim()).map(l => /^[ \t]*/.exec(l)![0].length));
  return { file: c.file, commit: at, say: c.say, kind, line: start + 1, text: part.map(l => l.slice(indent)).join("\n") };
}

const steps = eras.flatMap((e, era) => e.steps.map(s => {
  const [repo, short] = s.at.split(":") as [Repo, string];
  const line = git(repo, "log", "-1", "--format=%h%x09%ad%x09%s", "--abbrev=7", "--date=format:%Y-%m-%d %H:%M", short);
  if (!line) { problems.push(`${s.id}: no commit ${s.at}`); return null!; }
  const [commit, date, subject] = line.trim().split("\t") as [string, string, string];
  if (!commit.startsWith(short) && !short.startsWith(commit)) problems.push(`${s.id}: ${short} is ${commit}`);
  // Sizes only for Syma's own repository: its JavaScript, its tests and its programs.
  const size = repo === "syma" ? {
    js: sum(git(repo, "grep", "-c", "", commit, "--", "*.js", "*.jsx", ":!*.test.js", ":!**/dist/**", ":!public/**", ":!**/out/**")),
    tests: sum(git(repo, "grep", "-c", "-E", "^[[:space:]]*(it|test)\\(", commit, "--", "*.test.js")),
    own: sum(git(repo, "grep", "-c", "", commit, "--", "*.syma", "*.lisp")),
  } : null;
  // What this commit added to the language guide, which is usually the clearest explanation there is.
  const added = repo === "syma" ? (git(repo, "show", "--format=", "-U0", commit, "--", "LANGUAGE.md") ?? "").split("\n").filter(l => l.startsWith("+") && !l.startsWith("+++")).map(l => l.slice(1)).join("\n").trim() : "";
  return { ...s, era, repo, commit, date, subject, code: (s.code ?? []).map(c => excerpt(c, repo, commit, s.id)).filter(c => c !== null), size, added: added.length > 9000 ? added.slice(0, added.lastIndexOf("\n", 9000)) + "\n\n(shortened)" : added };
}));
const byId = new Map(steps.map(s => [s.id, s]));
steps.forEach((s, i) => { if (i && s.date < steps[i - 1]!.date) problems.push(`${s.id} (${s.date}) is older than ${steps[i - 1]!.id} (${steps[i - 1]!.date})`); for (const t of s.threads ?? []) if (!(t in threads)) problems.push(`${s.id}: no thread ${t}`); });

// Today's guide, by heading: the last commit, not the working tree.
const guide = git("syma", "show", "bc9e915:LANGUAGE.md")!.split("\n"), section = (name: string) => {
  const start = guide.findIndex(l => /^#{2,4} /.test(l) && l.replace(/^#+ (\d+\. )?/, "") === name); if (start < 0) return null;
  const depth = /^#+/.exec(guide[start]!)![0].length; let end = start + 1, fence = false;
  for (; end < guide.length; end++) { if (guide[end]!.startsWith("```")) fence = !fence; const m = /^(#+) /.exec(guide[end]!); if (!fence && m && m[1]!.length <= depth) break; }
  return guide.slice(start + 1, end).join("\n").trim().replace(/\[([^\]]+)\]\((?!https?:)[^)]*\)/g, "$1");
};
const able = features.map(f => {
  for (const id of [f.since, ...(f.also ?? [])]) if (!byId.has(id)) problems.push(`${f.id}: no step ${id}`);
  const now = f.now ? section(f.now) : null; if (f.now && !now) problems.push(`${f.id}: today's guide has no section "${f.now}"`);
  return { ...f, also: f.also ?? [], guide: now };
});
for (const p of promises) if (p.step && !byId.has(p.step)) problems.push(`"${p.what}": no step ${p.step}`);
if (problems.length) { console.error(problems.join("\n")); process.exit(1); }

const data = { eras: eras.map(({ name, when, text }) => ({ name, when, text })), threads, steps, features: able, promises, runs, repos: Object.fromEntries(Object.entries(repos).map(([k, r]) => [k, { url: r.url, name: r.name, dir: r.dir }])) };
const page = await Bun.file(join(here, "page.html")).text();
await Bun.write(join(here, "index.html"), page.replace("/*DATA*/null", () => JSON.stringify(data).replace(/</g, "\\u003c")));

// ---- the same as text
const n = (x: number) => x.toLocaleString("en-US"), fence = (text: string, lang: string) => `\`\`\`\`${lang}\n${text}\n\`\`\`\``;
const name = (id: string) => `${steps.indexOf(byId.get(id)!) + 1}. ${byId.get(id)!.title}`;
const md: string[] = [(await Bun.file(join(here, "intro.md")).text()).trim(), "", "## Timeline", "", "| # | Date | Commit | What happened | JavaScript (lines) | Tests | Lines of Syma |", "| --- | --- | --- | --- | ---: | ---: | ---: |"];
steps.forEach((s, i) => md.push(`| ${i + 1} | ${s.date} | ${s.repo} \`${s.commit}\` | ${s.title} | ${s.size ? n(s.size.js) : "–"} | ${s.size ? n(s.size.tests) : "–"} | ${s.size ? n(s.size.own) : "–"} |`));
md.push("", "## What the book said", "", "The Book of Syma was written on October 22, 2025. Its last chapter tells how Syma began and what was to come. Here it is against the record.", "", "| What | The book | What happened | |", "| --- | --- | --- | --- |");
const verdict = { done: "it happened", partly: "partly", never: "not built", wrong: "git remembers it differently", stayed: "never in Syma" };
for (const p of promises) md.push(`| ${p.what} | ${p.said} | ${p.then} | ${verdict[p.outcome]}${p.step ? `, see ${name(p.step)}` : ""} |`.replace(/\/\|/g, "/\\|"));
md.push("", "## What Syma can do", "", "| Feature | Since | Changed in | In a sentence | Section of `LANGUAGE.md` |", "| --- | --- | --- | --- | --- |");
for (const f of able) md.push(`| ${f.name} | ${byId.get(f.since)!.date.slice(0, 10)}, ${name(f.since)} | ${f.also.map(name).join("; ") || "–"} | ${f.say.replace(/\|/g, "\\|")} | ${(f.now ?? "–").replace(/\|/g, "\\|")} |`);
md.push("", "## Old programs, run again", "", "Each ran in December 2026 on the runtime of the commit named, in Node on an ARM64 Mac. The first runtimes expect a browser, so they got a stand-in for the page, and the buttons were pressed from a script.", "");
for (const [program, results] of runs) md.push(`**${program}**`, "", ...results.map(([c, what]) => `- ${/^[0-9a-f]{7}$/.test(c) ? `\`${c}\`` : c}: ${what}`), "");
md.push("## The story", "");
let k = 0;
for (const e of eras) {
  md.push(`### ${e.name} (${e.when})`, "", e.text, "");
  for (const _ of e.steps) {
    const s = steps[k++]!;
    md.push(`#### ${k}. ${s.title}`, "", `${s.date} · ${repos[s.repo].name} \`${s.commit}\` “${s.subject}”${s.threads?.length ? ` · ${s.threads.map(t => threads[t]).join(", ")}` : ""}`, "", s.text, "");
    for (const c of s.code) md.push(`${c.say ? `${c.say}. ` : ""}\`${c.file}\`${c.commit !== s.commit ? ` at \`${c.commit}\`` : ""}, from line ${c.line}:`, "", fence(c.text, c.kind), "");
    if (s.ran) md.push(`*Run again in 2026:* ${s.ran}`, "");
  }
}
await Bun.write(join(here, "history.md"), md.join("\n").trimEnd() + "\n");
console.log(`${steps.length} steps, ${able.length} features, ${promises.length} things the book said`);
