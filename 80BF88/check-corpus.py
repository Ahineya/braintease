"""Replay every architectural capture from the pinned SingleStepTests/8088 V2 release."""
import argparse
from concurrent.futures import ProcessPoolExecutor, as_completed
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory, TemporaryFile

from fixtures.isa_corpus import groups, project, records


# v2 tree of SingleStepTests/8088 at 8c57917bdb99550f4e3a1f90cef0d0f499f6aaf9.
TREE = '2ae6efb88e771cfc5cd949fa4c12ef9a28d6b38a'
CAPTURES = 3_007_000


def git_hash(kind, data):
    return hashlib.sha1(f'{kind} {len(data)}\0'.encode() + data).digest()


def verify_input(source, entries):
    files = sorted([source / 'metadata.json', *(path for path, _, _ in entries)])
    tree = b''.join(b'100644 ' + p.name.encode() + b'\0' + git_hash('blob', p.read_bytes())
                    for p in files)
    if git_hash('tree', tree).hex() != TREE:
        raise ValueError('V2 data differs from the pinned corpus. See 80BF88/README.md.')


def replay(checker, image, path, group, mask):
    count = 0
    # Only the active groups need space for a projection. Their big cycle
    # arrays are discarded once port transfers have been extracted.
    with TemporaryFile(mode='w+', encoding='utf-8') as data:
        data.write('[')
        for record in records(path):
            case = project(group, record, mask)
            if count:
                data.write(',\n')
            data.write(json.dumps(case, separators=(',', ':')))
            count += 1
        data.write(']')
        data.seek(0)
        result = subprocess.run([checker, '--check-isa', image], stdin=data,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    return group, count, result.returncode, result.stdout


def main():
    cpu = Path(__file__).resolve().parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', nargs='?', type=Path, default=cpu.parent / 'build/80bf88/corpus/v2',
                        help='upstream v2 directory (default build/80bf88/corpus/v2)')
    parser.add_argument('--jobs', type=int, default=min(4, os.cpu_count() or 1),
                        help='concurrent opcode groups (default up to 4)')
    args = parser.parse_args()
    if args.jobs < 1:
        parser.error('--jobs must be positive')
    if not (args.source / 'metadata.json').is_file():
        parser.error(f'missing V2 corpus in {args.source}. Supply the upstream v2 directory.')
    entries = list(groups(args.source))
    verify_input(args.source, entries)
    print(f'Verified pinned V2 data, replaying {len(entries)} opcode groups with {args.jobs} workers', flush=True)
    target = Path(os.environ.get('CARGO_TARGET_DIR', cpu.parent / 'build/80bf88/cargo')).resolve()
    for crate, binary in [(cpu.parent / 'src/bf-macro-expander', 'bfm'), (cpu, 'bf8088-check')]:
        subprocess.run(['cargo', 'build', '--release', '--locked', '--manifest-path', crate / 'Cargo.toml',
                        '--target-dir', target, '--bin', binary], check=True)
    checker = target / 'release' / 'bf8088-check'
    total = failures = 0
    with TemporaryDirectory() as work:
        source = Path(work) / 'snapshot.bfm'
        source.write_text(f'#define SNAPSHOT_TIMING 1\n#include "{cpu}/run-io.bfm"\n')
        image = Path(work) / 'snapshot.bf'
        subprocess.run([target / 'release/bfm', 'expand', source, '--strip-comments', '-o', image], check=True)
        with ProcessPoolExecutor(max_workers=args.jobs) as pool:
            jobs = [pool.submit(replay, checker, image, *entry) for entry in entries]
            for index, job in enumerate(as_completed(jobs), 1):
                group, count, status, output = job.result()
                total += count
                failures += int(status != 0)
                print(f'[{index}/{len(jobs)}] {group}: {count} captures, '
                      f'{"FAIL" if status else "PASS"}', flush=True)
                if status:
                    print(output, file=sys.stderr, flush=True)
    if total != CAPTURES or failures:
        sys.exit(f'{total}/{CAPTURES} captures, {failures} failing opcode groups')
    print(f'PASS: {total:,} hardware captures across {len(entries)} opcode groups')


if __name__ == '__main__':
    main()
