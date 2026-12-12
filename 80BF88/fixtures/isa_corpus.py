"""Read the original SingleStepTests V2 arrays and project architectural state."""
import gzip
import json
import re


def groups(source):
    metadata = json.loads((source / 'metadata.json').read_bytes())['opcodes']
    for path in sorted(source.glob('*.json.gz')):
        match = re.fullmatch(r'([0-9A-F]{2})(?:\.([0-7]))?\.json\.gz', path.name)
        if match:
            opcode, extension = match.groups()
            entry = metadata[opcode] if extension is None else metadata[opcode]['reg'][extension]
            yield path, path.name.removesuffix('.json.gz'), entry.get('flags-mask', 0xffff)


def records(path):
    # The formatted JSON can be hundreds of MB per array. Retain one record
    # and a read buffer. Reading through EOF also verifies the gzip checksum.
    decoder = json.JSONDecoder()
    with gzip.open(path, 'rt', encoding='utf-8') as stream:
        def next_token(text):
            while not text.strip():
                text = stream.read(32768)
                if not text:
                    raise ValueError(f'unexpected end of {path}')
            return text.lstrip()

        text = next_token('')
        if not text.startswith('['):
            raise ValueError(f'{path} must contain an array')
        text = next_token(text[1:])
        while not text.startswith(']'):
            while True:
                try:
                    record, end = decoder.raw_decode(text)
                    break
                except json.JSONDecodeError:
                    chunk = stream.read(32768)
                    if not chunk:
                        raise
                    text += chunk
            yield record
            text = next_token(text[end:])
            if text.startswith(']'):
                break
            if not text.startswith(','):
                raise ValueError(f'missing comma in {path}')
            text = next_token(text[1:])
            if text.startswith(']'):
                raise ValueError(f'trailing comma in {path}')
        if text[1:].strip() or stream.read().strip():
            raise ValueError(f'trailing data in {path}')


def defined_flags(group, initial, mask):
    opcode = group.split('.')[0]
    if opcode in ('D2', 'D3'):
        count = initial['regs']['cx'] & 255
        if count == 0:
            mask = 0xffff  # A zero count preserves every flag.
        elif count > 1:
            mask &= ~0x0800  # OF is defined only for a one-bit shift.
    return mask


def project(group, record, mask):
    initial = record['initial']
    mask = defined_flags(group, initial, mask)
    ports = []
    memory = []
    kind, address = None, None
    for cycle in record['cycles']:
        if cycle[8] == 'T1':
            kind, address = cycle[7], cycle[1]
        if cycle[8] == 'T3' and kind in ('IOR', 'IOW'):
            ports.append([kind == 'IOW', address, cycle[6]])
        if cycle[8] == 'T3' and kind in ('MEMR', 'MEMW'):
            memory.append([kind == 'MEMW', address, cycle[6]])
    final = record['final']
    return dict(group=group, idx=record['idx'], name=record['name'], initial=initial,
                regs={**initial['regs'], **final['regs']}, ram=final['ram'], mask=mask, ports=ports,
                memory_bus=memory, length=len(record['bytes']))
