"""Boot the DOS application twice on disposable disks, also testing the real tape loader."""
import argparse
from binascii import crc_hqx
from pathlib import Path
import struct
import subprocess
import tempfile

HERE = Path(__file__).resolve().parents[1]
FIRST = HERE.parent / "rvm/examples/riplix16/first-42.wav"


def packet(payload):
    return payload + struct.pack('<H', crc_hqx(payload, 0xffff))


def data_record(words):
    data = struct.pack('<' + 'H'*len(words), *words)
    record = packet(b'RIT1' + struct.pack('<4H', 1, 2, 0x400, len(words)))
    for seq, pos in enumerate(range(0, len(data), 128)):
        record += packet(struct.pack('<H', seq) + data[pos:pos+128])
    return record


def interrupt_exercise(tmp, assembler):
    """An independently assembled IRQ handler and a counted timer loop."""
    import sys
    sys.path.insert(0, str(HERE.parent / "rvm/examples/riplix16/basic"))
    from build import record
    assembly = """
        LI T0,24
        STORE PCB,R0,T0
        INC T0
        LI T1,handler
        STORE T1,R0,T0
        LI S0,0
        LI S1,1
        LI S2,21
        LI S3,23
        LI T0,22
        STORE S1,R0,T0
        LI T2,65
        STORE T2,R0,R0
        STORE S1,R0,S2
        INC T2
        STORE T2,R0,R0
        LI S1,2
        STORE S1,R0,T0
        LI T1,100
        CSRW T1,3
        LI T1,5
wait:
        BNE S0,T1,wait
        BRK
handler:
        LI T3,1
        BNE S1,T3,timer
        LI T3,42
        STORE T3,R0,R0
        BEQ R0,R0,ack
timer:
        INC S0
ack:
        STORE S1,R0,S3
        IRET
    """
    source, obj, image = (tmp / name for name in ("irq.asm", "irq.pobj", "irq.sys"))
    source.write_text(".code\n" + "NOP\n" * 512 + assembly)
    subprocess.run([assembler / "rasm", "assemble", source, "--bank-size", "64000", "-o", obj],
                   stdout=subprocess.DEVNULL, check=True)
    subprocess.run([assembler / "rlink", obj, "--bank-size", "64000",
                    "--code-bank-base", "1", "-f", "sys", "-o", image],
                   stdout=subprocess.DEVNULL, check=True)
    raw = image.read_bytes()
    count = struct.unpack_from("<I", raw, 16)[0]
    cells = struct.iter_unpack("<Bx3H", raw[24 + 512*8:24 + count*8])
    tape = tmp / "IRQS.RIT"
    tape.write_bytes(record(0, 1, 512, b"".join(struct.pack("<4H", *cell) for cell in cells)))
    return tape


def check(vm, system, exe, jit, assembler):
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        disk = tmp / 'test.img'
        irq = interrupt_exercise(tmp, assembler)
        media = tmp / 'LONG.RIT'
        record = data_record(list(range(300)))
        # More than one DOS sector; second record has a damaged header CRC.
        media.write_bytes(record + record[:12] + bytes([record[12]^1, record[13]]) + record[14:])
        guest_disk=tmp / 'RIPPLE1.DSK'
        guest_disk.write_bytes(bytes(524288))
        subprocess.run(['node', HERE/'tools/mkfat16.mjs', '-o', disk, guest_disk,
                        *(system/n for n in ['IO.SYS','KERNEL.SYS','COMMAND.COM']),
                        f'{exe}:APPS/CONSOLE/RIPPLE1.RXE', f'{media}:TAPES/LONG.RIT', f'{irq}:TAPES/IRQS.RIT',
                        *(f'{system/name}:TAPES/{name}' for name in ('AHIBASIC.RIT','LOUT.RIT'))],
                       check=True, stdout=subprocess.DEVNULL)
        # Write at byte 0x50006, commit through the guest block port, and
        # inspect the actual image file after DOS shuts down.
        disk_check = ['I 1:200', 'W E F 11', 'W E 10 5', 'W 12 10 0 F',
                      'W A F F 1', 'W E 10 3', 'W 12 10 0 F', 'W A F F 1',
                      'W E 10 CAFE', 'W 12 10 0 F', 'W A F F 1',
                      'W E 10 4', 'W 12 10 0 F', 'W 19', 'G 1:200', 'Q']
        commands = [
            r'PATH \APPS\CONSOLE', 'RIPPLE1 MISSING.RIT', 'RIPPLE1 /?',
            'TAPE GET FIRST42.RIT', 'RIPPLE1 FIRST42.RIT', 'G 0:4', 'I 1:200', 'G',
            'REGS', 'G 0:4', 'Q', 'CD TAPES', 'RIPPLE1 LONG.RIT', 'G 0:4', 'D 2:52B',
            'G 0:4', 'I 1:0', '\x1b[17~D 2:52B', 'Q', 'RIPPLE1', 'D 2:52B', 'G 0:4',
            # Deposit a native loop, stop from a hardware timer, patch it through
            # the real monitor, then single-step an ordinary and a trapped STORE.
            'I 1:100', 'W E F 0', 'W 13 0 1 101', 'W 12 F 0 0', 'W 14 0 4 3',
            'G 1:100', ('\x03' if jit else '\x1b[15~') + 'D 3:10F', 'W 29', 'I 1:101', 'W A F F 1', 'S', 'REGS', 'S', 'C',
            # Disallowed physical memory cannot escape the guest. DOS can start
            # another cold machine after both a fault and an ordinary Q.
            'I 1:180', 'W E F 34', 'W 11 7 F 0', 'G 1:180', 'RIPPLE1',
            'I 1:200', 'W E F FA00', 'W 14 0 2 F', 'G 1:200',
            'RIPPLE1 IRQS.RIT', 'G 0:4', 'G 1:200', 'REGS', 'Q',
            'RIPPLE1 AHIBASIC.RIT LOUT.RIT /REC CHECK.RIT', 'G 0:4','G 1:200',
            'LOAD','LIST','NEW','10 PRINT 6*7','SAVE','10 PRINT 6*7+1','SAVE','BYE','Q',
            'RIPPLE1 /REC CHECK.RIT','RIPPLE1 AHIBASIC.RIT CHECK.RIT','G 0:4',
            'G 1:200','LOAD','LIST','RUN','LOAD','RUN','BYE','Q','DIR','RIPPLE1',*disk_check,'EXIT']
        proc = subprocess.run([vm,system/'bios.bin','--disk',disk,'--headless','--guest-ctrl-c',
                               '--recorder','--tape',FIRST,'--bank-size','64000','--memory','4096000',
                               '--code-memory','512000','--net','off','--audio','off','--timeout','230',
                               '--input','\n'.join(commands)+'\n',*(['--jit'] if jit else [])],
                              stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,timeout=240)
        expected = ['File or directory not found','Usage: RIPPLE1','Saved FIRST42.RIT','Tape OK.',
                    'BRK. S or C', 'RV0=002A', 'Tape error 000E.', 'Mounted LONG.RIT','Tape OK.',
                    'D 2:052B  012B','Tape error 0011.', 'Warm RESET.', 'D 2:052B  012B',
                    'D 2:052B  0000','Tape error 000B.', 'STOP. S steps', 'I 1:0101  0013',
                    'STEP. Next instruction', 'I 1:0102  0012', 'T0=002A', '*',
                    'STEP. Next instruction', 'I 1:0103  0014', 'Returned to monitor.',
                    'unmapped address', 'guest instruction address is out of range', 'A*B', 'BRK.',
                    'S0=0005', 'Mounted AHIBASIC.RIT', 'Tape OK.', 'AhiBasic / Ripple I',
                    '10 REM LIGHTS OUT BY AHINEYA', 'Saved CHECK.RIT','Destination already exists',
                    'Mounted CHECK.RIT','AhiBasic / Ripple I','LIST\n10 PRINT 6*7','RUN\n 42 ', 'RUN\n 43 ',
                    'Returned to monitor.', 'Goodbye.']
        pos = 0
        for snippet in expected:
            index = proc.stdout.find(snippet,pos)
            if index < 0:
                raise AssertionError(f'Missing {snippet!r}\n{proc.stdout[-4800:]}')
            pos = index + len(snippet)
        from fat_image import file_bytes
        contents = file_bytes(disk.read_bytes(), b'RIPPLE1 DSK')
        assert contents is not None and contents[0x50006:0x50008] == bytes.fromhex('fe ca')
        assert proc.returncode == 0, proc.stdout[-500:]
        print(('JIT' if jit else 'Interpreter') + ': monitor, debug controls, IRQ, timer, AhiBasic, cassette save and reload passed.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('vm',type=Path)
    parser.add_argument('system',type=Path)
    parser.add_argument('exe',type=Path)
    parser.add_argument('--assembler', type=Path, default=HERE.parent/'src/ripple-asm/target/release')
    parser.add_argument('--jit',action='store_true')
    args = parser.parse_args()
    check(args.vm.resolve(),args.system.resolve(),args.exe.resolve(),args.jit,args.assembler.resolve())
