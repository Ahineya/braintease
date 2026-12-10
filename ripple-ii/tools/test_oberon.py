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
    out = boot(r"CD \OBERON\COMPILER", "BUILDOB", r"COPY OBC.RXE \LOCAL.RXE", "CD ..", "BUILD", "ANSWER")
    assert file_bytes(disk.read_bytes(), b"LOCAL   RXE") == (build / "OBC.RXE").read_bytes()
    assert "Built OBC.RXE" in out and "\n44\n" in out, out[-1800:]
    # Now use that rebuilt compiler on its own Oberon module once more.
    out = boot(r"CD \OBERON\COMPILER", "BUILDOB", r"COPY OBC.RXE \AGAIN.RXE")
    assert "OBCHAR.ASM" in out and "Built OBC.RXE" in out, out[-1200:]
    assert file_bytes(disk.read_bytes(), b"AGAIN   RXE") == (build / "OBC.RXE").read_bytes()

    arrays = """MODULE Test; IMPORT Console;
PROCEDURE Sum(n: INTEGER): INTEGER;
VAR before: INTEGER; a, b: ARRAY 3 OF INTEGER; one: ARRAY 1 OF INTEGER;
    after: INTEGER;
BEGIN
  before := 9; after := 1; a[0] := 1; a[2] := 0; b[a[0]] := n;
  one[0] := 0;
  IF n > 0 THEN one[0] := Sum(n - 1) END;
  a[2] := b[a[0]] + one[0]
  RETURN a[2] + before - 9 + after - 1
END Sum;
BEGIN Console.Int(Sum(4)); Console.Ln() END Test.
"""
    def run_array(source, runner="TEST"):
        install("TEST.MOD", source)
        return boot("OBC TEST.MOD", "REDAS TEST.ASM", r"LINK TEST.RPO \OBERON\CONSOLE.RPO", runner)

    assert "\n10\n" in run_array(arrays)
    install("TRY.BAS", '10 EXEC "TEST",RC\n20 PRINT RC\n')
    for old, new in [("a[0] := 1", "a[0-1] := 1"), ("RETURN a[2]", "RETURN a[3]")]:
        out = run_array(arrays.replace(old, new), "TRY")
        assert "Oberon: array index out of bounds" in out and "\n 1 \n" in out, out[-900:]
    last_asm = output("ASM")
    for old, new, error in [
        ("ARRAY 1", "ARRAY 0", "positive integer literal"),
        ("ARRAY 3", "ARRAY 3000", "locals exceed 4096"),
        ("before := 9", "before[0] := 9", "cannot index an INTEGER"),
        ("a[0] := 1", "a := 1", "array needs an index"),
        ("a[0] := 1", "a[TRUE] := 1", "expected an INTEGER expression"),
    ]:
        install("TEST.MOD", arrays.replace(old, new))
        out = boot("OBC TEST.MOD")
        assert error in out and output("ASM") == last_asm, out[-700:]

    # Exercise the actual generated entry guard, including a large array frame,
    # and verify DOS can launch another program immediately after either trap.
    for locals_ in ("", "VAR room: ARRAY 4096 OF INTEGER;"):
        source = ("MODULE Test; PROCEDURE Dive(); "+locals_+
                  " BEGIN Dive() END Dive; BEGIN Dive() END Test.")
        out = run_array(source, "TRY")
        assert "Oberon: stack overflow" in out and "\n 1 \n" in out, out[-900:]
    install("TEST.MOD", "MODULE Test; BEGIN WHILE TRUE DO END END Test.")
    out = boot("OBC TEST.MOD", "REDAS TEST.ASM", "LINK TEST.RPO", "TEST", "x\x03HELLO")
    assert "Oberon: interrupted" in out and "Hello from RXE" in out, out[-900:]
    install("TEST.MOD", "MODULE Test; PROCEDURE Test(); END Test; END Test.")
    assert "name is reserved for this module" in boot("OBC TEST.MOD")

    from test_freight import check as check_freight
    out = boot(r"CD \GAMES\FREIGHT", "BLDSOKO")
    assert "Built SOKO.RXE" in out, out[-1200:]
    check_freight(vm, build, temp, disk)

    out = boot(r"CD \OBERON", "BLDWALK", "WALK", "wDsAq")
    initial = "#####\n#@..#\n#.#.#\n#...#\n#####\n"
    right = initial.replace("#@..#", "#.@.#")
    redraw = "\n\x1b[2K\x1b[5A"  # subprocess text mode normalizes the CR
    assert "Built WALK.RXE" in out and (
        initial + redraw + initial + "Wall!" + redraw + right
        + redraw + right + "Wall!" + redraw + initial
    ) in out and "C:\\OBERON> EXIT" in out, out[-2200:]

    # Recursive calls must not overwrite the caller's locals or value parameter.
    # Use every relation, short-circuited IF arms and a zero-trip WHILE.
    scoped = """MODULE Test; IMPORT Console;
PROCEDURE Sum(n: INTEGER): INTEGER;
VAR own, total: INTEGER; i: INTEGER;
BEGIN
  own := n; total := 0; i := 0;
  IF (n > 0) THEN n := n - 1; total := Sum(n) + own
  ELSIF n < 0 THEN total := -100
  ELSIF n = 0 THEN total := 0
  ELSE total := 999 END;
  WHILE i < 2 DO i := i + 1 END;
  WHILE FALSE DO total := 999 END;
  IF (i >= 2) THEN IF own <= (0-1) THEN total := total - 1 END END
  RETURN total
END Sum;
PROCEDURE Echo(n: INTEGER): INTEGER;
VAR own: INTEGER;
BEGIN own := n; n := n + 1;
  IF TRUE THEN IF n # own THEN own := n END END
  RETURN own
END Echo;
BEGIN Console.Int(Sum(4)); Console.Ln(); Console.Int(Sum(-1)); Console.Ln();
  Console.Int(Echo(41)); Console.Ln()
END Test.
"""
    install("TEST.MOD", scoped)
    out = boot("OBC TEST.MOD", "REDAS TEST.ASM", r"LINK TEST.RPO \OBERON\CONSOLE.RPO", "TEST")
    assert "\n10\n-101\n42\n" in out, out[-1300:]
    last_asm = output("ASM")
    for old, new, error in [
        ("own, total:", "own, n:", "duplicate declaration"),
        ("own, total:", "own, own:", "duplicate declaration"),
        ("own := n;", "typo := n;", "assignment needs a declared local or parameter"),
        ("own := n;", "own := n = 4;", "expected an INTEGER expression"),
        ("(n > 0) THEN", "n THEN", "expected a comparison or truth value"),
        ("(n > 0) THEN", "(n > 0) DO", "expected THEN"),
        ("i := i + 1 END;", "i := i + 1 ELSE", "expected END"),
    ]:
        install("TEST.MOD", scoped.replace(old, new, 1))
        out = boot("OBC TEST.MOD")
        assert error in out and output("ASM") == last_asm, out[-700:]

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
        (valid.replace("0008", '""'), "one printable ASCII character"),
        (valid.replace("0008", '"ab"'), "one printable ASCII character"),
        (valid + '"', "one printable ASCII character"),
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
