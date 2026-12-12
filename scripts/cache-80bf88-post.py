"""Return a checkpoint made by this CPU and board at the IBM bootstrap entry."""
import fcntl
import os
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory

from build_cache import cached_step, fingerprint


def checkpoint(build, runner, flags, media):
    inputs = [runner, *media]  # Expanded CPU, BIOS, BASIC and diskette.
    key = fingerprint(inputs, ['5150-post-v1', *flags])
    directory = build / 'post'
    directory.mkdir(parents=True, exist_ok=True)
    state = directory / f'{key}.state'

    def capture():
        print('[80BF88] Running cold POST to create a bootstrap checkpoint...', file=sys.stderr)
        with TemporaryDirectory(dir=directory) as work:
            output = Path(work) / 'post.state'
            subprocess.run([runner, '--boot', *flags, '--save-post', output, *media],
                           check=True, stdout=sys.stderr)
            os.replace(output, state)

    # Each state has an immutable input key. Boots using different media can
    # proceed independently, and a failed capture never publishes partial data.
    with state.with_suffix('.lock').open('a') as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        if not cached_step(state.with_suffix('.json'), [], [key], capture, [state]):
            print('[80BF88] Reusing verified POST checkpoint.', file=sys.stderr)
    return state


if __name__ == '__main__':
    build, runner, *args = sys.argv[1:]
    try:
        print(checkpoint(Path(build), Path(runner), args[:-4], list(map(Path, args[-4:]))))
    except subprocess.CalledProcessError as error:
        sys.exit(error.returncode)
