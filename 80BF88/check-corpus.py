"""Replay architectural state or BIU timing from the pinned SingleStepTests/8088 V2 release."""
import argparse
from concurrent.futures import ProcessPoolExecutor, as_completed
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory, TemporaryFile

from fixtures.biu_corpus import project_timing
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


def replay(checker, image, path, group, mask, timing, jit):
    count = 0
    projector = project_timing if timing else project
    # Only active workers retain a projection of their raw clock arrays.
    with TemporaryFile(mode='w+', encoding='utf-8') as data:
        data.write('[')
        for record in records(path):
            case = projector(group, record, mask)
            if count:
                data.write(',\n')
            data.write(json.dumps(case, separators=(',', ':')))
            count += 1
        data.write(']')
        data.seek(0)
        mode = ['--check-biu'] if timing else ['--check-isa']
        if jit:
            mode.append('--jit')
        result = subprocess.run([checker, *mode, image], stdin=data,
                                capture_output=True, text=True)
    return group, count, result.returncode, result.stdout, result.stderr


def main():
    cpu = Path(__file__).resolve().parent
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('source', nargs='?', type=Path, default=cpu.parent / 'build/80bf88/corpus/v2',
                        help='upstream v2 directory (default build/80bf88/corpus/v2)')
    parser.add_argument('--jobs', type=int, default=min(4, os.cpu_count() or 1),
                        help='concurrent opcode groups (default up to 4)')
    parser.add_argument('--timing', action='store_true',
                        help='compare the live BIU final queue and bus trace on every clock')
    parser.add_argument('--timing-image', type=Path, metavar='BF',
                        help='replay an already expanded timing probe, for example a relocated image')
    parser.add_argument('--jit', action='store_true',
                        help='use the live native JIT for timing replay')
    parser.add_argument('--group', action='append', metavar='OPCODE',
                        help='run one opcode group, e.g. 74 or F7.6 (repeatable)')
    args = parser.parse_args()
    if args.timing_image:
        if not args.timing_image.is_file():
            parser.error(f'missing timing probe {args.timing_image}')
        args.timing = True
    if args.jit and not args.timing:
        parser.error('--jit requires --timing')
    if args.jobs < 1:
        parser.error('--jobs must be positive')
    if not (args.source / 'metadata.json').is_file():
        parser.error(f'missing V2 corpus in {args.source}. Supply the upstream v2 directory.')
    entries = list(groups(args.source))
    verify_input(args.source, entries)
    if args.group:
        selected = {group.upper() for group in args.group}
        unknown = selected - {group for _, group, _ in entries}
        if unknown:
            parser.error(f'unknown opcode groups: {sorted(unknown)}')
        entries = [entry for entry in entries if entry[1] in selected]
    print(f'Verified pinned V2 data, replaying {len(entries)} opcode groups with {args.jobs} workers', flush=True)
    target = Path(os.environ.get('CARGO_TARGET_DIR', cpu.parent / 'build/80bf88/cargo')).resolve()
    crates = [(cpu, 'bf8088-check')]
    if not args.timing_image:
        crates.append((cpu.parent / 'src/bf-macro-expander', 'bfm'))
    for crate, binary in crates:
        subprocess.run(['cargo', 'build', '--release', '--locked', '--manifest-path', crate / 'Cargo.toml',
                        '--target-dir', target, '--bin', binary,
                        *(['--features', 'jit'] if binary == 'bf8088-check' and args.jit else [])], check=True)
    checker = target / 'release' / 'bf8088-check'
    total = failures = 0
    matches = [0] * 4
    with TemporaryDirectory() as work:
        image = args.timing_image
        if image is None:
            source = Path(work) / 'snapshot.bfm'
            if args.timing:
                source = cpu / 'timing.bfm'
            else:
                source.write_text(f'#define SNAPSHOT_TIMING 1\n#include "{cpu}/run-io.bfm"\n')
            image = Path(work) / 'snapshot.bf'
            subprocess.run([target / 'release/bfm', 'expand', source, '--strip-comments', '-o', image], check=True)
        with ProcessPoolExecutor(max_workers=args.jobs) as pool:
            jobs = [pool.submit(replay, checker, image, *entry, args.timing, args.jit) for entry in entries]
            for index, job in enumerate(as_completed(jobs), 1):
                group, count, status, output, details = job.result()
                total += count
                summary = ''
                if args.timing and output.strip():
                    executed, queue, elapsed, bus, both = map(int, output.split())
                    if executed != count:
                        raise ValueError(f'{group} replayed {executed} of {count} captures')
                    for i, value in enumerate((queue, elapsed, bus, both)):
                        matches[i] += value
                    summary = f', queue {queue}, clocks {elapsed}, bus {bus}, both {both}'
                    status = status or int(both != count)
                failures += int(status != 0)
                print(f'[{index}/{len(jobs)}] {group}: {count} captures{summary}, '
                      f'{"FAIL" if status else "PASS"}', flush=True)
                if status:
                    print(details or output, file=sys.stderr, flush=True)
    if args.timing:
        print(f'{total:,} captures: exact queue {matches[0]:,}, clocks {matches[1]:,}, '
              f'bus {matches[2]:,}, queue and bus {matches[3]:,}', flush=True)
    if (not args.group and total != CAPTURES) or failures:
        sys.exit(f'{total:,} captures, {failures} failing opcode groups')
    print(f'PASS: {total:,} hardware captures across {len(entries)} opcode groups')


if __name__ == '__main__':
    main()
