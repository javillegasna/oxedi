import os
import subprocess
import tempfile
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "inside.sh"


class InsideTest(unittest.TestCase):
    """inside.sh on the host, every path under a temporary SANDBOX_ROOT."""

    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        for name in ("sandbox", "src", "work", "out", "tmp"):
            (self.root / name).mkdir()
        (self.root / "sandbox" / "env.sh").write_text("")
        (self.root / "src" / "a").write_text("a\n")
        (self.root / "sandbox" / "files").write_bytes(b"a\0")

    def inside(self, command: str) -> subprocess.CompletedProcess[str]:
        env = {"PATH": os.environ["PATH"], "HOME": str(self.root / "tmp" / "home"), "SANDBOX_ROOT": str(self.root),
               "SANDBOX_CMD": command, "GIT_CONFIG_NOSYSTEM": "1"}
        return subprocess.run(["bash", SCRIPT], env=env, capture_output=True, text=True)

    def test_the_changes_come_back_as_a_patch_with_the_command_status(self):
        result = self.inside("echo b >> a; echo new > n; exit 3")
        self.assertEqual(result.returncode, 3)
        patch = (self.root / "out" / "change.patch").read_text()
        self.assertIn("+b", patch)
        self.assertIn("b/n", patch)

    def test_the_status_survives_a_file_git_cannot_read_and_no_record_is_left(self):
        result = self.inside("echo s > secret; chmod 000 secret; exit 5")
        self.assertEqual(result.returncode, 5)
        self.assertIn("sandbox: could not record the changes:", result.stderr)
        self.assertFalse((self.root / "out" / "change.patch").exists())
