import tempfile
import unittest
from pathlib import Path

from errors import SandboxError
from lock import Busy, held, locked


class LockTest(unittest.TestCase):
    def test_a_second_run_of_the_same_checkout_is_refused(self):
        with tempfile.TemporaryDirectory() as temp:
            path = Path(temp) / "lock"
            with held(path, Path("/a/oxedi")):
                with self.assertRaisesRegex(SandboxError, "another sandbox run of /a/oxedi is in progress"):
                    with held(path, Path("/a/oxedi")):
                        pass
                with self.assertRaises(Busy), locked(path):
                    pass
            with held(path, Path("/a/oxedi")):
                pass
