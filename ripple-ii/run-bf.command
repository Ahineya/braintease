#!/usr/bin/env python3
"""Boot Ripple II on the hosted Brainfuck CPU with a disposable FAT16 drive."""
import argparse
import fcntl
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile

here = Path(__file__).resolve().parent
tools = Path(os.environ.get("TOOLS_ROOT", here.parent)).resolve()
parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
parser.add_argument("--disk", type=Path, help="existing FAT16 volume to copy for this session")
parser.add_argument("--stock", action="store_true", help="run the original byte-at-a-time SYS1 loader")
options, runner = parser.parse_known_args()
if runner[:1] == ["--"]:
    runner = runner[1:]
source = (options.disk or here / "media/work.img").resolve()
if options.disk and not source.is_file():
    parser.error(f"Disk image does not exist: {source}")


def run(*args):
    subprocess.run(args, cwd=here, stdout=sys.stderr, check=True)


def copy_volume(source, disk):
    if not source.is_file():
        return False
    sidecar = Path(str(source) + ".lock")
    if not sidecar.exists():
        shutil.copyfile(source, disk)
        return True
    with sidecar.open("rb") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_SH | fcntl.LOCK_NB)
        except BlockingIOError:
            if options.disk:
                sys.exit(f"Disk is already in use: {source}")
            print("Work disk is in use. Building a fresh session volume.", file=sys.stderr)
            return False
        shutil.copyfile(source, disk)
        return True


make = ["make", "-s", f"TOOLS_ROOT={tools}"]
rbf = tools / "target/release/rbf"
build = here / "build"
build.mkdir(exist_ok=True)
profile = "build/bf-stock" if options.stock else "build/bf-bulk"
with tempfile.TemporaryDirectory(prefix="ripple-ii-bf-") as session:
    disk = Path(session) / "work.img"
    with (build / ".build.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if not all((tools / name).is_file() for name in
                   ("target/release/rcc", "target/release/rvm", "src/ripple-asm/target/release/rasm", "src/ripple-asm/target/release/rlink")):
            run(*make, "tools")
        if not rbf.is_file():
            run("cargo", "build", "--release", "--locked", "--manifest-path", tools / "Cargo.toml",
                "--target-dir", tools / "target", "-p", "rbf")
        targets = ["bios.bf"]
        if not options.stock:
            targets += ["IO.SYS", "KERNEL.SYS"]
        run(*make, f"BUILD={profile}", f"ROS_BULK_BOOT={int(not options.stock)}",
            *(f"{profile}/{name}" for name in targets))
        if not copy_volume(source, disk):
            run(*make, "BUILD=build", f"DISK={disk}", "disk")
        if not options.stock:
            run("node", "tools/mkfat16.mjs", "--update", "-o", disk,
                f"{profile}/IO.SYS", f"{profile}/KERNEL.SYS")
    args = runner or ["--jit", "--net", "off", "--tty-stdin"]
    result = subprocess.run([rbf, here / profile / "bios.bf", "--disk", disk, *args])
    sys.exit(result.returncode)
