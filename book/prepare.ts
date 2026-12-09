// Reads manuscript.md, assembles and runs every listing on RVM, checks the register values
// the text promises, and writes dist/The-Ripple-Machine-draft.html.
// Every listing is also typed into the resident monitor, through its keyboard, and must give the
// same registers, memory and output there. A listing that does not stops the build.
import { mkdtemp, mkdir, rm, symlink } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { crc32, deflateSync } from "node:zlib";

const here = new URL(".", import.meta.url).pathname;
const repo = join(here, "..");
const rasm = join(repo, "src/ripple-asm/target/release/rasm");
const runner = join(repo, "target/book/debug/book-runner");
const monitor = join(repo, "rvm/examples/riplix16/book_monitor.py");
// The monitor driver is built from this checkout into a root of its own, because other sessions
// build newer versions into the shared target folder while the book is being checked.
const tools = join(repo, "target/book-root");
// The Ripple I, and where a visitor's program normally lives in it.
const ORIGIN: Address = { bank: 1, at: 0x200 };
const BANK_SIZE = 64000, MEMORY = 4 * BANK_SIZE, STEP_LIMIT = 5_000_000;

const names = "R0 PC PCB RA RAB RV0 RV1 A0 A1 A2 A3 X0 X1 X2 X3 T0 T1 T2 T3 T4 T5 T6 T7 S0 S1 S2 S3 SC SB SP FP GP".split(" ");
type Address = { bank: number; at: number };
type Line = { label: string; text: string; comment: string; address?: Address; cells?: number[] };
type Listing = { where: string; lang: string; caption: string; lines: Line[]; shows: { kind: string; arg: string }[]; run?: Run };
type Run = {
  halted: boolean; error: string | null; output: string; count: number; last: number[]; frames: number;
  screen: { cells: number[] } | { width: number; height: number; pixels: number[] } | null;
  steps: { bank: number; at: number; cells: number[] | null; user: boolean; registers: number[] }[];
  memory: number[][]; code: number[][][];
};
type Job = { where: string; code: number[][]; data: [number, number, number[]][]; input: string; keys?: string; returns: boolean; memory: number[][]; show: number[][]; keep: number };
type Session = { where: string; caption: string; lines: { text: string; button: string; type?: string }[]; boot: boolean; expect: string[]; before: Session["lines"]; pieces?: string[] };
type Block = { html: string } | { listing: Listing } | { programs: true } | { session: Session };

const esc = (s: string) => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;");
const inline = (s: string) => esc(s)
  .replace(/`([^`]+)`/g, "<code>$1</code>")
  .replace(/\*\*([^*]+)\*\*/g, "<strong>$1</strong>")
  .replace(/\*([^*]+)\*/g, "<em>$1</em>");
const hex = (n: number) => n.toString(16).toUpperCase().padStart(4, "0");
const register = (name: string, where: string) => {
  const i = names.indexOf(name.toUpperCase());
  if (i < 0) throw Error(`${where}: no register called ${name}`);
  return i;
};
const place = ({ bank, at }: Address) => `${bank.toString(16).toUpperCase()}:${hex(at)}`;
/** "1:0100" or "1:0100-0109", in hex, optionally followed by "=1,2,3": the values the text promises. */
function range(spec: string, where: string) {
  const m = /^([0-9A-F]+):([0-9A-F]{4})(?:-([0-9A-F]{4}))?(?:=(.+))?$/.exec(spec);
  if (!m) throw Error(`${where}: cannot read the address ${spec}`);
  const [bank, from] = [parseInt(m[1]!, 16), parseInt(m[2]!, 16)];
  return { bank, from, count: (m[3] ? parseInt(m[3], 16) : from) - from + 1, want: m[4]?.split(",").map(number) };
}
const number = (s: string) => ((s.startsWith("-") ? -Number(s.slice(1)) : Number(s)) + 65536) % 65536;

function parseLine(raw: string, where: string): Line {
  const at = raw.indexOf(";");
  const code = (at < 0 ? raw : raw.slice(0, at)).trim();
  const comment = at < 0 ? "" : raw.slice(at + 1).trim();
  if (code && !comment) throw Error(`${where}: every line needs a comment: ${code}`);
  const m = /^(?:([A-Za-z_]\w*):)?\s*(.*)$/.exec(code)!;
  return { label: m[1] ?? "", text: m[2]!.replace(/\s+/g, " "), comment };
}

const blocks: Block[] = [];
const listings: Listing[] = [];
const sessions: Session[] = [];
const toc: { id: string; title: string; level: number }[] = [];
// {{bank}} and friends stand for the size of the machine, so closing gap G1 is a one-line change above.
const figures: Record<string, string> = {
  bank: BANK_SIZE.toLocaleString("en"), bankhex: hex(BANK_SIZE), last: (BANK_SIZE - 1).toLocaleString("en"), lasthex: hex(BANK_SIZE - 1), nearhex: hex(BANK_SIZE - 2), pages: String(Math.ceil(BANK_SIZE / 512)), pixels: Math.floor((BANK_SIZE - 32) / 2).toLocaleString("en"), bankcells: (BANK_SIZE * 4).toLocaleString("en"),
};
const manuscript = (await Bun.file(join(here, "manuscript.md")).text()).replace(/\{\{(\w+)\}\}/g, (_, name: string) => {
  if (!(name in figures)) throw Error("Unknown figure " + name);
  return figures[name]!;
});
// The reference tables must agree with the machine's own source, wherever they appear.
{
  const source = await Bun.file(join(repo, "src/ripple-asm/src/types.rs")).text();
  const codes = new Map([...source.matchAll(/^    (\w+) = 0x([0-9A-F]{2}),/gm)].map(m => [m[1]!.toUpperCase(), m[2]!]));
  const [cards, appendix] = [manuscript, manuscript.slice(manuscript.indexOf("\n# A | "))].map(text => [...text.matchAll(/`([0-9A-F]{2})` \| `([A-Z]+)\b/g)]);
  for (const [, code, name] of cards!) {
    const right = codes.get(name!) ?? hex(names.indexOf(name!)).slice(2);
    if (right !== code) throw Error(`Reference tables: ${name} is ${right}, not ${code}`);
  }
  const listed = appendix!.map(m => m[2]!).filter(name => codes.has(name)).sort().join();
  if (codes.size < 40 || listed !== [...codes.keys()].sort().join()) throw Error("Appendix A must list every instruction exactly once");
  const registers = [...source.slice(source.indexOf("pub enum Register")).matchAll(/^    (\w+) = (\d+),/gm)].map(m => [m[1]!.toUpperCase(), Number(m[2])] as const);
  if (registers.length !== 32 || registers.some(([name, n]) => names[n] !== name)) throw Error("The register names have changed");
  for (const [, n, name] of manuscript.matchAll(/^\| `R(\d+)` \| `([A-Z]+\d?)` \|/gm)) if (names[Number(n)] !== name) throw Error(`Reference tables: R${n} is ${names[Number(n)]}, not ${name}`);
}
const lines = manuscript.split(/\r?\n/);
let paragraph: string[] = [], section = "";
const flush = () => { if (paragraph.length) blocks.push({ html: `<p>${inline(paragraph.join(" "))}</p>` }); paragraph = []; };

for (let i = 0; i < lines.length; i++) {
  const line = lines[i]!;
  if (!line.trim()) { flush(); continue; }
  if (line.startsWith("```")) {
    flush();
    const [lang, caption = ""] = line.slice(3).split(" | ");
    const start = ++i;
    while (i < lines.length && lines[i] !== "```") i++;
    if (i === lines.length) throw Error(`${section}: unclosed listing`);
    const source = lines.slice(start, i);
    if (lang === "text") { blocks.push({ html: `<figure><pre class="text">${esc(source.join("\n"))}</pre>${caption && `<figcaption>${inline(caption)}</figcaption>`}</figure>` }); continue; }
    if (lang === "session") {
      // A conversation with a fresh monitor, one line typed per line. ^STOP and ^RESET press the buttons, ^POWER switches
      // the machine off and on, and ^TYPE enters the whole coding sheet of a listing without showing it.
      const session: Session = { where: `${section} / ${caption}`, caption, boot: false, before: [], expect: [], lines: source.map(l => {
        const type = /^\^TYPE (.+)$/.exec(l)?.[1];
        const m = /^(.*?)\s*(?:\^(STOP|RESET|POWER))?$/.exec(l)!;
        return type ? { text: "", button: "", type } : { text: m[1]!, button: m[2] ?? "" };
      }) };
      for (; lines[i + 1]?.startsWith("@"); i++) {
        const [kind, ...rest] = lines[i + 1]!.slice(1).split(" ");
        if (kind === "boot") session.boot = true; else if (kind === "continue") { const previous = sessions.at(-1)!; session.before = [...previous.before, ...previous.lines]; } else if (kind === "expect") session.expect.push(rest.join(" ")); else throw Error(`${session.where}: unknown directive @${kind}`);
      }
      blocks.push({ session });
      sessions.push(session);
      continue;
    }
    if (lang !== "asm" && lang !== "fragment") throw Error(`${section}: unknown listing kind ${lang}`);
    const where = `${section} / ${caption}`;
    const listing: Listing = { where, lang, caption, lines: source.filter(l => l.trim()).map(l => parseLine(l, where)), shows: [] };
    for (; lines[i + 1]?.startsWith("@"); i++) {
      const [kind, ...rest] = lines[i + 1]!.slice(1).split(" ");
      listing.shows.push({ kind: kind!, arg: rest.join(" ") });
    }
    blocks.push({ listing });
    if (lang === "asm") listings.push(listing);
    continue;
  }
  const heading = /^(#{1,3}) (.*)$/.exec(line);
  if (heading) {
    flush();
    const level = heading[1]!.length;
    const [key, title] = heading[2]!.includes(" | ") ? heading[2]!.split(" | ") as [string, string] : ["", heading[2]!];
    if (level === 3) { blocks.push({ html: `<h4>${inline(title)}</h4>` }); continue; }
    const part = key.startsWith("Part ");
    const kind = /^[A-Z]$/.test(key) ? "Appendix" : "Chapter";
    const id = level === 2 ? key : (part ? key : key ? `${kind} ${key}` : title).toLowerCase().replace(/\s+/g, "-");
    if (toc.some(t => t.id === id)) throw Error("Duplicate section id " + id);
    section = id;
    toc.push({ id, title: level === 2 || !key ? title : `${key} · ${title}`, level: part ? 0 : level });
    blocks.push({ html: part ? `<h1 class="part" id="${id}"><small>${key}</small>${inline(title)}</h1>` : level === 1 ? `<h2 id="${id}">${key && `<small>${kind} ${key}</small>`}${inline(title)}</h2>` : `<h3 id="${id}">${inline(title)}</h3>` });
    continue;
  }
  if (line.startsWith("@epigraph ")) {
    const [text, source] = line.slice(10).split(" -- ");
    blocks.push({ html: `<blockquote>${inline(text!)}<cite>${inline(source!)}</cite></blockquote>` });
    continue;
  }
  if (line.startsWith("|")) {
    flush();
    const rows: string[][] = [];
    for (; lines[i]?.startsWith("|"); i++) if (!/^\|[- :|]+\|$/.test(lines[i]!)) rows.push(lines[i]!.slice(1, -1).split(/ \|(?= |$)/).map(c => inline(c.trim())));
    i--;
    blocks.push({ html: table(rows[0]!, rows.slice(1)) });
    continue;
  }
  if (/^(- |\d+\. )/.test(line)) {
    flush();
    const tag = line.startsWith("- ") ? "ul" : "ol", items: string[] = [];
    for (; /^(- |\d+\. )/.test(lines[i] ?? ""); i++) items.push(`<li>${inline(lines[i]!.replace(/^(- |\d+\. )/, ""))}</li>`);
    i--;
    blocks.push({ html: `<${tag}>${items.join("")}</${tag}>` });
    continue;
  }
  const callout = /^>([!*]?) (.*)$/.exec(line);
  if (callout) {
    flush();
    const [kind, title] = callout[1] === "!" ? ["warning", "Warning"] : callout[1] === "*" ? ["tip", "Tip"] : ["note", "Note"];
    blocks.push({ html: `<aside class="${kind}"><b>${title}</b> ${inline(callout[2]!)}</aside>` });
    continue;
  }
  if (line === "@characters") {
    flush();
    const cell = (n: number) => [String(n), `<code>${n === 32 ? "space" : esc(String.fromCharCode(n))}</code>`];
    const rows = Array.from({ length: 19 }, (_, r) => Array.from({ length: 5 }, (_, c) => { const n = 32 + r + c * 19; return n < 127 ? cell(n) : ["", ""]; }).flat());
    blocks.push({ html: table(Array.from({ length: 5 }, () => ["No.", "Character"]).flat(), rows, "registers") });
    continue;
  }
  if (line.startsWith("@blanksheet ")) {
    flush();
    const heads = ["At", "Opcode", "1st", "2nd", "3rd", "Label", "Instruction", "What it does"];
    blocks.push({ html: `<figure>${table(heads, Array.from({ length: Number(line.slice(12)) }, () => heads.map(() => "&nbsp;")), "blank")}</figure>` });
    continue;
  }
  if (line === "@programs") { flush(); blocks.push({ programs: true }); continue; }
  if (line.startsWith("@")) throw Error(`${section}: misplaced directive ${line}`);
  paragraph.push(line);
}
flush();

function table(head: string[], rows: string[][], cls = "") {
  return `<div class="scroll"><table class="${cls}"><thead><tr>${head.map(c => `<th>${c}</th>`).join("")}</tr></thead><tbody>${rows.map(r => `<tr>${r.map(c => `<td>${c}</td>`).join("")}</tr>`).join("")}</tbody></table></div>`;
}

// Give every instruction its address, turn labels into numbers, then assemble and run the lot.
async function tool(where: string, command: string[]) {
  const p = Bun.spawn(command, { stdout: "pipe", stderr: "pipe" });
  const [out, err] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text()]);
  if (await p.exited) throw Error(`${where}:\n${out}${err}`);
}
const isOrigin = (x: Line) => x.text.startsWith("AT ");
const isData = (x: Line) => x.text.startsWith("DATA ");
const coded = (l: Listing) => l.lines.filter(x => x.text && !isOrigin(x) && !isData(x));
/** DATA 1:0200 "Hello", 10, 0 -- what must be in data memory before the program starts. */
function data(l: Listing): [number, number, number[]][] {
  return l.lines.filter(isData).map(x => {
    const [, address, rest] = /^DATA (\S+) (.+)$/.exec(x.text)!;
    const r = range(address!, l.where);
    const items = rest!.match(/"[^"]*"|[^,\s]+/g)!;
    return [r.bank, r.from, items.flatMap(i => i.startsWith('"') ? [...i.slice(1, -1)].map(c => c.charCodeAt(0)) : [number(i)])];
  });
}
/** Labels are worked out here rather than by a linker, because listings choose their own addresses. */
function resolve(l: Listing): string[] {
  const labels = new Map<string, Address>();
  let next = ORIGIN;
  for (const x of l.lines) {
    if (isOrigin(x)) { const r = range(x.text.slice(3), l.where); next = { bank: r.bank, at: r.from }; continue; }
    if (x.label) { if (labels.has(x.label)) throw Error(`${l.where}: two labels called ${x.label}`); labels.set(x.label, next); }
    if (!x.text || isData(x)) continue;
    x.address = next;
    next = next.at + 1 === BANK_SIZE ? { bank: next.bank + 1, at: 0 } : { bank: next.bank, at: next.at + 1 };
  }
  return coded(l).map(x => {
    const [op, ...rest] = x.text.split(" ");
    const operands = rest.join("").split(",");
    const to = labels.get(operands.at(-1)!);
    if (!to) return x.text;
    if (op === "CALL") return `JAL RA, ${to.bank}, ${to.at}`;
    if (op === "LI") return `LI ${operands[0]}, ${to.at}`;
    if (op === "JAL" && Number(operands[1]) === to.bank) return `JAL ${operands[0]}, ${to.bank}, ${to.at}`;
    if (/^B(EQ|NE|LT|GE)$/.test(op!) && to.bank === x.address!.bank) return `${op} ${operands[0]}, ${operands[1]}, ${to.at - x.address!.at}`;
    throw Error(`${l.where}: ${x.text} cannot reach ${place(to)}`);
  });
}
/** Everything a reader types to enter a listing, taken from its coding sheet. */
function keystrokes(s: Session, caption: string): string[] {
  const l = listings.find(l => l.caption === caption);
  if (!l) throw Error(`${s.where}: no listing called ${caption}`);
  const keys: string[] = [];
  const enter = (space: string, at: Address, rows: number[][]) => { keys.push(`${space} ${place(at)}`); for (const row of rows) keys.push("W " + row.map(n => n.toString(16).toUpperCase()).join(" ")); };
  for (const [bank, at, values] of data(l)) enter("D", { bank, at }, values.map(v => [v]));
  let next = "";
  for (const x of coded(l)) {
    if (place(x.address!) !== next) keys.push(`I ${place(x.address!)}`);
    keys.push("W " + x.cells!.map(n => n.toString(16).toUpperCase()).join(" "));
    next = place({ bank: x.address!.bank, at: x.address!.at + 1 });
  }
  return keys;
}
/** Type the listing at the monitor's keyboard, press G, and read what a visitor would see. */
let monitored = 0;
async function throughMonitor(l: Listing, job: Job, base: string) {
  const run = l.run!;
  await Bun.write(base + ".json", JSON.stringify({ code: job.code, data: job.data, input: job.input, keys: job.keys }));
  const cells = job.memory.flatMap(([bank, from, count], r) => Array.from({ length: count! }, (_, k) => [`${bank!.toString(16).toUpperCase()}:${hex(from! + k)}`, run.memory[r]![k]!] as const));
  const picture = run.screen && "pixels" in run.screen ? run.screen : undefined;
  const page = run.screen && "cells" in run.screen ? run.screen : undefined;
  // A program that never ends is stopped where its printed trace ends, and must be in the same state.
  const stop = run.halted ? undefined : job.keep;
  const command = ["python3", monitor, base + ".json", ...(job.returns ? [] : ["--then", "REGS"]), ...cells.flatMap(([at]) => ["--then", "D " + at])];
  if (l.shows.some(s => s.kind === "returns")) command.push("--then", "C");
  if (picture) command.push("--last-frame", base + ".rgb565");
  if (page) command.push("--text40", base + ".page.json");
  if (stop) command.push("--stop-after", String(stop));
  const p = Bun.spawn(command, { stdout: "pipe", stderr: "pipe", env: { ...process.env, RIPPLE_ROOT: tools } });
  const [out, err] = await Promise.all([new Response(p.stdout).text(), new Response(p.stderr).text()]);
  const fail = (why: string) => { throw Error(`${l.where}, at the monitor: ${why}`); };
  if (await p.exited) fail(err.trim());
  const text = out.replaceAll("\r\n", "\n");
  const go = text.slice(text.lastIndexOf(`] G ${place(ORIGIN)}\n`) < 0 ? text.search(/\] G \w+:\w{4}\n/) : text.lastIndexOf(`] G ${place(ORIGIN)}\n`));
  const guest = go.slice(go.indexOf("\n") + 1);
  const printed = guest.slice(0, guest.indexOf(stop ? "\nSTOP." : job.returns ? "\nReturned to monitor." : "\nBRK."));
  if (printed !== run.output) fail(`it printed ${JSON.stringify(printed)}`);
  const registers = new Map([...guest.matchAll(/\b([A-Z]+\d?)=([0-9A-F]{4})/g)].map(m => [m[1]!, parseInt(m[2]!, 16)]));
  for (const name of l.shows.filter(s => s.kind === "after").flatMap(s => s.arg.split(/\s+/)).map(s => s.split("=")[0]!))
    if (registers.get(name) !== run.last[register(name, l.where)]) fail(`REGS shows ${name}=${hex(registers.get(name) ?? 0)}`);
  if (stop)
    for (const name of l.shows.filter(s => s.kind === "trace").flatMap(s => s.arg.split(" | ")[0]!.split(/\s+/).slice(1)))
      if (registers.get(name) !== run.steps[stop - 1]!.registers[register(name, l.where)]) fail(`after STOP, REGS shows ${name}=${hex(registers.get(name) ?? 0)}`);
  if (page) {
    const { cells: shown } = await Bun.file(base + ".page.json").json();
    if (shown.join() !== page.cells.join()) fail("the text screen is different");
  }
  for (const [at, value] of cells) {
    const seen = new RegExp(`\nD ${at} +([0-9A-F]{4})`).exec(guest)?.[1];
    if (seen !== hex(value)) fail(`D ${at} shows ${seen}, not ${hex(value)}`);
  }
  if (l.shows.some(s => s.kind === "returns") && !guest.includes("\nReturned to monitor.")) fail("C did not return to the prompt");
  if (picture) {
    const frame = new Uint16Array(await Bun.file(base + ".rgb565").arrayBuffer());
    if (frame.length !== picture.pixels.length || frame.some((v, i) => v !== picture.pixels[i])) fail("it drew a different picture");
  }
  monitored++;
}
const work = await mkdtemp(join(tmpdir(), "ripple-book-"));
try {
  const programs: Job[] = [];
  for (const [n, l] of listings.entries()) {
    const base = join(work, String(n));
    await Bun.write(base + ".asm", resolve(l).join("\n") + "\n");
    await tool(l.where, [rasm, "assemble", base + ".asm", "-o", base + ".pobj", "--max-immediate", "65535", "--bank-size", String(BANK_SIZE)]);
    const { instructions } = await Bun.file(base + ".pobj").json();
    const program = coded(l);
    if (instructions.length !== program.length) throw Error(`${l.where}: expected one instruction per line`);
    program.forEach((x, k) => { const i = instructions[k]; x.cells = [i.opcode, i.word1, i.word2, i.word3]; });
    const ranges = (kind: string) => l.shows.filter(s => s.kind === kind).flatMap(s => s.arg.split(" | ")[0]!.split(/\s+/)).map(s => range(s, l.where)).map(r => [r.bank, r.from, r.count]);
    const setting = (kind: string) => { const s = l.shows.find(s => s.kind === kind); return s && JSON.parse(s.arg); };
    const keep = Math.max(0, ...l.shows.filter(s => s.kind === "trace").map(s => /^all\b/.test(s.arg) ? 5000 : Number(/-(\d+)/.exec(s.arg)![1])));
    programs.push({ where: l.where, code: program.map(x => [x.address!.bank, x.address!.at, ...x.cells!]), memory: ranges("memory"), show: ranges("code"), data: data(l), returns: l.shows.some(s => s.kind === "ret"), input: setting("input") ?? (l.shows.some(s => s.kind === "press") ? " " : ""), keys: setting("keys") && JSON.stringify(setting("keys")), keep });
  }
  await Bun.write(join(work, "jobs.json"), JSON.stringify({ bankSize: BANK_SIZE, memory: MEMORY, limit: STEP_LIMIT, disk: join(work, "disk.img"), programs }));
  await tool("runner", [runner, join(work, "jobs.json"), join(work, "runs.json")]);
  if (sessions.length) {
    const image = join(work, "monitor");
    const here = join(repo, "rvm/examples/riplix16");
    await Bun.write(image + ".asm", await Bun.file(join(here, "monitor.asm")).text() + "\n" + await Bun.file(join(here, "tty.asm")).text());
    const bank = ["--bank-size", String(BANK_SIZE)];
    await tool("the monitor", [rasm, "assemble", image + ".asm", ...bank, "--memory-offset", "1032", "-o", image + ".pobj"]);
    await tool("the monitor", [rasm.replace(/rasm$/, "rlink"), image + ".pobj", ...bank, "--map", image + ".json", "-f", "binary", "-o", image + ".bin"]);
    const readKey = (await Bun.file(image + ".json").json()).code.read_key;
    await Bun.write(join(work, "sessions.json"), JSON.stringify({ image: image + ".bin", readKey, disk: join(work, "disk.img"), sessions: sessions.map(s => [...s.before, ...s.lines].flatMap(l => l.type ? keystrokes(s, l.type).map(k => [k, ""]) : [[l.text, l.button]])) }));
    await tool("a session", [runner, "--sessions", join(work, "sessions.json"), join(work, "transcripts.json")]);
    const transcripts: string[][] = await Bun.file(join(work, "transcripts.json")).json();
    sessions.forEach((s, n) => {
      const said = transcripts[n]!.map(t => t.replaceAll("\r", ""));
      const last = (t: string) => /\[\w \w+:\w{4}\] $/.exec(t)![0];
      s.pieces = [said.shift()!, ...[...s.before, ...s.lines].map(l => l.type ? `\u0001typing in: ${l.type}\n${last(said.splice(0, keystrokes(s, l.type).length).at(-1)!)}` : said.shift()!)];
      // What an earlier session said is not shown again, so only its last prompt is kept, and it can't satisfy an @expect.
      s.pieces = s.pieces.slice(s.before.length);
      const all = (s.boot ? s.pieces[0]! : "") + s.pieces.slice(1).join("");
      for (const text of s.expect) if (!all.includes(text)) throw Error(`${s.where}: the monitor never said ${text}\n${all}`);
    });
  }
  const runs: Run[] = await Bun.file(join(work, "runs.json")).json();
  listings.forEach((l, n) => {
    const [clean, junk] = [runs[n * 2]!, runs[n * 2 + 1]!];
    // What the book shows after a run must not depend on what was in the registers before it.
    const shown = l.shows.filter(s => s.kind === "after").flatMap(s => s.arg.split(/\s+/)).map(s => s.split("=")[0]!);
    const result = (r: Run) => ({ halted: r.halted, error: r.error, output: r.output, memory: r.memory, screen: r.screen, registers: shown.map(name => [name, r.last[register(name, l.where)]]) });
    for (const key of Object.keys(result(clean)) as (keyof ReturnType<typeof result>)[])
      if (JSON.stringify(result(clean)[key]) !== JSON.stringify(result(junk)[key])) throw Error(`${l.where}: its ${key} depend on registers the program never set`);
    l.run = clean;
  });
  await tool("monitor driver", ["cargo", "build", "--release", "--locked", "--manifest-path", join(repo, "Cargo.toml"), "-p", "rvm", "--example", "book_console", "--target-dir", join(tools, "target")]);
  await mkdir(join(tools, "src"), { recursive: true });
  await symlink(join(repo, "src/ripple-asm"), join(tools, "src/ripple-asm")).catch(e => { if (e.code !== "EEXIST") throw e; });
  await Promise.all(listings.map((l, n) => throughMonitor(l, programs[n]!, join(work, `monitor-${n}`))));
} finally { await rm(work, { recursive: true, force: true }); }

const opcodes = "HALT ADD SUB AND OR XOR SLL SRL SLT SLTU ADDI ANDI ORI XORI LI SLLI SRLI LOAD STORE JAL JALR BEQ BNE BLT BGE BRK MUL DIV MOD MULI DIVI MODI LOADC STORC IRET CSRR CSRW SYSCALL ENTERU".split(" ");
/** Only for instructions a program wrote for itself; everything else is shown as the author wrote it. */
function disassemble([op, a, b, c]: number[]): string {
  const name = op === 0x42 ? "NOP" : opcodes[op!];
  const r = (n: number) => names[n] ?? `R${n}`, signed = (n: number) => String(n > 32767 ? n - 65536 : n);
  if (!name) return `(${hex(op!)})`;
  if (["HALT", "NOP", "BRK", "IRET", "SYSCALL"].includes(name)) return name;
  if (name === "LI") return `LI ${r(a!)}, ${b}`;
  if (name === "JALR" && a === 0 && b === 4 && c === 3) return "RET";
  if (name === "JAL") return `JAL ${r(a!)}, ${b}, ${c}`;
  if (/^B|I$/.test(name)) return `${name} ${r(a!)}, ${r(b!)}, ${signed(c!)}`;
  return `${name} ${r(a!)}, ${r(b!)}, ${r(c!)}`;
}

// The sixteen colours of the text screen, from rvm/src/constants.rs.
const palette = "000000 1D2B53 7E2553 008751 AB5236 5F574F C2C3C7 FFF1E8 FF004D FFA300 FFEC27 00E436 29ADFF 83769C FF77A8 FFCCAA".split(" ").map(c => "#" + c);
function png(width: number, height: number, pixels: number[]): string {
  const raw = Buffer.alloc((width * 3 + 1) * height);
  pixels.forEach((p, i) => {
    const at = Math.floor(i / width) * (width * 3 + 1) + 1 + (i % width) * 3;
    const [r, g, b] = [p >> 11, (p >> 5) & 63, p & 31];
    raw.set([(r << 3) | (r >> 2), (g << 2) | (g >> 4), (b << 3) | (b >> 2)], at);
  });
  const chunk = (type: string, body: Buffer) => {
    const out = Buffer.alloc(body.length + 12);
    out.writeUInt32BE(body.length, 0); out.write(type, 4, "ascii"); body.copy(out, 8);
    out.writeUInt32BE(crc32(out.subarray(4, body.length + 8)) >>> 0, body.length + 8);
    return out;
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(width, 0); head.writeUInt32BE(height, 4); head.set([8, 2, 0, 0, 0], 8);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), chunk("IHDR", head), chunk("IDAT", deflateSync(raw)), chunk("IEND", Buffer.alloc(0))]).toString("base64");
}
function draw(screen: NonNullable<Run["screen"]>): string {
  if ("pixels" in screen) return `<img class="screen" alt="${screen.width} by ${screen.height} pixels" width="${screen.width}" height="${screen.height}" src="data:image/png;base64,${png(screen.width, screen.height, screen.pixels)}">`;
  let paint = "", words = "";
  screen.cells.forEach((cell, i) => {
    const [x, y, c, attribute] = [(i % 40) * 8, Math.floor(i / 40) * 16, cell & 255, cell >> 8];
    if (attribute >> 4) paint += `<rect x="${x}" y="${y}" width="8.1" height="16.1" fill="${palette[attribute >> 4]}"/>`;
    if (c && c !== 32) words += `<text x="${x}" y="${y + 12.5}" fill="${palette[attribute & 15]}">${esc(c > 32 && c < 127 ? String.fromCharCode(c) : ".")}</text>`;
  });
  return `<svg class="screen" viewBox="0 0 320 400" shape-rendering="crispEdges" role="img" aria-label="The text screen"><rect width="320" height="400"/>${paint}${words}</svg>`;
}

function render(l: Listing): string {
  const program = coded(l);
  const wide = l.shows.some(s => s.kind === "sheet");
  // Everything a visitor has to type is on the sheet: instructions at I addresses, data words at D addresses.
  const words = data(l);
  let d = 0;
  const rows = l.lines.map(x => {
    const row = [x.label ? `<b>${x.label}</b>` : "", isData(x) ? `<code class="data">${esc(x.text.replace(/^DATA \S+ /, "DATA "))}</code>` : `<code>${esc(x.text)}</code>`, inline(x.comment)];
    if (l.lang === "fragment") return row;
    if (isData(x)) { const [bank, at, values] = words[d++]!; const cells = `<span class="cells">${values.map(hex).join(" ")}</span>`; return wide ? ["D " + place({ bank, at }), cells, "", "", "", ...row] : ["D " + place({ bank, at }), cells, ...row]; }
    if (!x.cells) return [...Array(wide ? 5 : 2).fill(""), ...row];
    return ["I " + place(x.address!), ...(wide ? x.cells.map(hex) : [x.cells.map(hex).join(" ")]), ...row];
  });
  const heads = l.lang === "fragment" ? [] : wide ? ["At", "Opcode", "1st", "2nd", "3rd"] : ["At", "Cells"];
  let html = `<figure>${table([...heads, "Label", "Instruction", "What it does"], rows, "listing")}`;
  const run = l.run;
  const panel = (title: string, content: string) => { html += `<div class="panel"><span>${inline(title)}</span>${content}</div>`; };
  if (run) {
    if (run.error) throw Error(`${l.where}: ${run.error}`);
    // @stuck promises a program that never ends.
    const stuck = l.shows.some(s => s.kind === "stuck");
    if (run.halted === stuck) throw Error(`${l.where}: ${stuck ? "halted, but the text says it cannot" : "did not halt"}`);
    const last = run.last;
    const source = new Map(program.map(x => [place(x.address!), x]));
    const shownAs = (a: Address, cells: number[]) => {
      // Copied code keeps the wording of the line it was copied from.
      const same = (x?: Line) => x?.cells!.join() === cells.join();
      const x = source.get(place(a));
      return (same(x) ? x : program.find(same))?.text ?? disassemble(cells);
    };
    let memories = 0, codes = 0;
    for (const { kind, arg } of l.shows) {
      const [spec, caption] = arg.split(" | ");
      if (["sheet", "stuck", "keys", "press", "returns", "ret"].includes(kind)) continue;
      if (kind === "screen") {
        if (!run.screen) throw Error(`${l.where}: nothing was ever shown on the screen`);
        panel(arg || "The screen", draw(run.screen));
      } else if (kind === "input") {
        panel("Typed at the terminal", `<pre>${esc(JSON.parse(arg).replace(/\n/g, "⏎\n"))}</pre>`);
      } else if (kind === "after") {
        const shown = arg.split(/\s+/).map(item => {
          const [name, want] = item.split("=");
          const value = last[register(name!, l.where)]!;
          if (want !== undefined && number(want) !== value) throw Error(`${l.where}: ${name} is ${value}, the text promises ${want}`);
          return [`<b>${name}</b>`, hex(value), String(value), value > 32767 ? "−" + (65536 - value) : String(value)];
        });
        panel("After the run", table(["Register", "Hex", "Unsigned", "Signed"], shown, "registers"));
      } else if (kind === "output") {
        if (arg && JSON.parse(arg) !== run.output) throw Error(`${l.where}: printed ${JSON.stringify(run.output)}`);
        if (!run.output) throw Error(`${l.where}: printed nothing`);
        panel("Terminal", `<pre>${esc(run.output)}</pre>`);
      } else if (kind === "steps") {
        if (arg && Number(arg) !== run.count) throw Error(`${l.where}: took ${run.count} steps`);
        html += `<p class="steps">${run.count.toLocaleString("en")} instructions carried out.</p>`;
      } else if (kind === "memory") {
        const body: string[][] = [];
        for (const item of spec!.split(/\s+/)) {
          const r = range(item, l.where), values = run.memory[memories++]!;
          if (r.want && r.want.join() !== values.join()) throw Error(`${l.where}: ${item} holds ${values.join()}`);
          for (let k = 0; k < values.length; k += 8) body.push([`<b>D ${place({ bank: r.bank, at: r.from + k })}</b>`, values.slice(k, k + 8).map(hex).join(" ")]);
        }
        panel(caption ?? "Data memory after the run", table(["Address", "Cells"], body, "registers"));
      } else if (kind === "code") {
        const body: string[][] = [];
        for (const item of spec!.split(/\s+/)) {
          const r = range(item, l.where);
          run.code[codes++]!.forEach((cells, k) => { const a = { bank: r.bank, at: r.from + k }; body.push([`<b>I ${place(a)}</b>`, cells.map(hex).join(" "), `<code>${esc(shownAs(a, cells))}</code>`]); });
        }
        panel(caption ?? "Code memory after the run", table(["Address", "Cells", "Instruction"], body, "listing"));
      } else if (kind === "trace") {
        const [steps, ...watch] = spec!.split(/\s+/);
        const [a, b] = steps === "all" ? [1, run.count] : steps!.split("-").map(Number) as [number, number];
        if (b > run.count) throw Error(`${l.where}: the run has only ${run.count} steps`);
        const body = run.steps.slice(a - 1, b).map((s, k) => [String(a + k), place(s), `<code>${s.cells ? esc(shownAs(s, s.cells)) : "(nothing there)"}</code>`, ...watch.map(w => w === "MODE" ? (s.user ? "user" : "super") : hex(s.registers[register(w, l.where)]!))]);
        panel(caption ?? "Step by step", table(["Step", "At", "Instruction", ...watch.map(w => w === "MODE" ? "Mode" : w)], body, "listing"));
      } else throw Error(`${l.where}: unknown directive @${kind}`);
    }
  } else if (l.shows.length) throw Error(`${l.where}: a fragment is not run`);
  return html + (l.caption ? `<figcaption>${inline(l.caption)}</figcaption>` : "") + "</figure>";
}

/** What the terminal showed. The reader's own typing follows the prompt, and is set in bold. */
function renderSession(s: Session): string {
  const prompt = /\[\w \w+:\w{4}\] $/.exec(s.pieces![0]!)![0];
  const text = (s.boot ? s.pieces![0]! : prompt) + s.pieces!.slice(1).join("");
  const body = text.split("\n").map(line => {
    if (line.startsWith("\u0001")) return `<span class="button">${line.slice(1)}</span>`;
    const typed = /^(\[.*\]) \u0001(.*)$/.exec(line);
    if (typed) return `<span class="prompt">${typed[1]}</span> <span class="typing">${esc(typed[2]!)}</span>`;
    const m = /^(\[\w \w+:\w{4}\]) ?(.*)$/.exec(line);
    return m ? `<span class="prompt">${m[1]}</span> <b>${esc(m[2]!)}</b>` : esc(line);
  }).join("\n");
  return `<figure><pre class="session">${body}</pre>${s.caption && `<figcaption>${inline(s.caption)}</figcaption>`}</figure>`;
}
const chapterOf = (id: string) => toc.slice(0, toc.findIndex(t => t.id === id)).findLast(t => t.level === 1)!.title.split(" · ")[0]!;
const programs = () => table(["Program", "Chapter"], listings.map(l => [...l.where.split(" / ").slice(0, 1), l.caption]).map(([id, caption]) => [`<a href="#${id}">${inline(caption!)}</a>`, chapterOf(id!)]));
const body = blocks.map(b => "html" in b ? b.html : "programs" in b ? programs() : "session" in b ? renderSession(b.session) : render(b.listing)).join("\n");
const contents = toc.map(t => `<li class="l${t.level}"><a href="#${t.id}">${inline(t.title)}</a></li>`).join("");
const css = await Bun.file(join(here, "reading.css")).text();
await mkdir(join(here, "dist"), { recursive: true });
await Bun.write(join(here, "dist/The-Ripple-Machine-draft.html"), `<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><title>The Ripple Machine (draft)</title><style>${css}</style></head><body><header><code class="device">&lt;[+-]&gt;</code><small>Royal Institute of Unnecessary Computing</small><strong>The Ripple Machine</strong><em>Working draft</em></header><nav><ul>${contents}</ul></nav><main>${body}</main></body></html>`);
console.log(`${listings.length} listings ran on RVM and matched the text; ${monitored} of them were also typed into the monitor, and ${sessions.length} sessions were recorded there. Wrote book/dist/The-Ripple-Machine-draft.html`);
