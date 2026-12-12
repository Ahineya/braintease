"""Project the first 16 hardware captures in each SingleStepTests/8088 V2 group."""
import argparse
import gzip
import json
from pathlib import Path
import re


def first_cases(path, count):
    # Upstream contains 10,000 cycle traces per file. Decode one record at a time.
    decoder = json.JSONDecoder()
    with gzip.open(path, 'rt', encoding='utf-8') as source:
        pending = source.read(8192).lstrip()
        if not pending.startswith('['):
            raise ValueError(f'{path} is not a JSON array')
        pending = pending[1:]
        for _ in range(count):
            pending = pending.lstrip(' \r\n\t,')
            while True:
                try:
                    record, end = decoder.raw_decode(pending)
                    break
                except ValueError:
                    chunk = source.read(8192)
                    if not chunk:
                        raise
                    pending = (pending + chunk).lstrip(' \r\n\t,')
            yield record
            pending = pending[end:]


def project(group, record, mask):
    opcode = group.split('.')[0]
    initial = record['initial']
    if opcode in ('D2', 'D3') and initial['regs']['cx'] & 255 > 1:
        mask &= ~0x0800  # OF is defined only for a one-bit shift.
    ports = []
    bus, address = None, None
    for cycle in record['cycles']:
        if cycle[8] == 'T1':
            bus, address = cycle[7], cycle[1]
        if cycle[8] == 'T3' and bus in ('IOR', 'IOW'):
            ports.append([bus == 'IOW', address, cycle[6]])
    final = record['final']
    return dict(group=group, idx=record['idx'], name=record['name'], initial=initial,
                regs={**initial['regs'], **final['regs']}, ram=final['ram'], mask=mask, ports=ports)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path, help='upstream v2 directory with metadata.json')
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    metadata = json.loads((args.source / 'metadata.json').read_text())['opcodes']
    cases = []
    for path in sorted(args.source.glob('*.json.gz')):
        match = re.fullmatch(r'([0-9A-F]{2})(?:\.([0-7]))?\.json\.gz', path.name)
        if not match:
            continue
        opcode, extension = match.groups()
        entry = metadata[opcode] if extension is None else metadata[opcode]['reg'][extension]
        group = path.name.removesuffix('.json.gz')
        for record in first_cases(path, 16):
            cases.append(project(group, record, entry.get('flags-mask', 0xffff)))
    if len(cases) != 323 * 16:
        raise ValueError(f'expected the pinned V2 corpus (323 groups), read {len(cases)} cases')
    with args.output.open('wb') as out, gzip.GzipFile(filename='', fileobj=out, mode='wb', mtime=0) as zipped:
        zipped.write(json.dumps(cases, separators=(',', ':')).encode())


if __name__ == '__main__':
    main()
