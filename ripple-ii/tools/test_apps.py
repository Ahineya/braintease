"""Exercise the collection through COMMAND.COM on a disposable copy of the work disk."""
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

from catalog import entries, EXAMPLES, FOLDERS

CONSOLE = {
    "HELLO": ("", "Hello from RXE"),
    "SIERP": ("", "* * * * * * * *"),
    "ASCII": ("*\n", "ASCII value of * = 42"),
    "FLOAT": ("1.5 2.5\n", "Product = 3.75"),
    "FIZZBUZZ": ("", "13\n14\nFizzBuzz\n16"),
    "ARRAY": ("", "8888 9999 10101010"),
    "ECHO": ("Abq", "Abq\nGoodbye!"),
    "LINEECHO": ("Hello!\nquit\n", "Hello!\nquit\nGoodbye!"),
    "TTYECHO": ("Abq", "Abq"),
    "FIVEKEYS": ("abcde", "Got character:\ne\nDone!"),
    "BF": ("++++++[>+++++++<-]>.\n", "\n*\n"),
    "CALC": ("21\n21\n+\n.\nq\n", ".42\n"),
    "FORTH": (": Twice DuP + ;\n21 tWiCe .\nbye\n", "42  ok"),
}


def check(vm, build, temp, master):
    rows = entries()
    names = [row["DOS"] for row in rows]
    assert len(set(names)) == len(names) and all(re.fullmatch(r"[A-Z0-9]{1,8}", n) for n in names)
    examples = {p.relative_to(EXAMPLES).with_suffix("").as_posix()
                for p in EXAMPLES.rglob("*.c") if p.parent.name != "rOS"}
    assert examples <= {row["Source"] for row in rows}
    disk = temp / "visitor.img"
    shutil.copyfile(master, disk)
    report = temp / "report.json"
    base = [vm, build / "bios.bin", "--disk", disk, "--jit", "--headless",
            "--net", "off", "--audio", "off", "--recorder", "--bank-size", "64000",
            "--code-memory", "512000", "--memory", "4096000", "--timeout", "45", "--report", report]

    def boot(commands, missing=0):
        guest = subprocess.run([*base, "--input", commands + "EXIT\n"],
                               text=True, capture_output=True, timeout=55)
        assert guest.returncode == 0 and "Goodbye." in guest.stdout, (commands, guest.stdout[-900:], guest.stderr[-500:])
        assert guest.stdout.count("Bad command or file name") == missing, (commands, guest.stdout[-900:])
        return guest.stdout

    assert "Ripple II application collection" in boot("APPS\nq")
    listing = boot("TYPE APPS.TXT\n" + "".join(f"DIR \\APPS\\{folder}\n" for folder in FOLDERS.values()))
    for name in names:
        assert re.search(rf"^{name}\s+RXE\s+[1-9]", listing, re.M), name
        assert re.search(rf"^  {name}\s+\S", listing, re.M), name
    for name, (keys, expected) in CONSOLE.items():
        output = boot(name + "\n" + keys)
        assert expected in output, (name, output[-800:])

    # Edit the loop inside an existing pair of brackets using the DOS line editor.
    edited = "++++++++[]\x1b[D->++++++++<\x1b[C>+."
    assert "\nA\n" in boot("BF\n" + edited + "\n")
    assert "^C" in boot("BF\n+[]\n\x03")
    assert "^C" in boot("BF\n,.\n\x03")
    assert "\nZ\n" in boot("BF\n,.\nZ")

    # Two snapshots written in different sessions. Recover the latest after a cold boot.
    assert "saved to FORTH000.DIC" in boot("FORTHDSK\n: ANSWER 21 21 + ;\nSTORE\nBYE\n")
    assert "saved to FORTH001.DIC" in boot("FORTHDSK\nLOAD\n: DOUBLE DUP + ;\nSTORE\nBYE\n")
    out = boot("FORTHDSK\nload\nAnswer double .\nbye\n")
    assert "loaded from FORTH001.DIC" in out and "84  ok" in out, out[-800:]

    def capture(name, number, *extra):
        pixels = temp / "pixels.raw"
        subprocess.run([*base, "--input", name + "\n", "--raw-frame", pixels,
                        "--capture-frame", str(number), *extra],
                       check=True, capture_output=True, timeout=55)
        raw = pixels.read_bytes()
        frame = json.loads(report.read_text())
        assert len(raw) == frame["width"] * frame["height"] * 2, name
        return list(zip(raw[::2], raw[1::2]))

    for row in rows:
        name, group = row["DOS"], row["Group"]
        if group not in {"TEXT40", "RGB565"}:
            continue
        # The first two frames run normally; escape from the third and use DOS again.
        boot(name + "\n  \x1b")
        result = json.loads(report.read_text())
        assert result["tick"] == 3, (name, result)
        if group == "RGB565":
            assert result["frame"] == 3, (name, result)
            pixels = capture(name, 1 if name == "GRADIENT" else 2)
            assert len(set(pixels)) > 1, name
            if name == "SQUARE":
                # USB HID usage 79 is Right. The guest draws its red square one cell over.
                keys = temp / "right.json"
                keys.write_text(json.dumps([{"tick": 1, "key": 79, "down": True}]))
                moved = capture(name, 2, "--input-script", keys)
                assert moved.index((0, 248)) == pixels.index((0, 248)) + 1

    # Same DOS name in two folders. Test search order, explicit paths, .COM,
    # the working directory, and a hand-edited configuration across an update.
    here = Path(__file__).resolve().parents[1]
    installer = ["node", here / "tools/mkfat16.mjs", "--update", "-o", disk]
    subprocess.run([*installer, f"{build}/HELLO.RXE:APPS/CONSOLE/PICK.RXE",
                    f"{build}/FIZZBUZZ.RXE:APPS/LANG/PICK.RXE",
                    f"{build}/HELLO.RXE:APPS/LANG/ALT.COM"], check=True)
    order = r"\APPS\LANG;\APPS\CONSOLE"
    output = boot("CD C:\\APPS\\NETWORK\nPATH " + order + "\nPICK\n")
    assert "FizzBuzz" in output and "Hello from RXE" not in output
    output = boot("CD apps/console\nPATH " + order + "\nPICK\n")
    assert "C:\\APPS\\CONSOLE> PICK" in output and "Hello from RXE" in output
    output = boot("CD APPS/NETWORK\n.\\HELLO\n..\\CONSOLE\\hello\n"
                  "C:\\APPS\\LANG\\ALT.COM\nPATH ;\nHELLO\nPATH ..\\LANG\nALT\n", missing=2)
    assert output.count("Hello from RXE") == 3
    config = temp / "ROS.INI"
    config.write_bytes(b"; visitor settings\r\n[Shell]\r\nPath = \"\\APPS\\LANG\"\r\n")
    subprocess.run([*installer, config], check=True)
    subprocess.run(["make", "-s", "-C", here, "disk", f"DISK={disk}", f"BUILD={build}"], check=True)
    output = boot("PATH\nPICK\nHELLO\n", missing=1)
    assert "PATH=\\APPS\\LANG\n" in output and "FizzBuzz" in output
    config.write_text("[shell]\npath=\\APPS\\LANG\nmalformed\n")
    subprocess.run([*installer, config], check=True)
    output = boot("PATH\nHELLO\n\\APPS\\CONSOLE\\HELLO\n", missing=1)
    assert "Invalid ROS.INI at line 3" in output and "PATH=\n" in output and "Hello from RXE" in output

    print(f"{len(names)} DOS programs cataloged. Console output, saved Forth words, graphics frames and return to DOS verified.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ripple-apps-") as directory:
        check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(directory), Path(sys.argv[3]))
