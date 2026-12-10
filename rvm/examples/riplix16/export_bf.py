"""Export a linked Ripple I monitor or Ripple II BIOS for the hosted Brainfuck CPU."""
import argparse
import json
import struct
import subprocess
import tempfile
from pathlib import Path


def export(binary, rlink, output, ripple_ii=False):
    code_banks, ram_banks = (8, 64) if ripple_ii else (2, 4)
    image = binary.read_bytes()
    if len(image) < 15 or image[:5] != b'RLINK':
        raise ValueError('Expected RLINK image')
    bank_size, entry, count = struct.unpack_from('<HII', image, 5)
    if bank_size != 64000 or entry != 0 or not 0 < count <= code_banks * bank_size:
        raise ValueError('Expected 64000-cell banks and reset entry zero')
    end = 15 + 8 * count
    if end + 4 > len(image):
        raise ValueError('Truncated RLINK instruction section')
    size, = struct.unpack_from('<I', image, end)
    data = image[end + 4:end + 4 + size]
    if len(data) != size or 1032 + size > bank_size:
        raise ValueError('Invalid bank-zero data section')
    if not ripple_ii and data[:4] != b'R16\x01':
        raise ValueError('Expected Ripple I panel ABI at D0:0408')
    # Feed the existing BF exporter resolved code. RLINK relocations are final.
    fields = ('opcode', 'word0', 'word1', 'word2', 'word3')
    words = struct.iter_unpack('<BBHHH', image[15:end])
    obj = dict(version=1, instructions=[dict(zip(fields, row)) for row in words],
               labels={'_start': dict(name='_start', bank=0, offset=0, absolute_address=0)},
               entry_point='_start', data=[], data_labels={}, unresolved_references={})
    with tempfile.TemporaryDirectory() as temp:
        work = Path(temp)
        code = work / 'code.pobj'
        code.write_text(json.dumps(obj))
        args = [str(rlink), str(code), '--bank-size', str(bank_size)]
        check = work / 'code.bin'
        subprocess.run([*args, '-f', 'binary', '-o', check], check=True)
        if check.read_bytes()[:end] != image[:end]:
            raise ValueError('Linked instruction bytes changed')
        cpu = work / 'cpu.bf'
        subprocess.run([*args, '-f', 'bf', '--bf-host', '--standalone', '--bf-irq',
                        '--memory-banks', str(ram_banks), '--code-banks', str(code_banks), '-o', cpu], check=True)
        header, marker, body = cpu.read_bytes().partition(b'END_BFHOST')
        if not marker:
            raise ValueError('Missing hosted BF header')
        # BFHOST v1 has eight lanes per guest word. RAM lives in lane four,
        # eight cells past the initial pointer. Restore that pointer for CPU reset.
        prefix = bytearray()
        pointer = 0
        for i, value in enumerate(data):
            dest = 8 + 8 * (1032 + i) + 4
            prefix.extend(b'>' * (dest - pointer))
            prefix.extend(b'[-]' + b'+' * value)
            pointer = dest
        prefix.extend(b'<' * pointer)
        output.write_bytes(header + marker + b'\n' + prefix + body)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('binary', type=Path)
    parser.add_argument('rlink', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--ripple-ii', action='store_true', help='use the Ripple II BIOS memory layout')
    args = parser.parse_args()
    export(args.binary, args.rlink.resolve(), args.output, args.ripple_ii)
