#!/usr/bin/env python3
"""Build and exercise the three monitor pilots from the book's assembly fences."""
import argparse
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import tempfile

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
TOOL = HERE.parent / "book_monitor.py"
TOOLS = Path(os.environ.get("RIPPLE_ROOT", ROOT)) / "src/ripple-asm/target/release"
BANK, ORIGIN = 64000, 0x0200
LESSONS = {"arithmetic": "Six times seven, assembled", "picture": "Ripples", "irq": "An interruption"}


def prepare(draft, title, slug, work):
    marker = "```asm | " + title + "\n"
    if draft.count(marker) != 1:
        raise ValueError(f"expected one manuscript fence for {title}")
    fence = draft.split(marker, 1)[1].split("\n```", 1)[0]
    data, source = [], []
    for raw in fence.splitlines():
        line = raw.partition(";")[0].strip()
        if line.startswith("DATA "):
            _, address, words = line.split(None, 2)
            bank, addr = (int(x, 16) for x in address.split(":"))
            data.append([bank, addr, [int(x.strip(), 0) for x in words.split(",")]])
        elif line.startswith("AT "):
            if source or line.split()[1].upper() != "1:0200":
                raise ValueError(f"{title}: the pilot expects one section at I 1:0200")
        elif line:
            label, colon, instruction = line.partition(":")
            if colon:
                source.append(label + ":")
                line = instruction.strip()
            if line:
                source.append(line)

    # Proposed book edits, kept on the machine side until the author adopts them.
    endings = {
        "arithmetic": ["BRK", "RET"],
        "picture": ["LI T0, 2", "wait_key:", "LOAD T1, R0, T0", "BEQ T1, R0, wait_key", "BRK"],
        "irq": ["BRK"],
    }
    if "HALT" in source:
        stop = source.index("HALT")
        source[stop:stop + 1] = endings[slug]
    labels = {line[:-1] for line in source if line.endswith(":")}
    for i, line in enumerate(source):
        match = re.fullmatch(r"(LI\s+\w+,\s*)(\w+)", line)
        if match and match[2] in labels:
            source[i] = match[1] + "%offset(" + match[2] + ")"

    # Give rlink the real placement before it resolves CALL and code labels.
    # Only the listing's own slots are ever deposited in the running monitor.
    base = BANK + ORIGIN
    asm = work / "lesson.asm"
    asm.write_text(".code\n" + "NOP\n" * base + "\n".join(source) + "\n")
    obj, image = work / "lesson.pobj", work / "lesson.bin"
    subprocess.run([TOOLS / "rasm", "assemble", asm, "--bank-size", str(BANK), "-o", obj],
                   check=True, stdout=subprocess.DEVNULL)
    subprocess.run([TOOLS / "rlink", obj, "--bank-size", str(BANK), "-f", "binary", "-o", image],
                   check=True, stdout=subprocess.DEVNULL)
    blob = image.read_bytes()
    bank_size, _, count = struct.unpack_from("<HII", blob, 5)
    if blob[:5] != b"RLINK" or bank_size != BANK or not base < count <= 2 * BANK:
        raise ValueError(f"unexpected linked layout for {title}")
    code = []
    for i in range(base, count):
        op, _, a, b, c = struct.unpack_from("<BBHHH", blob, 15 + 8 * i)
        code.append([1, i - BANK, op, a, b, c])
    return {"where": title, "code": code, "data": data, "input": " " if slug == "picture" else ""}


def check(out):
    out.mkdir(parents=True, exist_ok=True)
    draft = (ROOT / "book/manuscript.md").read_text()
    with tempfile.TemporaryDirectory() as temp:
        for slug, title in LESSONS.items():
            job = prepare(draft, title, slug, Path(temp))
            path = out / (slug + ".json")
            path.write_text(json.dumps(job) + "\n")
            sheet = subprocess.check_output([TOOL, path, "--sheet"])
            (out / (slug + ".monitor")).write_bytes(sheet)
            cmd = [TOOL, path, "--then", "REGS"]
            if slug == "arithmetic":
                cmd += ["--then", "C"]
            if slug == "picture":
                cmd += ["--then", "D 1:0002", "--frame", out / "picture.rgb565"]
            if slug == "irq":
                cmd += ["--then", "D 0:0016", "--then", "D 0:0018"]
            console = subprocess.check_output(cmd).decode().replace("\r\n", "\n")
            (out / (slug + ".txt")).write_text(console)
            guest = console.split("] G 1:0200\n", 1)[1]
            expected = {
                "arithmetic": ["[I 1:0203] REGS", "T2=002A", "PC=0204", "Returned to monitor."],
                "picture": ["[I 1:021F] REGS", "RV0=0000", "T1=0020", "D 1:0002  0140"],
                "irq": ["A*B\nBRK.", "[I 1:0210] REGS", "SP=0000", "T2=0042", "D 0:0016  0003", "D 0:0018  0000"],
            }
            for text in expected[slug]:
                if text not in guest:
                    raise ValueError(f"{title}: missing {text!r} in guest transcript")
            if slug == "picture":
                raw = (out / "picture.rgb565").read_bytes()
                expected_pixels = bytearray()
                for y in range(200):
                    for x in range(320):
                        blue = (((x - 160)**2 + (y - 100)**2) >> 6) & 31
                        expected_pixels.extend(struct.pack("<H", (blue << 6) | blue))
                if raw != expected_pixels:
                    raise ValueError("Ripples: captured frame differs from the 320×200 pattern")
            print(f"PASS {title} ({len(job['code'])} instructions, "
                  f"{sum(len(row[2]) for row in job['data'])} DATA words)")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", type=Path, help="keep coding sheets, jobs, transcripts and raw picture")
    args = parser.parse_args()
    if args.out:
        check(args.out)
    else:
        with tempfile.TemporaryDirectory() as temp:
            check(Path(temp))
