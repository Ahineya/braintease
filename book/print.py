"""Typeset dist/The-Ripple-Machine.pdf from the pages that prepare.ts has checked.

Chrome prints the book twice: the first time to find out on which page everything is, the second time
with those numbers in the contents. Needs Chrome and pypdf:

    bun book/prepare.ts && python3 book/print.py
"""
import html
import os
from pathlib import Path
import re
import subprocess
import tempfile

from pypdf import PdfReader, PdfWriter

HERE = Path(__file__).parent
CHROME = os.environ.get("CHROME", "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome")
TITLE = "The Ripple Machine"
STRIPES = '<svg class="stripes" viewBox="0 0 850 1100" preserveAspectRatio="none">' + "".join(
    f'<path d="M{x} 0h62L{x - 62} 250h-62Z" fill="{c}"/>' for x, c in ((560, "#3f6f6b"), (642, "#c2512d"), (724, "#dc9a45"))) + "</svg>"


def plain(text):
    return html.unescape(re.sub(r"<[^<>]+>", "", text)).strip()


def css_string(text):
    return '"' + text.replace("\\", "\\\\").replace('"', '\\"') + '"'


def book(pages, blanks=frozenset()):
    """The whole book as one HTML page. `pages` says where each id is, and is empty the first time.
    `blanks` are the plates that need an empty page in front of them."""
    blank = lambda id: '<section class="plate"></section>' if id in blanks else ""
    source = (HERE / "dist/The-Ripple-Machine-draft.html").read_text()
    body = re.search(r"<main>(.*)</main>", source, re.S)[1]
    front, back = ((HERE / f"cover-{side}.svg").read_text() for side in ("front", "back"))
    page = lambda id: f'<span class="pg">{pages.get(id, 888)}</span>'
    body = re.sub(r"<audio.*?</audio>", "", body, flags=re.S)
    # A figure that would fill most of a page may be broken; the others are kept whole.
    def figure(m):
        rows = m[0].count("<tr") + m[0].count("\n") * .9 + 12 * m[0].count('class="screen"') + 22 * m[0].count('class="lamps"')
        return m[0].replace("<figure>", '<figure class="long">', 1) if rows > 12 else m[0]
    body = re.sub(r"<figure>.*?</figure>", figure, body, flags=re.S)
    # A table that fits on half a page is kept whole, too.
    body = re.sub(r'<table(?: class="(?:listing|registers)")?>.*?</table>', lambda m: re.sub(r'^<table(?: class="(\w+)")?>', lambda t: f'<table class="whole {t[1] or ""}">', m[0]) if m[0].count("<tr") <= 18 else m[0], body, flags=re.S)
    # The list of programs, which is the last table, gets page numbers.
    before, last = body.rsplit("<th>Chapter</th></tr></thead>", 1)
    body = before + "<th>Chapter</th><th>Page</th></tr></thead>" + last
    body = re.sub(r'(<tr><td><a href="#([\w-]+)">[^<]*(?:<code>[^<]*</code>[^<]*)*</a></td><td>[^<]*</td>)</tr>', lambda m: f"{m[1]}<td>{page(m[2])}</td></tr>", body)

    rules, out, contents, part = [], [], [], TITLE
    for piece in re.split(r'(?=<h1 class="part"|<h2 id=)', body):
        if not piece.strip():
            continue
        if piece.startswith("<h1"):
            part = plain(re.sub(r"<small>.*?</small>", "", re.match(r"<h1.*?</h1>", piece, re.S)[0]))
            out.append(f'{blank(re.search(r'id="([^"]+)"', piece)[1])}<section class="plate part">{STRIPES}<div>{piece}</div></section>')
        else:
            heading = re.match(r'<h2 id="([\w-]+)">(.*?)</h2>', piece, re.S)
            chapter = plain(re.sub(r"<small>.*?</small>", "", heading[2]))
            name = "c-" + heading[1]
            head = lambda side, text: f"@top-{side} {{ content: {css_string(text)}; font: 600 7.6pt 'Avenir Next', sans-serif; color: #5f6a67; vertical-align: bottom; padding-bottom: 7mm; }}"
            foot = lambda side: f"@bottom-{side} {{ content: counter(page); font: 600 8.6pt 'Avenir Next', sans-serif; color: #234746; vertical-align: top; padding-top: 7mm; }}"
            rules.append(f"@page {name}:left {{ {head('left', part)} {foot('left')} }} @page {name}:right {{ {head('right', chapter)} {foot('right')} }}")
            out.append(f'<section class="chapter" style="page: {name}">{piece}</section>')
        for tag, id, title in re.findall(r'<(h[123])(?: class="part")? id="([\w-]+)">(.*?)</h[123]>', piece, re.S):
            number = re.search(r"<small>(?:Chapter |Appendix )?(.*?)</small>", title)
            text = re.sub(r"<small>.*?</small>", "", title)
            label = f"{number[1]} &nbsp;{text}" if number else text
            if text != "Exercises":
                contents.append(f'<li class="l{int(tag[1]) - 1}"><a href="#{id}"><span>{label}</span>{page(id)}</a></li>')
    css = (HERE / "print.css").read_text() + "\n".join(rules)
    title = '<section class="plate title"><code class="device">&lt;[+-]&gt;</code><h1>The Ripple Machine</h1><p>Owner’s manual for the Ripple I</p><p class="maker">Royal Institute of Unnecessary Computing</p></section>'
    return (f'<!doctype html><html lang="en"><head><meta charset="utf-8"><title>{TITLE}</title><style>{css}</style></head><body>'
            f'<section class="plate">{front}</section><section class="plate"></section>{title}<section class="plate"></section>'
            f'<section class="contents"><h2>Contents</h2><ul>{"".join(contents)}</ul></section>'
            f'{"".join(out)}{blank("back")}<section class="plate" style="break-after: auto"><a id="back" href="#back"></a>{back}</section></body></html>')


def empty_pages(pages, blanks):
    """Parts begin on a right-hand page, and the back cover is on a left-hand one."""
    plates = sorted((page, id) for id, page in pages.items() if re.fullmatch(r"part-[ivx]+|back", id))
    needed, before = set(), 0
    for page, id in plates:
        natural = page - sum(1 for p, i in plates if i in blanks and p <= page)
        if (natural + before) % 2 == (1 if id == "back" else 0):
            needed.add(id)
            before += 1
    return frozenset(needed)


def typeset(pages, blanks, folder):
    source, target = folder / "book.html", folder / "book.pdf"
    source.write_text(book(pages, blanks))
    target.unlink(missing_ok=True)
    subprocess.run([CHROME, "--headless", "--disable-gpu", "--no-pdf-header-footer", "--generate-pdf-document-outline", f"--print-to-pdf={target}", source.as_uri()],
                   check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, timeout=300)
    reader = PdfReader(target)
    return reader, {name.lstrip("/"): reader.get_destination_page_number(d) + 1 for name, d in reader.named_destinations.items()}


def main():
    with tempfile.TemporaryDirectory() as temp:
        pages, blanks = {}, frozenset()
        for _ in range(6):
            reader, found = typeset(pages, blanks, Path(temp))
            needed = empty_pages(found, blanks)
            if found == pages and needed == blanks:
                break
            pages, blanks = found, needed
        else:
            raise SystemExit("The page numbers never settled")
        missing = set(re.findall(r'href="#([\w-]+)"', book(pages))) - pages.keys()
        if missing:
            raise SystemExit(f"No page for {sorted(missing)}")
        writer = PdfWriter(clone_from=reader)
        writer.add_metadata({"/Title": TITLE, "/Author": "Royal Institute of Unnecessary Computing", "/Subject": "Owner’s manual for the Ripple I"})
        target = HERE / "dist/The-Ripple-Machine.pdf"
        writer.write(target)
        print(f"{len(reader.pages)} pages. Wrote {target.relative_to(HERE.parent)}")


if __name__ == "__main__":
    main()
