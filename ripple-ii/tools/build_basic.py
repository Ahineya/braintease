"""Build the distributed interpreter by typing the normal commands inside rOS."""
from pathlib import Path
import subprocess
import sys
import tempfile

from fat_image import file_bytes


def build_basic(vm, build, sources):
    with tempfile.TemporaryDirectory() as temp:
        disk = Path(temp) / "build.img"
        system = [build / name for name in ("IO.SYS", "KERNEL.SYS", "COMMAND.COM", "REDAS.RXE", "LINK.RXE")]
        subprocess.run(["node", Path(__file__).with_name("mkfat16.mjs"), "--work-disk", "-o", disk,
                        *system, f"{build}/ENTRY.RPO:SDK/ENTRY.RPO", *sources], check=True)
        commands = [f"REDAS {src.name}" for src in sources]
        commands += ["LINK " + " ".join(src.stem + ".RPO" for src in sources),
                     "BASIC", "PRINT 21+21", "BYE", "EXIT"]
        guest = subprocess.run([vm, build / "bios.bin", "--disk", disk, "--jit", "--headless",
                                "--audio", "off", "--net", "off", "--bank-size", "64000",
                                "--code-memory", "512000", "--memory", "4096000", "--timeout", "240",
                                "--input", "\n".join(commands) + "\n"], capture_output=True,
                               text=True, timeout=250)
        expected = [f"RedAs wrote {s.stem}.RPO and {s.stem}.LST." for s in sources]
        expected += ["Wrote BASIC.RXE.", "\n 42 \nREADY", "Goodbye."]
        if guest.returncode or any(line not in guest.stdout for line in expected):
            raise SystemExit(guest.stdout + guest.stderr)
        binary = file_bytes(disk.read_bytes(), b"BASIC   RXE")
        if not binary:
            raise SystemExit("Guest did not create BASIC.RXE")
        out = build / "BASIC.RXE.tmp"
        out.write_bytes(binary)
        out.replace(build / "BASIC.RXE")
        print("RedAs assembled all BASIC modules, LINK produced BASIC.RXE, and BASIC printed 42.")


if __name__ == "__main__":
    build_basic(Path(sys.argv[1]), Path(sys.argv[2]), list(map(Path, sys.argv[3:])))
