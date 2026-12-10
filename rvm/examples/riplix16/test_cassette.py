"""Exercise both Ripple I consoles and independently read the resulting WAV."""
import argparse
import binascii
from contextlib import contextmanager
import json
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tempfile
import wave

@contextmanager
def machine(binary, *options):
    p = subprocess.Popen([binary, "--serve", *options], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    def exchange(**payload):
        p.stdin.write(json.dumps(payload) + "\n")
        p.stdin.flush()
        r = json.loads(p.stdout.readline())
        assert "error" not in r and not r.get("fault"), r
        return r
    try:
        yield exchange
    finally:
        p.stdin.close()
        p.wait(timeout=5)
        assert p.returncode == 0

def tape(req, op, **kw):
    return req(tape=dict(op=op, **kw))

def tty(req, text):
    return req(tty=text + "\r", advance=64000)

def finish(req):
    audible = []
    for _ in range(1000):
        r = req(advance=64000, tape_samples=1470)
        audible.extend(r.get("tape_pcm", []))
        if not r["running"]:
            return r, audible
    raise AssertionError("Tape routine did not return")

def panel(req, text):
    return req(press=text.replace("E", "Enter"), advance=64000)

def inspect(req, offset):
    output = tty(req, f"D 3:{offset:X}")["output"]
    match = re.search(rf"D 3:{offset:04X}\s+([0-9A-F]{{4}})", output)
    assert match, output
    return int(match.group(1), 16)

def call(req, entry, result=0, done=3):
    started = tty(req, f"G 0:{entry:X}")
    state, audio = finish(req)
    report = started["output"] + state["output"]
    expected = f"Tape error {result:04X}." if result else "Tape OK."
    assert expected in report and "Returned to monitor." in report, report
    got = (inspect(req, 0x84), inspect(req, 0x85))
    assert got == (result, done), (entry, got, state)
    return state["tape"]["position"], audio

def blank(path):
    with wave.open(str(path), "wb") as w:
        w.setparams((1, 2, 44100, 0, "NONE", ""))
        w.writeframes(b"")

def pcm(path):
    with wave.open(str(path), "rb") as w:
        assert w.getparams()[:3] == (1, 2, 44100)
        return w.readframes(w.getnframes())

def wav(path, data):
    with wave.open(str(path), "wb") as w:
        w.setparams((1, 2, 44100, 0, "NONE", ""))
        w.writeframes(data)

def independent(wave_bytes):
    # Count sign transitions, independently of RVM's matched-filter modem.
    bits = []
    for start in range(0, len(wave_bytes), 294):
        row = struct.unpack_from("<147h", wave_bytes, start)
        crossings = sum(a < 0 <= b for a, b in zip(row, row[1:]))
        bits.append({3: 0, 7: 1}[crossings])
    assert bits[:300] == [1] * 300
    bits = bits[300:]
    wire = bytearray()
    for i in range(0, len(bits), 10):
        b = bits[i:i + 10]
        assert len(b) == 10 and b[0] == 0 and b[9] == 1
        wire.append(sum(v << j for j, v in enumerate(b[1:9])))
    for msg in (wire[:14], wire[14:]):
        assert binascii.crc_hqx(msg[:-2], 0xffff) == int.from_bytes(msg[-2:], "little")
    return wire

def work(binary, root, golden):
    first = root / "My first 42.wav"
    blank(first)
    with machine(binary) as guest:
        for s in ("10 1000000000 E", "0 1110 E 0 111 E 0 10101 E E",
                  "0 1 E 0 101 E 0 111 E 0 111 E", "0 11001 E E E E",
                  "10 1000000000 E 1110 E", "1101 11 E 10 100000101 E"):
            r = panel(guest, s)
        assert r["lamps"]["contents"] == 42
        panel(guest, "10 10000000 E 0 0 E 0 1 E 0 1000000000 E 0 11 E")
        tape(guest, "mount", path=str(first))
        tape(guest, "record")
        tape(guest, "listen")
        panel(guest, "1100 0 E 10 11 E 1110 E")
        recorded, audio = finish(guest)
        pos = recorded["tape"]["position"]
        assert panel(guest, "1101 11 E 10 10000100 E")["lamps"]["contents"] == 0
        assert panel(guest, "E")["lamps"]["contents"] == 3
        expected = pcm(first)
        assert len(expected) == pos * 2 and any(audio)
        wire = independent(expected)
        assert wire[:12] == b"RIT1" + struct.pack("<4H", 0, 1, 512, 3)
        assert wire[14:-2] == struct.pack("<13H", 0, 14, 7, 21, 0, 1, 5, 7, 7, 25, 0, 0, 0)
        ref = root / "fresh shelf"
        ref.mkdir()
        copied = ref / "Another name.wav"
        shutil.copyfile(first, copied)
        if golden:
            shutil.copyfile(first, golden)
        else:
            assert pcm(Path(__file__).with_name("first-42.wav")) == expected
        tape(guest, "end")
        tape(guest, "record")
        tape(guest, "fast")
        guest(press="TERMINAL")
        returned = tty(guest, "G 1:F9FF")["output"]
        assert "Returned to monitor." in returned and "Tape " not in returned
        tty(guest, "I 1:0200")
        tty(guest, "W E 7 14")
        end, audio = call(guest, 3)
        assert end == 2 * pos and not audio
    with machine(binary) as guest:
        assert panel(guest, "10 1000000000 E")["lamps"]["contents"] == 66
        tape(guest, "mount", path=str(copied), read_only=True)
        tape(guest, "play")
        panel(guest, "1100 0 E 10 100 E 1110 E")
        finish(guest)
        r = panel(guest, "1100 1 E 10 1000000000 E 1110 E 1101 11 E 10 100000101 E")
        assert r["lamps"]["contents"] == 42, r
        guest(press="TERMINAL")
        call(guest, 3, 13, 0)
        tape(guest, "eject")
        call(guest, 4, 11, 0)
        tape(guest, "mount", path=str(first))
        call(guest, 4, 12, 0)
        tape(guest, "play")
        tape(guest, "fast")
        for value in (42, 40):
            call(guest, 4)
            tty(guest, "G 1:200")
            assert inspect(guest, 0x105) == value
        call(guest, 4, 14, 0)
        tape(guest, "rewind")
        tape(guest, "record")
        for cmd in ("D 3:80", "W 1", "W 2", "W 200", "W 41", "D 2:200", "W ABCD"):
            tty(guest, cmd)
        call(guest, 3, 0, 65)
        tape(guest, "rewind")
        tape(guest, "play")
        tty(guest, "D 2:200")
        tty(guest, "W 0")
        call(guest, 4, 0, 65)
        assert "ABCD" in tty(guest, "D 2:200")["output"]
        tape(guest, "eject")
        # Remove the second block and change its first destination to a sentinel.
        block1_end = (300 + (14 + 2 + 128 + 2) * 10) * 147 * 2
        damaged = root / "short.wav"
        wav(damaged, pcm(first)[:block1_end + 2940])
        tape(guest, "mount", path=str(damaged))
        tape(guest, "play")
        tty(guest, "D 2:240")
        tty(guest, "W CAFE")
        call(guest, 4, 14, 64)
        assert "CAFE" in tty(guest, "D 2:240")["output"]
        tape(guest, "eject")
        # Complement one payload bit by borrowing a valid tone of opposite value.
        altered = bytearray(expected)
        bit = (300 + 16 * 10 + 1) * 294
        altered[bit:bit + 294] = altered[:294]  # opcode 0E, low bit was zero
        wav(damaged, altered)
        tape(guest, "mount", path=str(damaged))
        tape(guest, "play")
        tty(guest, "I 1:200")
        tty(guest, "W 42")
        call(guest, 4, 17, 0)
        assert "0042" in tty(guest, "I 1:200")["output"]
        tape(guest, "rewind")
        tape(guest, "record")
        tty(guest, "D 3:80")
        tty(guest, "W 0")
        tty(guest, "W 1")
        tty(guest, "W F9FF")
        tty(guest, "W 1")
        call(guest, 3, 18, 0)
        tape(guest, "rewind")
        tape(guest, "record")
        tty(guest, "D 3:82")
        tty(guest, "W 200")
        tty(guest, "G 0:3")
        guest(advance=64000, tape_samples=1470)
        assert not guest(press="RESET")["tape"]["motor"]
        assert guest()["tape"]["name"] == "short"
        tape(guest, "rewind")
        tape(guest, "record")
        tty(guest, "G 0:3")
        guest(advance=64000, tape_samples=1470)
        assert not guest(press="STOP")["tape"]["motor"]
        tty(guest, "C")
        finish(guest)
        assert inspect(guest, 0x84) == 12
        tape(guest, "eject")
        damaged_header = bytearray(expected)
        # Change bank 1 to bank 0 and replace the header CRC, proving that a
        # correctly framed, checksummed record still cannot overwrite firmware.
        def replace_octet(data, offset, value):
            zero = expected[300 * 294:301 * 294]
            one = expected[:294]
            at = (300 + offset * 10 + 1) * 294
            for bit in range(8):
                data[at + 294 * bit:at + 294 * (bit + 1)] = one if value & (1 << bit) else zero
        header = bytearray(wire[:12])
        header[6] = 0
        replace_octet(damaged_header, 6, 0)
        crc = binascii.crc_hqx(header, 0xffff)
        replace_octet(damaged_header, 12, crc & 255)
        replace_octet(damaged_header, 13, crc >> 8)
        wav(damaged, damaged_header)
        tape(guest, "mount", path=str(damaged))
        tape(guest, "play")
        call(guest, 4, 18, 0)
    # The alternative monitor image shares both vectors and the full register save area.
    with machine(binary, "--text40") as guest:
        tape(guest, "mount", path=str(copied))
        tape(guest, "play")
        tape(guest, "fast")
        panel(guest, "1100 0 E 10 100 E 1110 E")
        finish(guest)
        r = panel(guest, "1100 1 E 10 1000000000 E 1110 E 1101 11 E 10 100000101 E")
        assert r["lamps"]["contents"] == 42
    print("Panel and terminal, copied WAV, 42/40 append, audible and fast, data/code separation, CRC, truncation, range, protection, transport, reset passed.")

if __name__ == "__main__":
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("binary", type=Path)
    ap.add_argument("--write-golden", type=Path)
    args = ap.parse_args()
    with tempfile.TemporaryDirectory() as temp:
        work(args.binary.resolve(), Path(temp), args.write_golden)
