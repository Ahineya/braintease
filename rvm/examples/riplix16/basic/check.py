"""Cold-boot both cassette masters and a visitor recording on real Ripple I."""
import argparse
from pathlib import Path
import sys
import tempfile
import wave

from build import HERE, SHARED, audio, program, record
sys.path.insert(0, str(HERE.parent))
from test_cassette import blank, machine, tape, tty


def expect(guest, initial, marker):
    text = initial["output"]
    for _ in range(5000):
        if marker in text:
            return text
        response = guest(advance=100_000, tape_samples=44100)
        text += response["output"]
    raise AssertionError(f"Timed out waiting for {marker!r}: {text[-400:]}")


def mount(guest, path, writing=False):
    tape(guest, "mount", path=str(path), read_only=not writing)
    tape(guest, "record" if writing else "play")


def boot(guest, masters):
    guest(press="TERMINAL")
    mount(guest, masters / "AhiBasic.wav")
    tape(guest, "fast")
    expect(guest, tty(guest, "G 0:4"), "Tape OK.")
    expect(guest, tty(guest, "G 1:0200"), "AhiBasic / Ripple I\nREADY\n")


def play(guest):
    text = expect(guest, tty(guest, "RUN"), "\n? ")
    assert "\nINPUT 1-9:" in text, text
    for key in ("3", "5", "6"):
        expect(guest, tty(guest, key), "\n? ")
    assert "LIGHTS OUT!!!\nYOU WON" in expect(guest, tty(guest, "7"), "READY")


def check(binary, masters, tmp):
    saved = tmp / "Visitor.wav"
    blank(saved)
    listing = (SHARED / "examples/LOUT.BAS").read_text().strip()
    with machine(binary) as guest:
        boot(guest, masters)
        def command(line):
            return expect(guest, tty(guest, line), "READY\n")
        assert "\n 42 \n" in command("PRINT 20.5+21.5")
        assert "?Numeric overflow" in command("PRINT 100*400")
        assert "\nipp 2 ! 65 \n" in command('DIM S$(2,3):S$(2,1)="Ri":S$(0,2)=S$(2,1)+"pple":PRINT MID$(S$(0,2),2,3);LEN(S$(2,1));CHR$(33);ASC("A")')
        tty(guest, "10 GOTO 10")
        tty(guest, "RUN")
        assert "?Break in line 10" in expect(guest, guest(tty="x\x03", advance=100000), "READY")
        command("NEW")
        assert "?Requires Ripple II DOS" in command("FILES")
        sort = tmp / "Sort.wav"
        audio(sort, record(1, 2, 0x8000, program((SHARED / "examples/SORT.BAS").read_text())))
        mount(guest, sort)
        command("LOAD")
        assert "\n 1 \n 3 \n 4 \n 5 \n 6 \n 7 \n" in command("RUN")
        mount(guest, masters / "Lights Out.wav")
        command("LOAD")
        assert listing in command("LIST")
        play(guest)
        mount(guest, saved, writing=True)
        command("SAVE")
        assert tape(guest, "stop")["tape"]["position"] > 0
        mount(guest, masters / "AhiBasic.wav")
        assert "?Tape error" in command("LOAD")
        assert listing in command("LIST")
        # A valid transfer containing truncated BASIC source must be atomic too.
        bad = tmp / "Bad source.wav"
        audio(bad, record(1, 2, 0x8000, program("0 PRINT 1\n2 PRINT 2")[:-2]))
        mount(guest, bad)
        assert "?Invalid BASIC cassette" in command("LOAD")
        assert listing in command("LIST")
        # A truncated waveform fails after good blocks have reached staging.
        short = tmp / "Short.wav"
        with wave.open(str(saved), "rb") as src, wave.open(str(short), "wb") as dst:
            dst.setparams(src.getparams())
            dst.writeframes(src.readframes(src.getnframes() * 3 // 4))
        mount(guest, short)
        assert "?Tape error" in command("LOAD")
        assert listing in command("LIST")
        mount(guest, saved, writing=True)
        tape(guest, "end")
        tape(guest, "record")
        command("NEW")
        tty(guest, '20 PRINT "APPENDED"')
        command("SAVE")
        expect(guest, tty(guest, "BYE"), "Returned to monitor.")
    with machine(binary) as fresh:
        boot(fresh, masters)
        assert "10 REM" not in expect(fresh, tty(fresh, "LIST"), "READY")
        mount(fresh, saved)
        expect(fresh, tty(fresh, "LOAD"), "READY")
        assert listing in expect(fresh, tty(fresh, "LIST"), "READY")
        play(fresh)
        expect(fresh, tty(fresh, "LOAD"), "READY")
        assert "\nAPPENDED\n" in expect(fresh, tty(fresh, "RUN"), "READY")
        expect(fresh, tty(fresh, "BYE"), "Returned to monitor.")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("masters", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        check(args.binary.resolve(), args.masters.resolve(), Path(tmp))
    print("Passed cassette cold boots, language checks, sort, Lights Out, visitor SAVE/LOAD, failure recovery and BYE.")
