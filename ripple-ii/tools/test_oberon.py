"""Compile, edit, link, and rebuild the Oberon bootstrap on a disposable rOS disk."""
from pathlib import Path
import shutil
import subprocess

from fat_image import file_bytes


def check(vm, build, temp, master):
    disk = temp / "oberon.img"
    shutil.copyfile(master, disk)

    def boot(*commands):
        guest = subprocess.run(
            [vm, build / "bios.bin", "--disk", disk, "--jit", "--headless",
             "--net", "off", "--audio", "off", "--bank-size", "64000",
             "--code-memory", "512000", "--memory", "4096000", "--timeout", "70",
             "--input", "\n".join((*commands, "EXIT", ""))],
            capture_output=True, text=True, timeout=80, check=True)
        assert "Goodbye." in guest.stdout, guest.stdout[-1500:]
        return guest.stdout

    def install(name, source):
        path = temp / name
        path.write_text(source)
        subprocess.run(["node", Path(__file__).with_name("mkfat16.mjs"),
                        "--update", "-o", disk, path], check=True)

    def output(ext):
        return file_bytes(disk.read_bytes(), b"TEST    " + ext.encode())

    out = boot(r"CD \OBERON", "BUILD", "ANSWER", "RIFT ANSWER.MOD",
               "/21\rnlxi2\x1b:wq\rBUILD", "ANSWER", "TYPE ARITH.LST")
    assert "\n42\n" in out and "\n44\n" in out and "ADD RV0, T0, RV0" in out, out[-2000:]
    # A later installation must preserve the module just edited in Rift.
    source = Path(__file__).resolve().parents[1] / "oberon/ANSWER.MOD"
    subprocess.run(["node", Path(__file__).with_name("mkfat16.mjs"), "--work-disk",
                    "--update", "-o", disk, f"{source}:OBERON/ANSWER.MOD"], check=True)
    out = boot(r"CD \OBERON", "BUILDOB", r"COPY OBC.RXE \LOCAL.RXE", "BUILD", "ANSWER")
    assert file_bytes(disk.read_bytes(), b"LOCAL   RXE") == (build / "OBC.RXE").read_bytes()
    assert "Built OBC.RXE" in out and "\n44\n" in out, out[-1800:]

    valid = """MODULE Test;
IMPORT Console, Arith;
(* outer comment (* inner ; END *) continues *)
PROCEDURE Diff(n: INTEGER): INTEGER;
BEGIN RETURN n - Arith.Twice(n) + n * (n - 1) END Diff;
PROCEDURE Show(n: INTEGER);
BEGIN Console.Int(n); Console.Ln() END Show;
BEGIN
  Show(Diff(Arith.Twice(3))); Show(-32767-1); Show(0008)
END Test.
"""
    assemble = "REDAS TEST.ASM"
    link = r"LINK TEST.RPO \OBERON\ARITH.RPO \OBERON\CONSOLE.RPO"
    install("TEST.MOD", valid)
    out = boot("OBC TEST.MOD", assemble, link, "TEST")
    assert "\n24\n-32768\n8\n" in out, out[-1300:]
    asm, exe = output("ASM"), output("RXE")
    assert b"CALL OB_Arith_Twice_F1" in asm and exe

    # Parse errors must leave the last translated assembly in place.
    for bad, error in [
        (valid.replace("IMPORT Console, Arith", "IMPORT Console"), "module has not been imported"),
        (valid.replace("END Diff", "END Different"), "END name does not match"),
        (valid.replace("0008", "32768"), "integer literal exceeds 32767"),
        (valid.replace("): INTEGER;", "): ;"), "expected INTEGER"),
        (valid + "(*", "unterminated comment"),
    ]:
        install("TEST.MOD", bad)
        out = boot("OBC TEST.MOD")
        assert "TEST.MOD:" in out and error in out and "OBC wrote" not in out, out[-700:]
        assert output("ASM") == asm

    for old, new, unresolved in [
        ("Arith.Twice(n)", "Arith.Twice()", "OB_Arith_Twice_F0"),
        ("Show(0008)", "Arith.Twice(8)", "OB_Arith_Twice_P1"),
    ]:
        install("TEST.MOD", valid.replace(old, new))
        out = boot("OBC TEST.MOD", assemble, link)
        assert f"undefined symbol '{unresolved}'" in out, out[-800:]
        assert output("RXE") == exe

    # A private procedure is callable from its own module only.
    install("ARITH.MOD", "MODULE Arith; PROCEDURE Twice(n: INTEGER): INTEGER; "
                         "RETURN 2*n END Twice; END Arith.")
    install("TEST.MOD", valid)
    out = boot("OBC ARITH.MOD", "REDAS ARITH.ASM", "OBC TEST.MOD", assemble,
               r"LINK TEST.RPO ARITH.RPO \OBERON\CONSOLE.RPO", "TEST")
    assert "undefined symbol 'OB_Arith_Twice_F1'" in out and "\n24\n-32768\n8\n" in out, out[-1000:]
    assert output("RXE") == exe
    print("Guest Oberon bootstrap, Rift edit, separate builds, diagnostics and recovery verified.")
