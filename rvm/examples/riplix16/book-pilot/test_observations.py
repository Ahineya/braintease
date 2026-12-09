"""Exercise the monitor checker with small programs whose exact outputs are known."""
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
CHECKER = HERE.parent / "book_monitor.py"
RASM = Path(os.environ.get("RIPPLE_ROOT", HERE.parents[3])) / "src/ripple-asm/target/release/rasm"


class ObservationTests(unittest.TestCase):
    def setUp(self):
        self.work = tempfile.TemporaryDirectory()
        self.addCleanup(self.work.cleanup)
        self.directory = Path(self.work.name)

    def run_listing(self, source, *options, input_bytes="", error=None):
        asm, obj, job = (self.directory / name for name in ("case.asm", "case.pobj", "case.json"))
        asm.write_text(".code\n" + source)
        subprocess.run([RASM, "assemble", asm, "--bank-size", "64000", "-o", obj],
                       check=True, stdout=subprocess.DEVNULL)
        code = [[1, 0x200 + index, instr["opcode"], instr["word1"], instr["word2"], instr["word3"]]
                for index, instr in enumerate(json.loads(obj.read_text())["instructions"])]
        job.write_text(json.dumps({"code": code, "input": input_bytes}))
        result = subprocess.run([CHECKER, job, *options], cwd=self.directory, capture_output=True, text=True)
        if error:
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(error, result.stderr)
        else:
            self.assertEqual(result.returncode, 0, result.stderr)
        return result.stdout

    def test_exact_stop_then_step(self):
        source = "LI T0, 1\nINC T0\nINC T0\nBRK\n"
        out = self.run_listing(source, "--stop-after", "2", "--then", "REGS", "--then", "S",
                               "--then", "REGS", input_bytes="unused")
        self.assertIn("STOP.", out)
        before, after = out.split("STEP. Next instruction.")
        self.assertIn("PC=0202", before)
        self.assertIn("T0=0002", before)
        self.assertIn("PC=0203", after)
        self.assertIn("T0=0003", after)
        out = self.run_listing(source, "--stop-after", "0", "--then", "REGS")
        self.assertIn("PC=0200", out)
        self.run_listing(source, "--stop-after", "4", error="finished before the requested panel STOP")

    def test_text_captures_the_last_flush(self):
        source = """
LI T0, 6
LI T1, 2
STORE T1, R0, T0
LI T0, 8
LI T1, 3
STORE T1, R0, T0
LI T0, 32
LI T1, 0x1A41
STORE T1, R0, T0
LI T2, 9
STORE T2, R0, T2
INC T1
STORE T1, R0, T0
STORE T2, R0, T2
INC T1
STORE T1, R0, T0
BRK
"""
        self.run_listing(source, "--text40", "page.json", "--then", "REGS")
        cells = json.loads((self.directory / "page.json").read_text())["cells"]
        self.assertEqual(cells, [0x1A42] + [0] * 999)
        self.run_listing(source, "--text40", "page.txt")
        self.assertEqual((self.directory / "page.txt").read_bytes(),
                         b"B" + b" " * 39 + b"\n" + (b" " * 40 + b"\n") * 24)
        self.run_listing("BRK\n", "--text40", "missing.txt", error="did not flush")

    def test_first_and_last_rgb_presentations(self):
        # Two 1x1 legacy buffers. Paint and flip twice, then edit without flipping.
        source = """
LI T0, 16
LI T1, 0x0101
STORE T1, R0, T0
LI T0, 6
LI T1, 3
STORE T1, R0, T0
LI T0, 33
LI T1, 0xF800
STORE T1, R0, T0
LI T2, 9
STORE T2, R0, T2
LI T1, 0x07E0
STORE T1, R0, T0
STORE T2, R0, T2
LI T1, 0x001F
STORE T1, R0, T0
BRK
"""
        self.run_listing(source, "--frame", "first.rgb565", "--last-frame", "last.rgb565")
        self.assertEqual((self.directory / "first.rgb565").read_bytes(), b"\x00\xf8")
        self.assertEqual((self.directory / "last.rgb565").read_bytes(), b"\xe0\x07")
        self.run_listing("BRK\n", "--last-frame", "missing.png", error="did not present")


if __name__ == "__main__":
    unittest.main()
