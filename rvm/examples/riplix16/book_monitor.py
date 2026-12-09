#!/usr/bin/env python3
"""Enter one resolved book listing through the Riplix16 serial monitor."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
BANK = 64000


def number(value, limit, what):
    if type(value) is not int or not 0 <= value < limit:
        raise ValueError(f"invalid {what}: {value!r}")
    return value


def commands(job):
    """Use the book runner's [bank, offset, ...] rows. All monitor input is hex."""
    lines = []
    seen = set()
    previous = None

    def write(space, bank, at, words):
        nonlocal previous
        number(bank, 2 if space == "I" else 4, "bank")
        number(at, BANK, "offset")
        if (space, bank, at) in seen:
            raise ValueError(f"duplicate {space} {bank:X}:{at:04X}")
        seen.add((space, bank, at))
        if previous != (space, bank, at - 1):
            lines.append(f"{space} {bank:X}:{at:04X}")
        lines.append("W " + " ".join(f"{number(w, 65536, 'word'):04X}" for w in words))
        previous = space, bank, at

    for bank, addr, values in job.get("data", []):
        number(bank, 4, "data bank")
        number(addr, BANK, "data offset")
        for i, word in enumerate(values):
            write("D", bank, addr + i, (word,))
    for bank, addr, op, a, b, c in job["code"]:
        number(op, 256, "opcode")
        write("I", bank, addr, (op, a, b, c))
    if not job["code"]:
        raise ValueError("the sheet needs an entry instruction")
    bank, addr = job["code"][0][:2]
    lines.append(f"G {bank:X}:{addr:04X}")
    return lines


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("listing", type=Path, help="one book-runner program object (JSON)")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--sheet", action="store_true", help="print the exact monitor keystrokes")
    mode.add_argument("--live", action="store_true", help="leave keyboard and graphics with the reader")
    parser.add_argument("--then", action="append", default=[], metavar="COMMAND",
                        help="monitor command after the visitor stops, e.g. REGS or C")
    parser.add_argument("--frame", type=Path, help="save the first guest presentation as .png or .rgb565")
    parser.add_argument("--last-frame", type=Path, help="save the last guest RGB presentation")
    parser.add_argument("--text40", type=Path, metavar="FILE",
                        help="save the last guest TEXT40 flush as .txt or .json (character/attribute cells)")
    parser.add_argument("--stop-after", type=int, metavar="N",
                        help="send panel STOP after N guest instructions, counting from entry")
    args = parser.parse_args()
    captures = [path for path in (args.frame, args.last_frame, args.text40) if path]
    if (args.sheet or args.live) and (args.then or captures or args.stop_after is not None):
        parser.error("capture, counted STOP and --then are for automated runs")
    if any(path.suffix not in (".png", ".rgb565") for path in (args.frame, args.last_frame) if path):
        parser.error("RGB capture needs a .png or .rgb565 file")
    if args.text40 and args.text40.suffix not in (".txt", ".json"):
        parser.error("--text40 needs a .txt or .json file")
    if len({path.resolve() for path in captures}) != len(captures):
        parser.error("each capture needs a separate output file")
    if args.stop_after is not None and not 0 <= args.stop_after <= 2**64 - 1:
        parser.error("--stop-after needs a nonnegative 64-bit instruction count")
    if any(not s.strip() or not s.isascii() or "\n" in s or "\r" in s for s in args.then):
        parser.error("each --then must be one monitor command")
    job = json.loads(args.listing.read_text())
    sheet = commands(job)
    if args.sheet:
        print("\n".join(sheet))
        return
    keys = "\r".join(sheet) + "\r"
    root = Path(os.environ.get("RIPPLE_ROOT", HERE.parents[2]))
    assembler = root / "src/ripple-asm/target/release"
    config = ["--bank-size", str(BANK)]
    with tempfile.TemporaryDirectory(prefix="riplix16-book-") as temp:
        work = Path(temp)
        source = work / "monitor.asm"
        source.write_text((HERE / "monitor.asm").read_text() + "\n" + (HERE / "tty.asm").read_text())
        obj = work / "monitor.pobj"
        image = work / "monitor.bin"
        subprocess.run([assembler / "rasm", "assemble", source, *config, "--memory-offset", "1032",
                        "-o", obj], check=True, stdout=subprocess.DEVNULL)
        subprocess.run([assembler / "rlink", obj, *config, "--map", work / "symbols.json", "-f", "binary", "-o", image],
                       check=True, stdout=subprocess.DEVNULL)
        vm = [root / "target/release/rvm", image, "--riplix16-panel", *config, "--memory",
              str(4 * BANK), "--code-memory", str(2 * BANK), "--net", "off"]
        if args.live:
            subprocess.run([*vm, "--visual", "--guest-window-close", "--clock", "paced",
                            "--audio", "on", "--disk", work / "live.disk", "--input", keys], check=True)
            return

        replay = job.get("keys")
        symbols = json.loads((work / "symbols.json").read_text())["code"]
        session = {
            "read_key": symbols["read_key"],
            "deposits": "\r".join(sheet[:-1]) + "\r",
            "go": sheet[-1],
            "entry": job["code"][0][:2],
            "input": job.get("input", ""),
            "keys": json.dumps(replay) if isinstance(replay, list) else replay,
            "then": args.then,
            "frame": str(args.frame.resolve()) if args.frame else None,
            "last_frame": str(args.last_frame.resolve()) if args.last_frame else None,
            "text40": str(args.text40.resolve()) if args.text40 else None,
            "stop_after": args.stop_after,
        }
        driver = root / "target/release/examples/book_console"
        if not driver.is_file():
            raise ValueError("build the reader driver with cargo build --release -p rvm --example book_console")
        subprocess.run([driver], cwd=work, input=json.dumps(session).encode(), check=True)


if __name__ == "__main__":
    try:
        main()
    except (KeyError, TypeError, ValueError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"book monitor: {error}")
