"""Link the stock serial firmware at its guest addresses; embed it as RXE data."""
from pathlib import Path
import struct
import subprocess
import sys
import tempfile

monitor, rasm, rlink, output = map(Path, sys.argv[1:])
with tempfile.TemporaryDirectory() as tmp:
    src = Path(tmp) / 'monitor.asm'
    src.write_bytes((monitor / 'monitor.asm').read_bytes() + b'\n' +
                    (monitor / 'tty.asm').read_bytes())
    subprocess.run([rasm, 'assemble', src, '--bank-size', '64000', '--memory-offset',
                    '1032', '-o', 'monitor.obj'], cwd=tmp, check=True)
    subprocess.run([rlink, 'monitor.obj', '--bank-size', '64000', '-f', 'binary',
                    '-o', 'monitor.bin'], cwd=tmp, check=True)
    image = (Path(tmp) / 'monitor.bin').read_bytes()
bank_size, entry, count = struct.unpack_from('<HII', image, 5)
end = 15 + 8 * count
size, = struct.unpack_from('<I', image, end)
if (image[:5], bank_size, entry) != (b'RLINK', 64000, 0) or end + 4 + size > len(image):
    raise ValueError('unexpected monitor image')
with output.open('w') as asm:
    print('.data', file=asm)
    for label, data in [('ri_code', image[15:end]), ('ri_data', image[end+4:end+4+size])]:
        print(label + ':', file=asm)
        for pos in range(0, len(data), 32):
            print('    .byte ' + ','.join(map(str, data[pos:pos+32])), file=asm)
    print('ri_data_end: .byte 0', file=asm)
