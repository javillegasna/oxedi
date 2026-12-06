"""Tests of emscripten_image.py: the Emscripten version it reads from DuckDB's build tools and the tag
it derives, on temporary trees only."""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import emscripten_image  # noqa: E402


def step(version: str, name: str = "Setup / Emscripten") -> str:
    return (f"      - name: {name}\n"
            "        uses: emscripten-core/setup-emsdk@4528d102f7230f0e7b276855c01ea1159be0e984 # v16\n"
            "        with:\n"
            f"          version: {version}\n\n")


def workflow(*versions: str) -> str:
    """A workflow with a Rust setup step that has a `version:` of its own, then one setup-emsdk step per
    version."""
    rust = ("      - name: Setup / Rust\n        uses: dtolnay/rust-toolchain@stable\n"
            "        with:\n          version: 1.99.0\n")
    return "jobs:\n  build:\n    steps:\n" + rust + "".join(step(version) for version in versions)


class Trees(unittest.TestCase):
    def tree(self, text: str | None = None) -> Path:
        """A checkout whose submodule holds the workflow `text`; with none, the submodule's directory is
        empty, as in a clone that never ran `git submodule update --init`. Removed when the test ends."""
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        return checkout(Path(directory.name), text)


def checkout(root: Path, text: str | None) -> Path:
    (root / emscripten_image.SUBMODULE).mkdir(parents=True)
    if text is not None:
        (root / emscripten_image.WORKFLOW).parent.mkdir(parents=True)
        (root / emscripten_image.WORKFLOW).write_text(text, encoding="utf-8")
    for relative in emscripten_image.TAG_INPUTS:
        (root / relative).parent.mkdir(parents=True, exist_ok=True)
        (root / relative).write_text(f"# {relative}\n", encoding="utf-8")
    return root


class Version(Trees):
    def refusal(self, root: Path) -> str:
        with self.assertRaises(emscripten_image.PinError) as raised:
            emscripten_image.emscripten_version(root)
        return str(raised.exception)

    def test_the_version_is_the_setup_emsdk_step_s(self):
        self.assertEqual(emscripten_image.emscripten_version(self.tree(workflow("6.0.9"))), "6.0.9")
        self.assertEqual(emscripten_image.emscripten_version(self.tree(workflow("'6.0.9'"))), "6.0.9")
        # The step opened by its `uses:` line, right after the Rust step and its own version.
        compact = workflow("6.0.9").replace("      - name: Setup / Emscripten\n        uses:", "      - uses:")
        self.assertEqual(emscripten_image.emscripten_version(self.tree(compact)), "6.0.9")
        self.assertEqual(emscripten_image.build_args(self.tree(workflow("6.0.9"))),
                         ["--build-arg", "EMSCRIPTEN_VERSION=6.0.9"])

    def test_a_missing_submodule_says_how_to_get_it(self):
        root = self.tree()
        self.assertEqual(
            self.refusal(root),
            f"sandbox-image-emscripten: {emscripten_image.WORKFLOW} is missing under {root}, so the submodule "
            f"{emscripten_image.SUBMODULE} is not checked out; run git submodule update --init",
        )

    def test_two_versions_are_refused(self):
        self.assertEqual(
            self.refusal(self.tree(workflow("6.0.9", "6.0.10"))),
            f"sandbox-image-emscripten: {emscripten_image.WORKFLOW} pins more than one Emscripten version in its "
            "emscripten-core/setup-emsdk steps (6.0.9, 6.0.10); read the workflow and make "
            "tools/sandbox/emscripten_image.py take the one DuckDB builds with",
        )
        self.assertEqual(emscripten_image.emscripten_version(self.tree(workflow("6.0.9", "6.0.9"))), "6.0.9")

    def test_a_commented_out_step_is_not_read(self):
        commented = workflow("6.0.9").replace("        uses: emscripten-core", "        # uses: emscripten-core")
        self.assertIn("no emscripten-core/setup-emsdk step", self.refusal(self.tree(commented)))

    def test_a_missing_step_is_refused(self):
        renamed = workflow("6.0.9").replace("emscripten-core/setup-emsdk", "emscripten-core/emsdk-action")
        self.assertEqual(
            self.refusal(self.tree(renamed)),
            f"sandbox-image-emscripten: {emscripten_image.WORKFLOW} has no emscripten-core/setup-emsdk step with "
            "a version: line; read the workflow and make tools/sandbox/emscripten_image.py follow its new shape",
        )

    def test_a_version_that_is_not_exact_is_refused(self):
        self.assertEqual(
            self.refusal(self.tree(workflow("latest"))),
            f"sandbox-image-emscripten: {emscripten_image.WORKFLOW} pins Emscripten 'latest', not an exact "
            "X.Y.Z; the image needs an exact version to check its archives against",
        )


class Tag(Trees):
    def test_the_tag_changes_with_the_version(self):
        tags = [emscripten_image.tag(self.tree(workflow(version)), "oxedi-sandbox:abc")
                for version in ("6.0.9", "6.0.10")]
        self.assertNotEqual(tags[0], tags[1])
        for found in tags:
            self.assertRegex(found, r"^oxedi-sandbox-emscripten:[0-9a-f]{12}$")
        root = self.tree(workflow("6.0.9"))
        self.assertEqual(emscripten_image.tag(root, "oxedi-sandbox:abc"), tags[0])
        self.assertNotEqual(emscripten_image.tag(root, "oxedi-sandbox:abd"), tags[0])
        for relative in emscripten_image.TAG_INPUTS:
            with self.subTest(relative=relative):
                (root / relative).write_text("# changed\n", encoding="utf-8")
                self.assertNotEqual(emscripten_image.tag(root, "oxedi-sandbox:abc"), tags[0])

    def test_the_command_line_prints_each_value_or_one_line(self):
        root = self.tree(workflow("6.0.9"))
        script = str(HERE.parent / "emscripten_image.py")
        cases = (
            (["version"], 0, "6.0.9"),
            (["build-args"], 0, "--build-arg\nEMSCRIPTEN_VERSION=6.0.9"),
            (["tag", "--base", "oxedi-sandbox:abc"], 0, emscripten_image.tag(root, "oxedi-sandbox:abc")),
        )
        for args, status, out in cases:
            with self.subTest(args=args):
                result = subprocess.run([sys.executable, "-I", script, *args, "--root", str(root)],
                                        capture_output=True, text=True, check=False, timeout=30)
                self.assertEqual((result.returncode, result.stdout.strip()), (status, out), result.stderr)
        for base in ([], ["--base", ""]):
            with self.subTest(base=base):
                refused = subprocess.run([sys.executable, "-I", script, "tag", *base, "--root", str(root)],
                                         capture_output=True, text=True, check=False, timeout=30)
                self.assertEqual((refused.returncode, refused.stdout), (2, ""))
                self.assertIn("--base", refused.stderr)
        missing = subprocess.run([sys.executable, "-I", script, "version", "--root", str(self.tree())],
                                 capture_output=True, text=True, check=False, timeout=30)
        self.assertEqual(missing.returncode, 1)
        self.assertEqual(len(missing.stderr.splitlines()), 1)
        self.assertIn("git submodule update --init", missing.stderr)


if __name__ == "__main__":
    unittest.main()
