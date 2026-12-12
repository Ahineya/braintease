"""Project 16 captures per V2 group plus the AAM divide-error regression."""
import argparse
import gzip
import json
import sys
from itertools import islice
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from fixtures.biu_corpus import project_timing
from fixtures.isa_corpus import groups, project, records

# Two starts per instruction family exercise both a full and an empty queue.
BIU_GROUPS = {'03', '40', '50', '58', '74', '8B', '90', 'A1', 'A2',
              'D0.4', 'D3.6', 'E5', 'EB', 'EF'}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path, help='upstream v2 directory with metadata.json')
    parser.add_argument('output', type=Path)
    parser.add_argument('--biu', action='store_true', help='generate the BIU timing regression fixture')
    args = parser.parse_args()
    cases = []
    for path, group, mask in groups(args.source):
        if args.biu and group not in BIU_GROUPS:
            continue
        source = records(path)
        if args.biu:
            for record in islice(source, 2):
                cases.append(project_timing(group, record, mask))
            if group == '03':
                # The rig returns different CODE and MEMR values at the same address.
                case = next(r for r in source if r['idx'] == 2019)
                cases.append(project_timing(group, case, mask))
            continue
        for record in islice(source, 16):
            cases.append(project(group, record, mask))
        if group == 'D4':
            # First AAM with radix zero in this capture file.
            record = next(record for record in source if record['idx'] == 277)
            cases.append(project(group, record, mask))
    expected = len(BIU_GROUPS) * 2 + 1 if args.biu else 323 * 16 + 1
    if len(cases) != expected:
        raise ValueError(f'expected the pinned V2 corpus (323 groups), read {len(cases)} cases')
    with args.output.open('wb') as out, gzip.GzipFile(filename='', fileobj=out, mode='wb', mtime=0) as zipped:
        zipped.write(json.dumps(cases, separators=(',', ':')).encode())


if __name__ == '__main__':
    main()
