"""Project architectural or bus timing regressions from each pinned V2 group."""
import argparse
import gzip
import json
import sys
from itertools import islice
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from fixtures.biu_corpus import project_timing
from fixtures.isa_corpus import groups, project, records

# The first two captures in each group start with full and empty queues.
# Keep additional cases for bus phases and arithmetic branches they miss.
BIU_EXTRA = {
    '03': (2019,),       # CODE and MEMR return different bytes at the same address
    'A5': (3,),          # REP with CX zero
    'C6': (14,),         # dequeue the immediate as the final queue slot fills
    'C7': (20, 1796),    # both alignments of the two immediate bytes
    'D4': (277,),        # AAM with radix zero
    'F6.5': (327,),      # signed multiply by the most-negative byte
    'F6.6': (2,),        # unsigned quotient overflow before the division loop
    'F7.7': (5, 14),     # late signed overflow and a successful signed division
}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path, help='upstream v2 directory with metadata.json')
    parser.add_argument('output', type=Path)
    parser.add_argument('--biu', action='store_true', help='generate the BIU timing regression fixture')
    args = parser.parse_args()
    cases = []
    for path, group, mask in groups(args.source):
        source = records(path)
        if args.biu:
            for record in islice(source, 2):
                cases.append(project_timing(group, record, mask))
            for index in BIU_EXTRA.get(group, ()):
                case = next(r for r in source if r['idx'] == index)
                cases.append(project_timing(group, case, mask))
            continue
        for record in islice(source, 16):
            cases.append(project(group, record, mask))
        if group == 'D4':
            # First AAM with radix zero in this capture file.
            record = next(record for record in source if record['idx'] == 277)
            cases.append(project(group, record, mask))
    expected = 323 * 2 + sum(map(len, BIU_EXTRA.values())) if args.biu else 323 * 16 + 1
    if len(cases) != expected:
        raise ValueError(f'expected the pinned V2 corpus (323 groups), read {len(cases)} cases')
    with args.output.open('wb') as out, gzip.GzipFile(filename='', fileobj=out, mode='wb', mtime=0) as zipped:
        zipped.write(json.dumps(cases, separators=(',', ':')).encode())


if __name__ == '__main__':
    main()
