"""Build guest-written assembly programs with the installed rOS assembler and linker."""
from pathlib import Path
import subprocess
import sys
import tempfile

from fat_image import file_bytes


def build_assembly(vm, build, sources):
    name = sources[0].stem
    with tempfile.TemporaryDirectory() as temp:
        disk = Path(temp) / "build.img"
        system = [build / name for name in ("IO.SYS", "KERNEL.SYS", "COMMAND.COM", "REDAS.RXE", "LINK.RXE")]
        subprocess.run(["node", Path(__file__).with_name("mkfat16.mjs"), "--work-disk", "-o", disk,
                        *system, f"{build}/ENTRY.RPO:SDK/ENTRY.RPO", *sources], check=True)
        assembly = [src for src in sources if src.suffix == ".ASM"]
        commands = [f"REDAS {src.name}" for src in assembly]
        commands.append("LINK " + " ".join(src.stem + ".RPO" for src in assembly))
        if name == "OBC":
            # The seed is used only to compile the classifier for the first time.
            core = [src.stem + ".RPO" for src in assembly if src.stem != "OBSEED"]
            commands += ["OBC OBCHAR.MOD", "REDAS OBCHAR.ASM", "LINK " + " ".join([*core, "OBCHAR.RPO"])]
        if name == "BASIC":
            commands += ["BASIC", "PRINT 21+21", "BYE"]
        commands.append("EXIT")
        guest = subprocess.run([vm, build / "bios.bin", "--disk", disk, "--jit", "--headless",
                                "--audio", "off", "--net", "off", "--bank-size", "64000",
                                "--code-memory", "512000", "--memory", "4096000", "--timeout", "240",
                                "--input", "\n".join(commands) + "\n"], capture_output=True,
                               text=True, timeout=250)
        expected = [f"RedAs wrote {s.stem}.RPO and {s.stem}.LST." for s in assembly]
        expected += [f"Wrote {name}.RXE.", "Goodbye."]
        if name == "BASIC":
            expected.append("\n 42 \nREADY")
        if name == "OBC":
            expected += ["OBC wrote OBCHAR.ASM", "RedAs wrote OBCHAR.RPO and OBCHAR.LST."]
            if guest.stdout.count("Wrote OBC.RXE.") != 2:
                raise SystemExit(guest.stdout + guest.stderr)
        if guest.returncode or any(line not in guest.stdout for line in expected):
            raise SystemExit(guest.stdout + guest.stderr)
        binary = file_bytes(disk.read_bytes(), f"{name:<8}RXE".encode("ascii"))
        if not binary:
            raise SystemExit(f"Guest did not create {name}.RXE")
        out = build / f"{name}.RXE.tmp"
        out.write_bytes(binary)
        out.replace(build / f"{name}.RXE")
        print(f"Built {name}.RXE with guest RedAs and LINK.")


if __name__ == "__main__":
    build_assembly(Path(sys.argv[1]), Path(sys.argv[2]), list(map(Path, sys.argv[3:])))
