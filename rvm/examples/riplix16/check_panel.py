"""Regression checks through the published Ripple I book interface."""
import argparse
import json
from pathlib import Path
import subprocess
import tempfile

ADDITION = """10 1000000000 ⏎
0 1110 ⏎ 0 111 ⏎ 0 10101 ⏎ ⏎
0 1 ⏎ 0 101 ⏎ 0 111 ⏎ 0 111 ⏎
0 11001 ⏎ ⏎ ⏎ ⏎
10 1000000000 ⏎ 1110 ⏎"""
ANSWER = "1101 11 ⏎ 10 100000101 ⏎"


def check(binary, disk):
    base = [binary, "--disk", disk]
    def lamps(keys="", *args):
        return json.loads(subprocess.check_output([*base, "--press", keys, *args]))
    initial = dict(bank=1, offset=0, cell=0, contents=66, code=True, data=False,
                   entry=False, run=False, stopped=False, what=False)
    assert lamps() == initial
    for keys, changed in [
        ("0 1110 ⏎", dict(cell=1, contents=0)), ("0 101",dict(entry=True, contents=5)),
        ("10 1000000000 ⏎", dict(offset=512)),
        ("1101 11 ⏎", dict(bank=3,code=False,data=True,cell=None,contents=0)),
        ("10 1111100111111111 ⏎", dict(offset=63999, contents=20)),
        (ADDITION, dict(offset=514, stopped=True, contents=25)),
        (ADDITION+" "+ANSWER, dict(bank=3,offset=261,cell=None,contents=42,code=False,data=True,stopped=True)),
        ("0 ⏎ 10 ⏎ 1110 ⏎ 1 RESET",dict(contents=0)),
        ("1 TERMINAL PANEL",{}),
    ]:
        assert lamps(keys) == initial | changed, keys
    for keys in ("1", "11", "110", "111", "1100 111", "0 "+"1"*17,
                 "0 100000000", "1111", "11100", "11110", "10 1111101000000000"):
        assert lamps(keys+" ⏎") == initial | dict(what=True), keys
    assert lamps("STEP") == initial | dict(what=True)
    assert lamps("0 ⏎ 10 ⏎ 1110 ⏎ 1")["what"]
    end = "1101 11 ⏎ 10 1111100111111111 ⏎"
    assert lamps(end+" 0 101 ⏎")["contents"] == 5
    assert lamps(end+" ⏎")["what"]
    assert lamps("1101 0 ⏎ 1110 ⏎")["what"]
    # ADDI RV0,RV0,1; JAL R0,1,0. Seven instructions stop at the jump.
    spin="0 1010 ⏎ 0 101 ⏎ 0 101 ⏎ 0 1 ⏎ 0 10011 ⏎ ⏎ 0 1 ⏎ ⏎ 10 ⏎ 1110 ⏎"
    assert lamps(spin,"--stop-after","7") == initial|dict(offset=1,stopped=True,contents=19)
    assert lamps(spin+" STEP","--stop-after","7") == initial|dict(stopped=True,contents=10)
    assert lamps(spin+" STEP","--stop-after","5001") == initial|dict(stopped=True,contents=10)
    dark = dict.fromkeys(initial,False) | dict(bank=0,offset=0,cell=None,contents=0)
    assert lamps("TERMINAL 1 ⏎ RESET") == dark
    for console in ([], ["--text40"]):
        with subprocess.Popen([*base,*console,"--serve"], stdin=-1,stdout=-1,text=True) as p:
            def send(**request):
                p.stdin.write(json.dumps(request)+"\n");p.stdin.flush()
                result=json.loads(p.stdout.readline())
                assert not result.get("error") and not result.get("fault"),result
                return result
            send(press="10 1000000000 ⏎ 01")
            state=send(press="TERMINAL")
            assert state["lamps"]==dark
            if not console: assert "[I 1:0200]" in state["output"]
            send(tty="D 2:123\rW 2A\rD 2:123\rW DE")
            assert send(press="PANEL")["lamps"] == initial|dict(code=False,data=True,bank=2,offset=0x123,cell=None,contents=42)
            send(press="TERMINAL")
            state=send(tty="I 1:0\rW 19\rW E 5 34\rW 14 0 4 3\rG 0\r",advance=8)
            assert send(press="PANEL")["lamps"]["stopped"]
            assert send(press="STEP")["lamps"]["offset"]==2
            assert send(press=ANSWER)["lamps"]["contents"]==0x34
            assert send(press="1111 ⏎",advance=8)["lamps"]==initial|dict(contents=25)
            p.stdin.close()
    # A panel write moves past the auto-incrementing disk port without reading it.
    # Select block 0, word 0; write 002A; commit. Read it from a new native VM.
    lamps("1101 0 ⏎ 10 10001 ⏎ 0 ⏎ 0 ⏎ 0 101010 ⏎ 0 100 ⏎")
    assert lamps("1101 0 ⏎ 10 10011 ⏎")["contents"] == 42

    # Flush a guest TEXT40 cell and immediately BRK. The painted page must
    # survive the return to the serial monitor in the same presentation interval.
    sheet = ("I 1:200\rW E F 6\rW E 10 2\rW 12 10 0 F\r"
             "W E F 8\rW E 10 3\rW 12 10 0 F\r"
             "W E F 20\rW E 10 1A41\rW 12 10 0 F\r"
             "W E F 9\rW 12 F 0 F\rW 19\rI 1:200\r")
    requests = [{"press":"TERMINAL"},{"tty":sheet},{"press":"PANEL"},{"press":"1110 Enter","advance":100}]
    output = subprocess.check_output([*base,"--serve"], text=True,
        input="".join(json.dumps(r)+"\n" for r in requests))
    last = json.loads(output.splitlines()[-1])
    assert last["lamps"]["stopped"] and last["mode"] == 2
    assert last["text40"] == [0x1A41] + [0]*999
    # Paint red in a one-pixel RGB565 buffer and flip it, then BRK immediately.
    sheet = ("I 1:200\rW E F 10\rW E 10 101\rW 12 10 0 F\r"
             "W E F 6\rW E 10 3\rW 12 10 0 F\r"
             "W E F 21\rW E 10 F800\rW 12 10 0 F\r"
             "W E F 9\rW 12 F 0 F\rW 19\rI 1:200\r")
    requests[1] = {"tty":sheet}
    output = subprocess.check_output([*base,"--serve"], text=True,
        input="".join(json.dumps(r)+"\n" for r in requests))
    last = json.loads(output.splitlines()[-1])
    assert last["mode"] == 3 and last["frame"] == dict(width=1,height=1,pixels=[0xF800])
    print("Disk survived relaunch; TEXT40 and RGB565 frames survived BRK.")
    print("Ripple I power-on, book examples, 42, HALT/reset, bounds, counted STOP, STEP, RET and both console handoffs passed.")


if __name__ == "__main__":
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary",type=Path)
    args=parser.parse_args()
    with tempfile.TemporaryDirectory() as tmp:
        check(args.binary.resolve(),Path(tmp)/"visitor.disk")
