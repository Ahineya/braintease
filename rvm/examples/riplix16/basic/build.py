"""Build the Ripple I AhiBasic interpreter and Lights Out audio cassettes."""
import argparse
import binascii
import json
import math
from pathlib import Path
import re
import struct
import subprocess
import tempfile
import wave

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[3]
SHARED = ROOT / "ripple-ii/basic"
ENTRY = 0x200
LAYOUT = dict(program_bank=2, max_lines=127, variables_bank=1, strings_bank=1,
              saved_bank=1, variables_base=0x4000, heap_start=0x6000,
              array_end=0xc000, temps=16, temp_base=0xc000, saved_base=0xd000,
              saved_slots=40)


def shared_source(name):
    lines = []
    skip = False
    for line in (SHARED / (name + ".ASM")).read_text().splitlines():
        code, _, annotation = line.partition(";")
        tag = annotation.strip()
        if tag == "dos-begin":
            skip = True
            continue
        if tag == "dos-end":
            skip = False
            continue
        if skip:
            continue
        if tag.startswith("layout: "):
            code = code.rsplit(",", 1)[0] + ", " + str(LAYOUT[tag.split()[1]])
        elif tag.startswith("layout-add: "):
            _, reg, base = tag.split()
            code = f"    ADDI {reg}, {reg}, {LAYOUT[base]}"
        if code.strip() == "basic_text_1:":
            lines.append(code)
            code = '    .asciiz "AhiBasic / Ripple I\\n"'
        # Guest RedAs .word consumes one 16-bit cell. The host assembler
        # represents its static data as octets, one per RVM data cell.
        if ".word" in code:
            values = code.partition(".word")[2].split(",")
            if not all(0 <= int(n.strip(), 0) <= 255 for n in values):
                raise ValueError(f"{name}: static initializer exceeds one octet: {code}")
            code = code.replace(".word", ".byte")
        lines.append(code)
    if skip:
        raise ValueError(f"{name}: unterminated DOS-only section")
    return "\n".join(lines)


def assemble(tools, directory):
    monitor = (HERE.parent / "monitor.asm").read_text()
    driver = monitor[monitor.index("\ntape_save:"):monitor.index("; End of the RIT1 cassette driver.")]
    # The ROM uses local register links in bank zero. Use the actual code
    # bank in our copy, and validate the expected destination before deposit.
    driver = driver.replace("JALR R0, R0,", "JALR R0, PCB,")
    driver = driver.replace("\ntape_validate:", "\ntape_validate:\n    JAL R0, 0, tape_guard\ntape_validate_range:")
    source = "\n".join([".data", "empty_string: .byte 0", ".code", "NOP\n" * ENTRY,
                        (HERE / "bootstrap.asm").read_text(), ".code", driver,
                        "runtime_begin:", (HERE / "cassette.asm").read_text(),
                        *(shared_source(n) for n in ("BASIC", "FLOW", "EVAL", "STRINGS", "MATH", "NUMBERS")),
                        ".data", "static_end:", ".code", "runtime_end:"])
    asm, obj, sysfile, symbols = [directory / n for n in ("basic.asm", "basic.pobj", "basic.sys", "map.json")]
    asm.write_text(source)
    subprocess.run([tools / "rasm", "assemble", asm, "--memory-offset", "0", "--bank-size", "64000", "-o", obj], check=True, stdout=subprocess.DEVNULL)
    subprocess.run([tools / "rlink", obj, "--bank-size", "64000", "--code-bank-base", "1", "--map", symbols, "-f", "sys", "-o", sysfile], check=True, stdout=subprocess.DEVNULL)
    data = sysfile.read_bytes()
    magic, _, bank, _, _, _, count, size = struct.unpack_from("<4s4H3I", data)
    addresses = json.loads(symbols.read_text())
    if magic != b"SYS1" or bank != 1 or addresses["code"]["cassette_entry"] != ENTRY:
        raise ValueError("BASIC entry changed")
    if not (0 < size < 0x17f8 and ENTRY < count < 63999 and len(data) == 24 + 8*count + size):
        raise ValueError(f"Image does not fit: {count} instructions, {size} static cells")
    code = b"".join(struct.pack("<4H", *row) for row in struct.iter_unpack("<Bx3H", data[24+8*ENTRY:24+8*count]))
    runtime = addresses["code"]["runtime_begin"]
    cut = 8 * (runtime - ENTRY)
    return (record(0, 1, ENTRY, code[:cut]), record(0, 1, runtime, code[cut:]),
            record(1, 1, 0, words(data[24+8*count:])))


def words(values):
    return b"".join(struct.pack("<H", v) for v in values)


def program(text):
    lines = []
    previous = -1
    for line in text.splitlines():
        match = re.fullmatch(r"(\d+) (.+)", line)
        if not match:
            raise ValueError(f"Expected a numbered BASIC line: {line}")
        number, content = int(match[1]), match[2].encode("ascii")
        if not previous < number <= 63999 or len(content) > 254 or not all(32 <= c <= 126 for c in content):
            raise ValueError(f"Invalid BASIC source line: {line}")
        previous = number
        lines.append(words((number, len(content))) + content + bytes(len(content) % 2))
    if len(lines) > LAYOUT["max_lines"]:
        raise ValueError("Too many BASIC lines")
    return words((0x4241, 0x0131, len(lines))) + b"".join(lines)


def checked(data):
    return data + words([binascii.crc_hqx(data, 0xffff)])


def record(space, bank, base, payload):
    count = len(payload) // (2 if space else 8)
    header = checked(b"RIT1" + words((space, bank, base, count)))
    return header + b"".join(checked(words((i//128,)) + payload[i:i+128]) for i in range(0, len(payload), 128))


def audio(path, *records):
    bits = [struct.pack("<147h", *(round(12000 * math.sin(2*math.pi*cycles*i/147)) for i in range(147))) for cycles in (4, 8)]
    octets = [bits[0] + b"".join(bits[(byte >> i) & 1] for i in range(8)) + bits[1] for byte in range(256)]
    with wave.open(str(path), "wb") as tape:
        tape.setparams((1, 2, 44100, 0, "NONE", ""))
        for wire in records:
            tape.writeframesraw(bits[1]*300)
            for offset in range(0, len(wire), 256):
                tape.writeframesraw(b"".join(octets[b] for b in wire[offset:offset+256]))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    parser.add_argument("--tools", type=Path, default=ROOT / "src/ripple-asm/target/release")
    parser.add_argument("--rit", choices=("AHIBASIC", "LOUT"),
                        help="write the specified cassette as raw RIT1 records for DOS")
    args = parser.parse_args()
    args.output.mkdir(exist_ok=True, parents=True)
    listing = record(1, 2, 0x8000, program((SHARED / "examples/LOUT.BAS").read_text()))
    if args.rit == "LOUT":
        (args.output / "LOUT.RIT").write_bytes(listing)
        return
    with tempfile.TemporaryDirectory() as temp:
        records = assemble(args.tools.resolve(), Path(temp))
    if args.rit == "AHIBASIC":
        (args.output / "AHIBASIC.RIT").write_bytes(b"".join(records))
        return
    audio(args.output / "AhiBasic.wav", *records)
    audio(args.output / "Lights Out.wav", listing)
    print("Wrote AhiBasic.wav and Lights Out.wav")


if __name__ == "__main__":
    main()
