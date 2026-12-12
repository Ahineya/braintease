"""Expand the 80BF88 CPU once per source or compiler change."""
import fcntl
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from build_cache import c_dependencies, cached_step


def main(build, profile):
    scripts = Path(__file__).resolve().parent
    source = scripts.parent / '80BF88' / f'{profile}.bfm'
    host_ram = profile == 'run-host-ram'
    compiler = build / 'cargo/release/bfm'
    image = build / f'{profile}.bf'
    log = build / ('expand-host-ram.log' if host_ram else 'expand.log')
    stamp = build / ('.cpu-host-ram.json' if host_ram else '.cpu.json')

    def expand():
        print(f'[80BF88] Expanding {source.name} (log: {log})', file=sys.stderr, flush=True)
        with TemporaryDirectory(dir=build, prefix='expand.') as work:
            output = Path(work) / image.name
            subprocess.run([sys.executable, scripts / 'build_progress.py', '--log', log, '--',
                            compiler, 'expand', source, '--strip-comments', '--progress', '-o', output],
                           check=True, cwd=source.parent)
            if not output.stat().st_size:
                raise RuntimeError('bfm produced an empty CPU image')
            os.replace(output, image)

    with (build / '.build.lock').open('a') as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            print('[80BF88] Waiting for another CPU build...', file=sys.stderr, flush=True)
            fcntl.flock(lock, fcntl.LOCK_EX)
        inputs = [compiler, *c_dependencies(source, [source.parent])]
        if not cached_step(stamp, inputs, ['expand', '--strip-comments'],
                           expand, [image]):
            print(f'[80BF88] Reusing cached Brainfuck CPU: {image}', file=sys.stderr)


if __name__ == '__main__':
    try:
        profile = sys.argv[2] if len(sys.argv) > 2 else 'run-host-ram'
        if profile not in ('run-io', 'run-host-ram'):
            sys.exit(f'Unknown 80BF88 image: {profile}')
        main(Path(sys.argv[1]).resolve(), profile)
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
