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


def check(vm, system, exe, jit):
    with tempfile.TemporaryDirectory() as folder:
        tmp = Path(folder)
        disk = tmp / 'test.img'
        media = tmp / 'LONG.RIT'
        record = data_record(list(range(300)))
        # More than one DOS sector; second record has a damaged header CRC.
        media.write_bytes(record + record[:12] + bytes([record[12]^1, record[13]]) + record[14:])
        subprocess.run(['node', HERE/'tools/mkfat16.mjs', '-o', disk,
                        *(system/n for n in ['IO.SYS','KERNEL.SYS','COMMAND.COM']),
                        f'{exe}:APPS/CONSOLE/RIPPLE1.RXE', f'{media}:TAPES/LONG.RIT'],
                       check=True, stdout=subprocess.DEVNULL)
        commands = [
            r'PATH \APPS\CONSOLE', 'RIPPLE1 MISSING.RIT', 'RIPPLE1 A B',
            'TAPE GET FIRST42.RIT', 'RIPPLE1 FIRST42.RIT', 'G 0:4', 'I 1:200', 'G',
            'REGS', 'G 0:4', 'Q', 'CD TAPES', 'RIPPLE1 LONG.RIT', 'G 0:4', 'D 2:52B',
            'G 0:4', 'I 1:0', '\x1b[17~D 2:52B', 'Q', 'RIPPLE1', 'D 2:52B', 'G 0:4',
            # Deposit a native loop, stop from a hardware timer, patch it through
            # the real monitor, then single-step an ordinary and a trapped STORE.
            'I 1:100', 'W E F 0', 'W 13 0 1 101', 'W 12 F 0 0', 'W 14 0 4 3',
            'G 1:100', ('\x03' if jit else '\x1b[15~') + 'D 3:10F', 'W 29', 'I 1:101', 'W A F F 1', 'S', 'REGS', 'S', 'C',
            # Disallowed physical memory cannot escape the guest. DOS can start
            # another cold machine after both a fault and an ordinary Q.
            'I 1:180', 'W E F 34', 'W 11 7 F 0', 'G 1:180', 'RIPPLE1', 'Q', 'DIR', 'EXIT']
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
                    'unmapped address', 'RIPPLE I  /  RESIDENT MONITOR', 'Goodbye.']
        pos = 0
        for snippet in expected:
            index = proc.stdout.find(snippet,pos)
            if index < 0:
                raise AssertionError(f'Missing {snippet!r}\n{proc.stdout[-4800:]}')
            pos = index + len(snippet)
        assert proc.returncode == 0, proc.stdout[-500:]
        print(('JIT' if jit else 'Interpreter') + ': monitor, cassette, STOP/STEP/continue and DOS return passed.')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('vm',type=Path)
    parser.add_argument('system',type=Path)
    parser.add_argument('exe',type=Path)
    parser.add_argument('--jit',action='store_true')
    args = parser.parse_args()
    check(args.vm.resolve(),args.system.resolve(),args.exe.resolve(),args.jit)
