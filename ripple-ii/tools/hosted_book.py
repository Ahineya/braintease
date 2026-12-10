#!/usr/bin/env python3
"""Type one resolved book listing into the stock Ripple I monitor under DOS."""
import argparse
import json
import shutil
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
    parser.add_argument("--raw-frame", type=Path, help="capture RGB565 output in a second run")
    parser.add_argument("--capture-frame", type=int, default=1, help="presentation number for --raw-frame")
    args = parser.parse_args()
    job = json.loads(args.job.read_text())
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
        raw_disk = Path(folder) / "RIPPLE1.DSK"
        with raw_disk.open("wb") as blank:
            blank.truncate(524288)
        media.append(raw_disk)
        inputs = []
        if job.get("keys"):
            replay = Path(folder) / "keys.json"
            events = job["keys"]
            replay.write_text(events if isinstance(events, str) else json.dumps(events))
            inputs = ["--input-script", replay]
        subprocess.run(["node", HERE / "tools/mkfat16.mjs", "-o", disk, *images, *media],
                       check=True, stdout=subprocess.DEVNULL)
        command = [args.vm, args.build / "bios.bin", "--disk", disk, "--headless",
                                 "--guest-ctrl-c", "--bank-size", "64000", "--memory", "4096000",
                                 "--code-memory", "512000", "--audio", "off", "--net", "off",
                                 *([] if args.interpreter else ["--jit"]), "--timeout", str(args.timeout),
                                 *inputs, "--input", text]
        if args.raw_frame:
            copy = Path(folder) / "capture.img"
            shutil.copyfile(disk, copy)
            capture = command.copy()
            capture[capture.index("--disk") + 1] = copy
            frame = Path(folder) / "frame.rgb565"
            subprocess.run([*capture, "--raw-frame", frame, "--capture-frame", str(args.capture_frame)],
                           stdout=subprocess.DEVNULL, timeout=args.timeout + 10, check=True)
            if not frame.is_file():
                parser.error("the requested frame was never presented")
            shutil.copyfile(frame, args.raw_frame)
        result = subprocess.run(command, stdout=subprocess.PIPE, text=True, timeout=args.timeout + 10)
        sys.stdout.write(result.stdout)
        if result.returncode or "RIPPLE1:" in result.stdout or "Goodbye." not in result.stdout:
            return 1
        receipt = result.stdout.partition("] " + sheet[-1] + "\n")[2]
        if not any(mark in receipt for mark in ("\nSTOP.", "\nBRK.", "\nReturned to monitor.")):
            return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
