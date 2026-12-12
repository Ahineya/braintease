"""Project 16 captures per V2 group plus the AAM divide-error regression."""
import argparse
import gzip
import json
from itertools import islice
from pathlib import Path

from isa_corpus import groups, project, records


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', type=Path, help='upstream v2 directory with metadata.json')
    parser.add_argument('output', type=Path)
    args = parser.parse_args()
    cases = []
    for path, group, mask in groups(args.source):
        source = records(path)
        for record in islice(source, 16):
            cases.append(project(group, record, mask))
        if group == 'D4':
            # First AAM with radix zero in this capture file.
            record = next(record for record in source if record['idx'] == 277)
            cases.append(project(group, record, mask))
    if len(cases) != 323 * 16 + 1:
        raise ValueError(f'expected the pinned V2 corpus (323 groups), read {len(cases)} cases')
    with args.output.open('wb') as out, gzip.GzipFile(filename='', fileobj=out, mode='wb', mtime=0) as zipped:
        zipped.write(json.dumps(cases, separators=(',', ':')).encode())


if __name__ == '__main__':
    main()
