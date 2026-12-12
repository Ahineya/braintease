"""Lossless compression of the tested T-state, bus status and ALE fields."""
from .isa_corpus import defined_flags

KINDS = {'CODE': 9, 'MEMR': 10, 'MEMW': 11, 'IOR': 12, 'IOW': 13}
# 8288 outputs for a no-wait-state transfer, indexed by T1 through T4.
QUIET = ('---', '---')
STROBES = {
    kind: (QUIET, t2, t3, QUIET) for kind, t2, t3 in (
        ('CODE', ('R--', '---'), ('R--', '---')),
        ('MEMR', ('R--', '---'), ('R--', '---')),
        ('MEMW', ('-A-', '---'), ('-AW', '---')),
        ('IOR', ('---', 'R--'), ('---', 'R--')),
        ('IOW', ('---', '-A-'), ('---', '-AW')),
    )
}


def project_timing(group, record, mask):
    cycles = record['cycles']
    initial = record['initial']
    full = len(initial['queue']) == 4
    if (len(initial['queue']) not in (0, 4) or cycles[0][9] != 'F' or
            cycles[0][8] != ('Ti' if full else 'T2')):
        raise ValueError('unsupported initial bus phase')
    # The first cold opcode was consumed just before the capture opens.
    code = iter(record['bytes'][len(initial['queue']) or 1:])
    starts = []
    start = -5 if full else -1
    kind = 'CODE'
    for clock, cycle in enumerate(cycles):
        if cycle[8] == 'T1':
            start, kind = clock, cycle[7]
            starts.append((clock, KINDS[kind], cycle[1]))
        age = clock - start
        phase = ('T1', 'T2', 'T3', 'T4')[age] if age < 4 else 'Ti'
        if kind == 'CODE' and age == 2 and cycle[6] != next(code, 0x90):
            raise ValueError(f'unexpected CODE response at clock {clock}')
        strobes = STROBES[kind][age] if age < 4 else QUIET
        if (cycle[8] != phase or cycle[7] != (kind if age < 2 else 'PASV')
                or bool(cycle[0] & 1) != (age == 0)
                or (cycle[3], cycle[4]) != strobes or cycle[5] != 0):
            raise ValueError(f'unrepresentable bus state at clock {clock}: {cycle}')
    ports = []
    for clock, tag, address in starts:
        if tag in (12, 13):
            ports.append((tag == 13, address, cycles[clock + 2][6]))
    return dict(idx=record['idx'], bytes=record['bytes'], initial=initial, mask=defined_flags(group, initial, mask),
                queue=record['final']['queue'],
                regs={**initial['regs'], **record['final']['regs']},
                clocks=len(cycles), starts=starts, ports=ports)
