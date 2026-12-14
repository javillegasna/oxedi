import re
import tempfile
import unittest
from pathlib import Path

from failure import HINTS, fetch_hint

FETCH = Path(__file__).resolve().parents[1] / "fetch.sh"


class FetchHintTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.step = Path(temp.name) / "step"

    def hint(self, step: str, status: int = 1) -> str:
        self.step.write_text(step + "\n")
        return fetch_hint(status, self.step)

    def test_every_step_fetch_sh_names_has_a_hint_and_every_hint_a_step(self):
        self.assertEqual(set(re.findall(r"^\s*step (\w+)$", FETCH.read_text(), re.MULTILINE)), set(HINTS))

    def test_cargo_names_the_lockfile_and_the_registry(self):
        self.assertEqual(self.hint("cargo"), (
            "cargo fetch --locked failed: Cargo.lock does not match the workspace's Cargo.toml files, or crates.io "
            "did not answer · update Cargo.lock with cargo and commit it, or retry once the network is back"))

    def test_uv_names_the_missing_wheel_the_hashes_and_the_index(self):
        self.assertEqual(self.hint("uv"), (
            "uv could not install a venv from wheels: a pinned package has no wheel for Python 3.13 on Linux "
            "(nothing is built from source), a hash in docs/requirements.txt does not match, or PyPI did not answer "
            "· pin a version that ships a wheel, regenerate the hashes, or retry once the network is back"))

    def test_bun_names_its_lockfile_and_version(self):
        self.assertEqual(self.hint("bun"), (
            "bun install --frozen-lockfile failed: ui/bun.lock does not match ui/package.json, or the npm registry "
            "did not answer · run bun install --lockfile-only in ui/ with the Bun of ui/.bun-version and commit "
            "ui/bun.lock, or retry once the network is back"))

    def test_a_step_with_no_hint_is_named(self):
        self.assertEqual(self.hint("pip"), "the fetch failed at its step 'pip', which has no hint · read its output above")

    def test_docker_refusing_the_container_is_told_apart_from_a_shell_that_did_not_load(self):
        self.assertEqual(fetch_hint(125, self.step), "Docker refused the container before the fetch began · read Docker's message above")
        self.assertEqual(fetch_hint(127, self.step), (
            "the fetch stopped before its first command, while loading the shell's environment · read its output above"))
