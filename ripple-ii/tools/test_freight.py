"""Observe the playable board through guest RGB565 pixels and the sound device."""
import json
import struct
import subprocess
import wave


def check(vm, build, temp, disk):
    raw = temp / "freight.raw"
    report = temp / "freight.json"
    base = [vm, build / "bios.bin", "--disk", disk, "--jit", "--headless",
            "--net", "off", "--audio", "off", "--bank-size", "64000",
            "--code-memory", "512000", "--memory", "4096000", "--timeout", "55",
            "--report", report]

    def run(keys, *flags):
        return subprocess.run([*base, "--input", "CD \\OBERON\nSOKO\n" + keys, *flags],
                              text=True, capture_output=True, check=True, timeout=65)

    def frame(keys, number=None, *extra):
        run(keys, "--raw-frame", raw, "--capture-frame", str(number or len(keys) + 1), *extra)
        info = json.loads(report.read_text())
        assert (info["width"], info["height"]) == (192, 128)
        return raw.read_bytes()

    def tile(pixels, cell):
        x, y = 6 + cell % 8 * 16, 19 + cell // 8 * 16
        pos = (y * 192 + x) * 2
        return b"".join(pixels[i:i + 32] for i in range(pos, pos + 16 * 384, 384))

    first = frame("")
    floor, wall, pad, box, player = (tile(first, i) for i in (9, 0, 11, 19, 26))
    assert len({floor, wall, pad, box, player}) == 5
    # Press Right in the graphical window, independently of the DOS input path.
    script = temp / "freight-keys.json"
    script.write_text(json.dumps([{"tick": 1, "key": 79, "down": True}]))
    right = frame("", 2, "--input-script", script)
    assert tile(right, 26) == floor and tile(right, 27) == player
    assert frame("\x1b[C", 2) == right
    assert frame("dwsddr") == first
    assert tile(frame("aa"), 25) == player
    pushed = frame("dw")
    delivered = tile(pushed, 11)
    assert delivered not in {floor, wall, pad, box, player} and tile(pushed, 19) == player
    assert frame("dww") == pushed                        # crate against wall
    assert frame("wdwds") == frame("wdwd")              # crate against crate
    won = frame("dwsdd")
    assert tile(won, 11) == tile(won, 30) == delivered and tile(won, 29) == player
    assert frame("dwsdda") == won                       # solved bay waits for reset or exit

    audio = temp / "freight.wav"
    guest = run("dwsdd" + "." * 10 + "qEXIT\n", "--audio-wav", audio)
    assert "Goodbye." in guest.stdout, guest.stdout[-700:]
    with wave.open(str(audio)) as wav:
        assert wav.getsampwidth() == 2
        samples = [s[0] for s in struct.iter_unpack("<h", wav.readframes(wav.getnframes()))]
    assert any(v > 500 for v in samples) and any(v < -500 for v in samples)
    print("Ripple Freight verified: RGB565 tiles, both inputs, blocked pushes, delivery, restart, PCM and DOS return.")
