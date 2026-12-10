"""Boot the real shell and NC. Inspect disk bytes separately from guest output."""
from pathlib import Path
import json
import re
import struct
import subprocess

from test_boot import file_bytes

HERE = Path(__file__).resolve().parents[1]


def check(vm, build, temp, disk):
    report = temp / "nc-report.json"
    base = [vm, build / "bios.bin", "--disk", disk, "--headless", "--jit", "--net", "off",
            "--audio", "off", "--bank-size", "64000", "--memory", "4096000",
            "--code-memory", "512000", "--timeout", "60", "--report", report]

    def boot(keys):
        p = subprocess.run([*base, "--input", keys + "EXIT\n"], capture_output=True,
                           text=True, check=True, timeout=75)
        assert p.stdout.endswith("Goodbye.\n\n") or p.stdout.rstrip().endswith("Goodbye."), p.stdout[-600:]
        return p.stdout

    def contents(name):
        return file_bytes(disk.read_bytes(), name)

    subprocess.run(["node", HERE / "tools/mkfat16.mjs", "--update", "-o", disk,
                    build / "FSCHECK.RXE"], check=True)
    assert "Arguments passed" in boot('FSCHECK "Mixed Case" "" C:\\\n')
    assert "unmatched quote" in boot('FSCHECK "unterminated\n')
    assert "File API passed" in boot("FSCHECK\n")
    assert contents(b"PROBE   BIN") == bytes(range(256)) * 4

    # Both terminal encodings of F4, an overlay return, then a fresh DOS boot.
    # Work on a subdirectory copy: NC's selected path and the DOS cwd can differ.
    sample = (HERE / "samples/ADD42.ASM").read_bytes()
    assert contents(b"ADD42   ASM") == sample
    boot("MD DEMOS\nCOPY ADD42.ASM DEMOS\n")
    out = boot("NC\n\t\x1b[F\r\x1b[B\x1bOS" +
               "\x1bOP " + "/21\r" + "lxi2\x1b" + "\x1bOQ" + ":q\r" + "q")
    assert "Rift   /   Keys" in out and "Saved" in out
    for color, token in ((81, "LI"), (183, "T0"), (222, "21"), (215, "start"), (109, "; Add")):
        assert f"\x1b[38;5;{color}m{token}" in out, token
    assert "> ADD42.ASM" in out.rsplit("Ripple II  /  Commander", 1)[1]
    out = boot('CD DEMOS\nRIFT "ADD42.ASM"\nqTYPE ADD42.ASM\n')
    expected = sample.replace(b"T0, 21", b"T0, 22", 1)
    assert expected.decode() in out and contents(b"ADD42   ASM") == sample
    out = boot("CD DEMOS\nNC\n\t\x1b[B\x1b[14~i; discard\x1b:q!\rq")
    assert "Rift   " in out
    assert expected.decode() in boot("TYPE DEMOS/ADD42.ASM\n")

    # Exercise grouped undo/redo and saving a new file from DOS.
    out = boot("RIFT\niOne line\x1bu\x12\x1bOQNOTE.ASM\rq")
    assert "Saved" in out and contents(b"NOTE    ASM") == b"One line"
    out = boot("RIFT ADD42.ASM\ni; keep\r\x1b:wq\r")
    assert contents(b"ADD42   ASM") == b"; keep\n" + sample
    subprocess.run(["make", "-s", "-C", HERE, "disk", f"BUILD={build}", f"DISK={disk}"], check=True)
    assert contents(b"ADD42   ASM") == b"; keep\n" + sample
    for name in ("NC","RIFT"):
        image = (build / (name + ".RXE")).read_bytes()
        instructions, data = struct.unpack_from("<II", image, 12)
        assert instructions <= 3 * 64000 and data <= 64000, name

    original = contents(b"README  TXT")
    out = boot("MD ONE\nMD TWO\nCOPY README.TXT ONE\nCOPY ROS.INI TWO/README.TXT\n"
               "MOVE ONE/README.TXT TWO\nN\nMOVE ONE/README.TXT TWO\nY\n"
               "REN TWO/README.TXT NOTE.TXT\nMOVE TWO ONE\nMOVE ONE ONE/TWO/NEST\n"
               "CD ONE/TWO\nRD ..\nCOPY NOTE.TXT C:\\COPIED.TXT\nCD \\\n"
               "RD ONE/TWO\nDEL ONE/TWO/NOTE.TXT\nRD ONE/TWO\nRD ONE\n"
               "COPY README.TXT README.TXT\nMD C:BAD..NAM\n")
    for phrase in ("Cancelled", "Access denied", "Directory is not empty", "are the same", "Invalid drive or 8.3 path"):
        assert phrase in out, phrase
    assert contents(b"COPIED  TXT") == original

    # Cross a directory cluster boundary and reuse a deleted slot.
    n = 66
    out = boot("MD MANY\n" + "".join(f"COPY ROS.INI MANY/F{i}.INI\n" for i in range(n)) +
               "DEL MANY/F9.INI\nREN MANY/F65.INI F99.INI\nCOPY MANY/F99.INI LAST.INI\n")
    assert out.count("Done\n") == n + 4
    assert contents(b"LAST    INI") == contents(b"ROS     INI")

    # Launch the exact file in the opposite panel, then restore both selections.
    out = boot("NC\n" + "\x1b[B"*3 + "\njjj\x1b[15~\n\t\n  \x1b\x1b[21~")
    assert json.loads(report.read_text())["tick"] == 3
    assert contents(b"CUBE    RXE") == (build / "CUBE.RXE").read_bytes()
    last = out.rsplit("Ripple II  /  Commander", 1)[1]
    assert "C:\\APPS\\TEXT40" in last and "> C:\\" in last and last.count("> CUBE.RXE") == 2

    # Keep every function key on the bar and its letter under the command name.
    screen = re.sub(r"\x1b\[[0-9;]*m", "", last)
    labels, letters = re.search(r"\x1b\[23;1H([^\x1b]+)\x1b\[24;1H([^\x1b]+)", screen).groups()
    assert len(labels) < 80 and letters.split() == list("VECMNDQ")
    for key, name, letter in zip((3, 4, 5, 6, 7, 8, 10),
                                 ("View", "Edit", "Copy", "Move/Rename", "Mkdir", "Delete", "Quit"), "VECMNDQ"):
        assert f"F{key} {name}" in labels and letters[labels.index(name)] == letter

    # Drive the full-screen modals. Right panel starts in the shell's cwd.
    out = boot("CD MANY\nNC\n\t\x1b[18~MYDIR\n\x1b[17~NEWDIR\n"
               "\x1b[19~n\x1b[19~yqMD NEWDIR\nRD NEWDIR\n")
    assert "> C:\\MANY" in out and "Cancelled" in out and "Delete NEWDIR" in out and "MD NEWDIR\nDone" in out

    # Read a file with F3 and quit the viewer before quitting NC.
    out = boot("NC\n\tjjj\x1bORqq")
    assert "Welcome to Ripple II rOS!" in out and "Previous page" in out

    # Exhaust all but one free cluster on this disposable copy. Replacing
    # an existing file must leave the old entry and both FATs intact on failure.
    image = bytearray(disk.read_bytes())
    bps, spc, reserved, fats = struct.unpack_from("<HBHB", image, 11)
    sectors = struct.unpack_from("<H", image, 22)[0]
    root_entries = struct.unpack_from("<H", image, 17)[0]
    start = reserved * bps
    data = (reserved + fats*sectors + (root_entries * 32 + bps-1)//bps) * bps
    limit = (len(image) - data)//(spc*bps) + 2
    free = [c for c in range(2, limit) if struct.unpack_from("<H", image, start+c*2)[0] == 0]
    for c in free[1:]:
        for index in range(fats):
            struct.pack_into("<H", image, start + index*sectors*bps + c*2, 0xfff7)
    disk.write_bytes(image)
    out = boot("COPY CUBE.RXE COPIED.TXT\nY\n")
    assert "Disk or directory full" in out and contents(b"COPIED  TXT") == original
    # Leave zero free clusters and attempt to save over the editable sample.
    for index in range(fats):
        struct.pack_into("<H", image, start + index*sectors*bps + free[0]*2, 0xfff7)
    disk.write_bytes(image)
    before = contents(b"ADD42   ASM")
    out = boot("RIFT ADD42.ASM\niX\x1b:w\r:q!\r")
    assert "Disk or directory full" in out and contents(b"ADD42   ASM") == before
    print("Rift F4, assembly colors, save/reopen, undo/redo and disk-full recovery verified.")
    print("NC copy, launch, resume, viewer, file operations and disk-full recovery verified.")
