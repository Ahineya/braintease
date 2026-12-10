"""Exercise the disk parser, controls, RGB565 tiles and PCM on a real guest."""
import json
import struct
import subprocess
import wave
from pathlib import Path

from fat_image import file_bytes


def check(vm, build, temp, disk):
    raw = temp / "freight.raw"
    report = temp / "freight.json"
    base = [vm, build / "bios.bin", "--disk", disk, "--jit", "--headless",
            "--net", "off", "--audio", "off", "--bank-size", "64000",
            "--code-memory", "512000", "--memory", "4096000", "--timeout", "90",
            "--report", report]

    def run(command, keys, *flags):
        return subprocess.run([*base, "--input", "CD \\GAMES\\FREIGHT\n" + command + "\n" + keys, *flags],
                              text=True, capture_output=True, check=True, timeout=100)

    def frame(keys="", number=None, *extra, command="SOKO BAY01.SOK"):
        raw.unlink(missing_ok=True)
        result = run(command, keys, "--raw-frame", raw, "--capture-frame", str(number or len(keys) + 1), *extra)
        info = json.loads(report.read_text())
        assert info["stop_reason"] == "captured_frame", result.stdout[-700:]
        assert (info["width"], info["height"]) == (240, 208)
        return raw.read_bytes()

    def tile(pixels, x, y, width=8, height=6):
        x = 6 + (10-width)*8 + x*16
        y = 29 + (10-height)*8 + y*16
        start = (y*240 + x)*2
        return b"".join(pixels[i:i+32] for i in range(start, start+16*480, 480))

    first = frame()
    floor, wall, pad, box, player = (tile(first, x, y) for x, y in ((1,1), (0,0), (3,1), (3,2), (2,3)))
    assert len({floor, wall, pad, box, player}) == 5
    script = temp / "freight-keys.json"
    script.write_text(json.dumps([{"tick": 1, "key": 79, "down": True}]))
    right = frame("", 2, "--input-script", script)
    assert tile(right, 2, 3) == floor and tile(right, 3, 3) == player
    assert frame("\x1b[C", 2) == right
    assert frame("dwsddr") == first
    assert tile(frame("aa"), 1, 3) == player
    pushed = frame("dw")
    delivered = tile(pushed, 3, 1)
    assert delivered not in {floor, wall, pad, box, player}
    assert tile(pushed, 3, 2) == player
    assert frame("dww") == pushed
    assert frame("wdwds") == frame("wdwd")
    won = frame("dwsdd")
    assert tile(won, 3, 1) == tile(won, 6, 3) == delivered
    assert frame("dwsdda") == won
    assert frame("dnp") == right  # Neither boundary key resets the only room.

    audio = temp / "freight.wav"
    guest = run("SOKO BAY01.SOK", "dwsdd" + "." * 10 + "qEXIT\n", "--audio-wav", audio)
    assert "Goodbye." in guest.stdout, guest.stdout[-700:]
    with wave.open(str(audio)) as wav:
        assert wav.getsampwidth() == 2
        samples = [s[0] for s in struct.iter_unpack("<h", wav.readframes(wav.getnframes()))]
    assert any(v > 500 for v in samples) and any(v < -500 for v in samples)

    copy = run(r"COPY LJH.SOK \ORIGINAL.SOK", "EXIT\n")
    assert "Goodbye." in copy.stdout
    source = Path(__file__).resolve().parents[2] / "ports/fuzix/upstream/Applications/games/ljh.sok"
    assert file_bytes(disk.read_bytes(), b"ORIGINALSOK") == source.read_bytes()
    claire = frame(command="SOKO")
    assert tile(claire, 2, 1, 7, 7) == player
    assert tile(claire, 2, 2, 7, 7) == delivered
    alice = frame(command="SOKO LJH.SOK 2")
    assert alice != claire and frame("n", command="SOKO") == alice
    assert frame("np", command="SOKO") == claire
    last = frame(command="SOKO LJH.SOK 107")
    assert frame("n"*106, command="SOKO") == last

    def install(data):
        path = temp / "CUSTOM.SOK"
        path.write_bytes(data)
        subprocess.run(["node", Path(__file__).with_name("mkfat16.mjs"), "--update", "-o", disk,
                        f"{path}:GAMES/FREIGHT/CUSTOM.SOK"], check=True, capture_output=True)

    # CR and LF straddle the guest's 512-byte refill; the last row ends at EOF.
    header = b"x"*511 + b"\r\n; Test\r"
    install(header + b"@$.")
    original = frame(command="SOKO CUSTOM.SOK")
    assert tile(original, 0, 0, 3, 1) == player
    assert frame("a", command="SOKO CUSTOM.SOK") == original
    assert tile(frame("d", command="SOKO CUSTOM.SOK"), 2, 0, 3, 1) == delivered
    install(b"; Edited\n *\n+$.\n$ ")
    edited = frame(command="SOKO CUSTOM.SOK")
    assert edited != original and tile(edited, 1, 0, 3, 3) == delivered
    for data, error in [(b"; Bad\n@$!\n", "unknown map character"),
                        (b"; Big\n###########\n", "maximum room size"),
                        (b"; Two\n@@$.\n", "one player"), (b"; Empty\n@$\n", "matching crates"),
                        (b";\n# Title #\n", "no named levels")]:
        install(data)
        out = run("SOKO CUSTOM.SOK", "EXIT\n").stdout
        assert error in out and "Goodbye." in out, out[-600:]
    for command, error in [("SOKO MISS.SOK", "cannot open"), ("SOKO LJH.SOK 108", "outside collection"),
                           ("SOKO LJH.SOK 0", "outside collection"), ("SOKO LJH.SOK 2x", "outside collection")]:
        out = run(command, "EXIT\n").stdout
        assert error in out and "Goodbye." in out, out[-600:]
    print("Ripple Freight verified: original 107 puzzles, disk edits, text errors, controls, RGB565 and PCM.")
