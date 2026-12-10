#!/usr/bin/env python3
"""Build and start Ripple II with its own persistent FAT16 volume."""
import argparse
import fcntl
import os
from pathlib import Path
import subprocess
import sys

here = Path(__file__).resolve().parent
tools = Path(os.environ.get("TOOLS_ROOT", here.parent)).resolve()
vm = tools / "target/release/rvm"
parser = argparse.ArgumentParser(add_help=False, allow_abbrev=False)
parser.add_argument("--disk", type=Path)
options, vm_args = parser.parse_known_args()
if "-h" in vm_args or "--help" in vm_args:
    print("Usage: run.command [--disk EXISTING_IMAGE] [--tape WAV] [rvm options]")
    sys.exit(0)

disk = (options.disk or here / "media/work.img").resolve()
if options.disk and not disk.is_file():
    sys.exit(f"Disk image does not exist: {disk}")
disk.parent.mkdir(parents=True, exist_ok=True)
with Path(str(disk) + ".lock").open("a") as drive_lock:
    try:
        fcntl.flock(drive_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        sys.exit(f"Disk is already in use: {disk}")

    build = here / "build"
    build.mkdir(exist_ok=True)
    with (build / ".build.lock").open("a") as build_lock:
        fcntl.flock(build_lock, fcntl.LOCK_EX)
        make = ["make", "-s", "-C", str(here), "BUILD=build", f"TOOLS_ROOT={tools}"]
        bins = [vm, tools / "target/release/rcc", tools / "src/ripple-asm/target/release/rasm",
                tools / "src/ripple-asm/target/release/rlink"]
        if any(not path.is_file() for path in bins):
            subprocess.run([*make, "tools"], stdout=sys.stderr, check=True)
        target = ["images"] if options.disk else ["disk", "BOOT_INSTALL=--boot", f"DISK={disk}"]
        subprocess.run([*make, *target], stdout=sys.stderr, check=True)

    # Keep the drive locked for the lifetime of the running VM.
    os.set_inheritable(drive_lock.fileno(), True)
    if sys.stdin.isatty() and not any(flag in vm_args for flag in ("--headless", "--debug", "-d", "--tui", "-t")):
        for flag in ("--visual", "--guest-window-close"):
            if flag not in vm_args:
                vm_args.append(flag)
        if not any(arg == "--clock" or arg.startswith("--clock=") for arg in vm_args):
            vm_args += ["--clock", "paced"]
    os.execv(vm, [str(vm), str(build / "bios.bin"), "--disk", str(disk),
                  "--bank-size", "64000", "--code-memory", "512000", "--memory", "4096000",
                  "--jit", "--recorder", "--guest-ctrl-c", *vm_args])
