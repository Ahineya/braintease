"""Boot the fork on disposable disks and check archives independently of guest FAT code."""
import binascii
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile
import wave

from fat_image import file_bytes

HERE = Path(__file__).resolve().parents[1]
REFERENCE = HERE.parent / "rvm/examples/riplix16/first-42.wav"
FIRST = bytes.fromhex("5249543100000100000203001a7c00000e00070015000000"
                      "0100050007000700190000000000000094ed")


def packet(data):
    return data + struct.pack("<H", binascii.crc_hqx(data, 0xffff))


def recording(path, records):
    # Use the original tape's one and zero tones to generate independent records.
    with wave.open(str(REFERENCE), "rb") as source:
        pcm = source.readframes(source.getnframes())
        params = source.getparams()
    bit_size = 147 * 2
    leader = pcm[:300 * bit_size]
    tones = [pcm[300 * bit_size:301 * bit_size], pcm[:bit_size]]
    with wave.open(str(path), "wb") as out:
        out.setparams(params)
        for record in records:
            out.writeframesraw(leader)
            for byte in record:
                bits = [0, *[(byte >> i) & 1 for i in range(8)], 1]
                out.writeframesraw(b"".join(tones[b] for b in bits))


def check(vm, build, temp):
    disk = temp / "work.img"
    def install():
        subprocess.run(["make", "-s", "-C", HERE, "disk", f"DISK={disk}", f"BUILD={build}"], check=True)

    def boot(commands, tape=None):
        cmd = [vm, build / "bios.bin", "--disk", disk, "--jit", "--headless", "--net", "off",
               "--recorder", "--bank-size", "64000", "--code-memory", "512000", "--memory", "4096000",
               "--timeout", "70", "--input", commands + "EXIT\n"]
        if tape:
            cmd += ["--tape", tape]
        run = subprocess.run(cmd, check=True, capture_output=True, text=True, timeout=80)
        assert "Goodbye." in run.stdout
        return run.stdout

    install()
    original = disk.read_bytes()
    text = boot("TAPE GET README.TXT\nTAPE GET FIRST42.RIT\nTAPE GET PASTEND.RIT\n", REFERENCE)
    assert "File already exists" in text and "Saved FIRST42.RIT" in text and "End of tape" in text
    saved = disk.read_bytes()
    assert file_bytes(saved, b"FIRST42 RIT") == FIRST
    assert file_bytes(saved, b"README  TXT") == file_bytes(original, b"README  TXT")
    assert file_bytes(saved, b"PASTEND RIT") is None
    # Simulate a disk from the previous OS release, then run the real update.
    previous = temp / "README.TXT"
    previous.write_bytes(b"Earlier system release")
    subprocess.run(["node", HERE / "tools/mkfat16.mjs", "--update", "-o", disk, previous], check=True)
    install()
    assert file_bytes(disk.read_bytes(), b"README  TXT") == (HERE / "README.TXT").read_bytes()
    text = boot("DIR\nTAPE GET EMPTY.RIT\nFORTH\n21 21 + .\nBYE\nHELLO\n")
    assert re.search(r"FIRST42\s+RIT\s+42", text) and "Recorder is empty" in text
    assert "42  ok" in text and "Hello from RXE" in text
    assert file_bytes(disk.read_bytes(), b"FIRST42 RIT") == FIRST

    text = boot("HE\x1b[A\x1b[BLLO>X.TXT\nHELO\x1b[DL\n\x1b[A\nDIR BASIC/??RT.BAS>LIST.TXT\n"
                "TYPE X.TXT\nHELLO >\nDIR nowhere/*.BAS\n")
    assert text.count("Hello from RXE") == 3 and "Expected one file after >" in text, text[-1000:]
    assert "Invalid directory" in text and "Bad command" not in text
    image = disk.read_bytes()
    assert file_bytes(image, b"X       TXT") == b"Hello from RXE\n"
    listing = file_bytes(image, b"LIST    TXT")
    assert b"SORT     BAS" in listing and b"BUILD" not in listing and b"1 file(s)" in listing
    # The child creates a file while its stdout is redirected and redirects a nested EXEC.
    text = boot('BASIC\n10 PRINT "outer":COPY "X.TXT","CHILD.TXT"\n'
                '20 EXEC "HELLO>INNER.TXT":PRINT "done"\nSAVE NEST.BAS\nBYE\n'
                'NEST > X.TXT\nTYPE X.TXT\n')
    image = disk.read_bytes()
    assert file_bytes(image, b"X       TXT") == b"outer\ndone\n", text[-800:]
    for name in (b"CHILD   TXT", b"INNER   TXT"):
        assert file_bytes(image, name) == b"Hello from RXE\n"

    from test_basic import check as check_basic
    check_basic(vm, build, temp, disk)

    from test_oberon import check as check_oberon
    check_oberon(vm, build, temp, disk)

    from test_devtools import check as check_devtools
    check_devtools(vm, build, temp, disk)

    from test_nc import check as check_nc
    nc_disk = temp / "commander.img"
    nc_disk.write_bytes(disk.read_bytes())
    check_nc(vm, build, temp, nc_disk)

    from test_apps import check as check_apps
    check_apps(vm, build, temp, disk)

    # Exercise a file spanning clusters, even when the free chain is fragmented.
    # A four-MiB FAT16 fixture uses 512-byte clusters instead of the default 2048.
    js = """
    import fs from 'node:fs';
    import {fat16Image} from './tools/mkfat16.mjs';
    const [disk, build] = process.argv.slice(1);
    const files = ['IO.SYS', 'KERNEL.SYS', 'COMMAND.COM'].map(name => ({
      name, data: fs.readFileSync(build + '/' + name)
    }));
    const image = fat16Image(files, {totalSectors: 8192, sectorsPerCluster: 1});
    const fat = 512, bytes = image.readUInt16LE(22) * 512;
    let endMarker = fat + 2 * bytes;
    while (image[endMarker]) endMarker += 32;
    image.write('PHANTOM TXT', endMarker + 32, 'ascii');
    let free = 2;
    while (image.readUInt16LE(fat + 2 * free)) ++free;
    for (const base of [fat, fat + bytes]) image.writeUInt16LE(0xfff7, base + 2 * (free+1));
    fs.writeFileSync(disk, image);
    """
    subprocess.run(["node", "--input-type=module", "-e", js, disk, build], cwd=HERE, check=True)
    payload = bytes(range(256)) * 2
    record = packet(b"RIT1" + struct.pack("<4H", 1, 2, 0x200, len(payload)//2))
    for i in range(0, len(payload), 128):
        record += packet(struct.pack("<H", i//128) + payload[i:i+128])
    bad = bytearray(FIRST)
    bad[-1] ^= 1
    tape = temp / "three records.wav"
    recording(tape, [bad, record, FIRST])
    text = boot("TAPE GET BAD.RIT\nTAPE GET BANK.RIT\nTAPE GET AGAIN.RIT\nDIR\n", tape)
    assert "Tape checksum error" in text and "Saved BANK.RIT" in text and "Saved AGAIN.RIT" in text
    image = disk.read_bytes()
    assert file_bytes(image, b"PHANTOM TXT") is None and "PHANTOM" not in text
    assert file_bytes(image, b"BAD     RIT") is None
    assert file_bytes(image, b"BANK    RIT") == record
    assert file_bytes(image, b"AGAIN   RIT") == FIRST
    print("Boot, RXE return, persistent disk and cassette archives verified.")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="ripple-ii-test-") as temp:
        check(Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve(), Path(temp))
