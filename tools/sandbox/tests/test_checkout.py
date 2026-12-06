import tempfile
import unittest
from pathlib import Path

from checkout import FLAKE_FILES, clone_pull_request, flake_key, git, listed_files
from errors import SandboxError


def repo(path: Path) -> Path:
    path.mkdir()
    git(path, "init", "--quiet")
    (path / ".gitignore").write_text("ignored\n")
    for name in ("tracked", "gone", *FLAKE_FILES):
        (path / name).write_text(name)
    git(path, "add", "--all")
    git(path, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "--quiet", "--message", "base")
    return path


class CheckoutTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.base = Path(temp.name)
        self.repo = repo(self.base / "repo")

    def test_tracked_and_new_files_are_listed_but_not_ignored_or_deleted_ones(self):
        (self.repo / "new").write_text("new")
        (self.repo / "ignored").write_text("secret")
        (self.repo / "gone").unlink()
        self.assertEqual(sorted(listed_files(self.repo)), sorted([".gitignore", "tracked", "new", *FLAKE_FILES]))

    def test_the_files_of_a_checked_out_submodule_are_listed(self):
        repo(self.base / "sub")
        git(self.repo, "-c", "protocol.file.allow=always", "submodule", "add", "--quiet", str(self.base / "sub"), "sub")
        self.assertIn("sub/tracked", listed_files(self.repo))

    def test_the_flake_key_changes_with_any_of_its_files(self):
        before = flake_key(self.repo)
        (self.repo / "rust-toolchain.toml").write_text("other")
        self.assertNotEqual(flake_key(self.repo), before)

    def test_a_failing_git_command_says_what_failed_and_where(self):
        with self.assertRaisesRegex(SandboxError, f"git rev-parse --verify nothing exited .* {self.base}"):
            git(self.base / "repo", "rev-parse", "--verify", "nothing")

    def test_a_pull_request_is_fetched_from_origin_and_checked_out(self):
        origin = repo(self.base / "origin")
        (origin / "tracked").write_text("changed")
        git(origin, "-c", "user.name=t", "-c", "user.email=t@t", "commit", "--quiet", "--all", "--message", "pr")
        git(origin, "update-ref", "refs/pull/7/head", "HEAD")
        git(self.repo, "remote", "add", "origin", str(origin))
        clone = self.base / "clone"
        clone_pull_request(self.repo, 7, clone)
        self.assertEqual((clone / "tracked").read_text(), "changed")
        self.assertEqual(list((clone / ".git" / "hooks").glob("*")), [])
        clone_pull_request(self.repo, 7, clone)
