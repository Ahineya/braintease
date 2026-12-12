"""Check which inputs can share a BIOS bootstrap checkpoint."""
from pathlib import Path
import runpy
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

checkpoint = runpy.run_path(str(Path(__file__).with_name('cache-80bf88-post.py')))['checkpoint']


class PostCacheTest(unittest.TestCase):
    def test_reuse_invalidation_and_repair(self):
        def capture(command, **kwargs):
            output = command[command.index('--save-post') + 1]
            output.write_bytes(b'completed POST')

        with TemporaryDirectory() as temp, patch('subprocess.run', side_effect=capture) as runner:
            root = Path(temp)
            binary, *images = [root / name for name in ('runner', 'cpu', 'bios', 'basic', 'disk')]
            for path in [binary, *images]:
                path.write_bytes(b'first version')

            def boot(flags=('--host-ram', '--jit')):
                return checkpoint(root, binary, flags, images)

            state = boot()
            self.assertEqual(boot(), state)
            self.assertEqual(runner.call_count, 1)
            for path in [binary, *images]:
                path.write_bytes(b'second version')
                new_state = boot()
                self.assertNotEqual(new_state, state, path.name)
                state = new_state
            self.assertNotEqual(boot(('--host-ram',)), state)
            self.assertEqual(runner.call_count, 7)

            state.write_bytes(b'incomplete')
            self.assertEqual(boot(), state)
            self.assertEqual(state.read_bytes(), b'completed POST')


if __name__ == '__main__':
    unittest.main()
