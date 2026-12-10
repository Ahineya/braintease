#!/usr/bin/env python3
"""Type one resolved book listing into the stock Ripple I monitor under DOS."""
import argparse
import json
from pathlib import Path
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parents[1]
ROOT = HERE.parent
sys.path.insert(0, str(ROOT / "rvm/examples/riplix16"))
from book_monitor import commands


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("job", type=Path, help="a book-runner listing with code, data and optional input")
    parser.add_argument("--then", action="append", default=[], help="monitor command after the visitor stops")
    parser.add_argument("--rit", type=Path, help="decoded input cassette")
    parser.add_argument("--stop", action="store_true", help="send the rOS stop key after starting the visitor")
    parser.add_argument("--interpreter", action="store_true", help="disable JIT")
    parser.add_argument("--timeout", type=int, default=60, help="wall time limit in seconds")
    parser.add_argument("--build", type=Path, default=HERE / "build")
    parser.add_argument("--vm", type=Path, default=ROOT / "target/release/rvm")
    args = parser.parse_args()
    job = json.loads(args.job.read_text())
    if job.get("keys"):
        parser.error("this serial test accepts terminal input; structured event replay needs a hosted input device")
    if args.timeout <= 0:
        parser.error("--timeout must be positive")
    if job.get("tape") and not args.rit:
        parser.error("this listing requires a decoded cassette supplied with --rit")
    sheet = commands(job)
    text = "\n".join(["RIPPLE1" + (" BOOK.RIT" if args.rit else ""), *sheet]) + "\n"
    text += job.get("input", "") + ("\x03" if args.stop else "")
    text += "\n".join([*args.then, "Q", "EXIT"]) + "\n"
    with tempfile.TemporaryDirectory(prefix="ripple-ii-book-") as folder:
        disk = Path(folder) / "book.img"
        images = [args.build / name for name in ("IO.SYS", "KERNEL.SYS", "COMMAND.COM", "RIPPLE1.RXE")]
        media = [f"{args.rit.resolve()}:BOOK.RIT"] if args.rit else []
        subprocess.run(["node", HERE / "tools/mkfat16.mjs", "-o", disk, *images, *media],
                       check=True, stdout=subprocess.DEVNULL)
        result = subprocess.run([args.vm, args.build / "bios.bin", "--disk", disk, "--headless",
                                 "--guest-ctrl-c", "--bank-size", "64000", "--memory", "4096000",
                                 "--code-memory", "512000", "--audio", "off", "--net", "off",
                                 *([] if args.interpreter else ["--jit"]), "--timeout", str(args.timeout),
                                 "--input", text], stdout=subprocess.PIPE, text=True, timeout=args.timeout + 10)
        sys.stdout.write(result.stdout)
        if result.returncode or "RIPPLE1:" in result.stdout or "Goodbye." not in result.stdout:
            return 1
        receipt = result.stdout.partition("] " + sheet[-1] + "\n")[2]
        if not any(mark in receipt for mark in ("\nSTOP.", "\nBRK.", "\nReturned to monitor.")):
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
