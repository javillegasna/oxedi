"""Tests of areas.py: which areas a change in a temporary git repository selects, the pathspec of a
pattern, the GitHub output, the error for a missing base, and the area names CI's jobs read."""

import contextlib
import io
import os
import subprocess
import sys
import tempfile
import unittest
import unittest.mock
from pathlib import Path

SCRIPT = Path(__file__).resolve().parent.parent / "areas.py"
sys.path.insert(0, str(SCRIPT.parent))
import areas  # noqa: E402

CI = SCRIPT.parents[2] / ".github" / "workflows" / "ci.yml"
EVERY = ["rust", "python", "duckdb", "docs", "viewer", "workflows"]


class ChangedAreasTest(unittest.TestCase):
    def setUp(self):
        temp = tempfile.TemporaryDirectory()
        self.addCleanup(temp.cleanup)
        self.root = Path(temp.name)
        self.git("init", "--quiet", "--initial-branch=master")
        self.write("crates/oxedi_core/src/lib.rs", "a")
        self.write("docs/index.md", "a")
        self.git("add", "--all")
        self.git("-c", "user.name=t", "-c", "user.email=t@t", "commit", "--quiet", "-m", "base")
        self.base = self.git("rev-parse", "HEAD").strip()

    def git(self, *args: str) -> str:
        return subprocess.run(["git", *args], cwd=self.root, check=True, capture_output=True, text=True).stdout

    def write(self, path: str, text: str) -> None:
        (self.root / path).parent.mkdir(parents=True, exist_ok=True)
        (self.root / path).write_text(text)

    def changed(self, path: str) -> list[str]:
        self.write(path, "changed")
        self.git("add", "--intent-to-add", path)
        return [area.name for area in areas.changed_areas(self.root, self.base)]

    def test_each_change_selects_the_areas_of_its_paths(self):
        cases = {
            "crates/oxedi_duckdb/src/lib.rs": ["rust", "duckdb", "docs", "workflows"],
            "crates/oxedi_core/src/lib.rs": ["rust", "python", "duckdb", "docs", "workflows"],
            # The UI package's bundle embeds a fixture.
            "crates/oxedi_core/tests/fixtures/new.txt": ["rust", "python", "duckdb", "docs", "viewer"],
            "docs/index.md": ["docs"],
            # The docs deploy publishes the UI package's bundle; the complexity ratchet measures it.
            "ui/src/oxedi-viewer.ts": ["docs", "viewer", "workflows"],
            # CI's Bun comes from it in the DuckDB, Docs and Viewer jobs.
            "ui/.bun-version": ["duckdb", "docs", "viewer"],
            ".github/workflows/_python.yml": ["rust", "python", "workflows"],
            # lint.sh lints it with zizmor.
            ".github/dependabot.yml": ["rust", "workflows"],
            # A composite action runs every area.
            ".github/actions/setup-uv/action.yml": EVERY,
        }
        for path, expected in cases.items():
            with self.subTest(path=path):
                self.assertEqual(self.changed(path), expected)
                self.git("reset", "--quiet", "--hard")
                self.git("clean", "--quiet", "--force", "-d")

    def test_an_untracked_file_counts(self):
        self.write("ui/new.css", "new")
        self.assertEqual([area.name for area in areas.changed_areas(self.root, self.base)], ["docs", "viewer"])

    def test_no_change_selects_no_area(self):
        self.assertEqual(areas.changed_areas(self.root, self.base), [])

    def test_a_missing_base_says_to_fetch(self):
        with self.assertRaises(areas.AreasError) as raised:
            areas.changed_areas(self.root, "origin/master")
        self.assertEqual(
            str(raised.exception),
            "base 'origin/master' does not exist in this repository: run `git fetch origin`, "
            "or pass an existing commit with --base",
        )

    def test_github_output_writes_every_area(self):
        self.write("docs/index.md", "changed")
        output = self.root / "output"
        self.addCleanup(os.chdir, Path.cwd())
        os.chdir(self.root)
        with unittest.mock.patch.dict(os.environ, {"GITHUB_OUTPUT": str(output)}):
            with contextlib.redirect_stdout(io.StringIO()) as printed:
                self.assertEqual(areas.main(["changed", "--base", self.base, "--github-output"]), 0)
        self.assertEqual(printed.getvalue(), "docs\n")
        expected = "".join(f"{name}={str(name == 'docs').lower()}\n" for name in EVERY)
        self.assertEqual(output.read_text(), expected)


class TableTest(unittest.TestCase):
    def test_a_pattern_is_a_glob_pathspec(self):
        self.assertEqual(areas.pathspec("**/*.rs"), ":(glob)**/*.rs")

    def test_the_area_names_are_the_outputs_ci_reads(self):
        self.assertEqual([area.name for area in areas.AREAS], EVERY)
        ci = CI.read_text()
        for name in EVERY:
            with self.subTest(area=name):
                self.assertIn(f"needs.changes.outputs.{name} == 'true'", ci)
                self.assertIn(f"{name}: ${{{{ steps.filter.outputs.{name} }}}}", ci)

    def test_the_viewer_area_checks_the_ui_package_in_its_sandbox_call(self):
        viewer = next(area for area in areas.AREAS if area.name == "viewer")
        self.assertEqual(
            viewer.commands,
            (areas.Command("make ui-tokens-check ui-build ui-bundle-check ui-test", areas.Where.SANDBOX_VIEWER),),
        )

    def test_a_sandbox_command_names_its_tools(self):
        command = areas.Command("make ui-test", areas.Where.SANDBOX_VIEWER)
        self.assertEqual(command.argv(), ["make", "sandbox", "CMD=make ui-test", "TOOLS=viewer"])

