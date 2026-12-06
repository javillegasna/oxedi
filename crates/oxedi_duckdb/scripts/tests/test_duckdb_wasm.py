"""Tests of duckdb_wasm.py on hand-written workflows, emcc outputs and sizes."""

import contextlib
import io
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))
import duckdb_wasm  # noqa: E402
from duckdb_wasm import CheckError  # noqa: E402

STEP = """      - name: Setup / Emscripten
        uses: emscripten-core/setup-emsdk@4528d102f7230f0e7b276855c01ea1159be0e984 # v16
        with:
          version: {version}

      - name: Setup / Rust
        with:
          version: 9.9.9
"""
EMCC = "emcc (Emscripten gcc/clang-like replacement + linker emulating GNU ld) 6.0.9-git\nclang ...\n"


class PinTest(unittest.TestCase):
    def pin(self, text: str) -> str:
        with tempfile.TemporaryDirectory() as tmp:
            workflow = Path(tmp) / "workflow.yml"
            workflow.write_text(text)
            return duckdb_wasm.pinned_version(workflow)

    def test_the_version_of_the_one_setup_emsdk_step_is_the_pin(self):
        self.assertEqual(self.pin("jobs:\n" + STEP.format(version="6.0.9")), "6.0.9")
        self.assertEqual(self.pin("jobs:\n" + STEP.format(version="'6.0.9'")), "6.0.9")

    def test_a_missing_submodule_says_to_check_it_out(self):
        with self.assertRaisesRegex(CheckError, "not checked out.*git submodule update --init"):
            duckdb_wasm.pinned_version(Path("/nonexistent/workflow.yml"))

    def test_a_missing_or_ambiguous_pin_is_refused(self):
        for text, found in (("jobs: {}\n", r"0 step\(s\)"), (STEP.format(version="6.0.9") * 2, r"2 step\(s\)"),
                            (STEP.split("        with")[0], r"1 step\(s\) and the versions \[\]")):
            with self.subTest(found=found), self.assertRaisesRegex(CheckError, found):
                self.pin(text)

    def test_a_pin_that_is_not_exact_is_refused(self):
        for version in ("latest", "6.0", "6.0.9-git"):
            with self.subTest(version=version), self.assertRaisesRegex(CheckError, "not an exact X.Y.Z"):
                self.pin(STEP.format(version=version))


class EmscriptenTest(unittest.TestCase):
    def test_the_version_is_read_from_the_first_line(self):
        self.assertEqual(duckdb_wasm.emcc_version(EMCC), "6.0.9")

    def test_an_output_without_a_version_is_refused(self):
        with self.assertRaisesRegex(CheckError, "no X.Y.Z version"):
            duckdb_wasm.emcc_version("bash: emcc: oops\n")

    def test_equal_versions_pass_and_different_ones_say_both_and_the_fix(self):
        self.assertIn("6.0.9", duckdb_wasm.check_emscripten("6.0.9", "6.0.9"))
        with self.assertRaisesRegex(CheckError, "emcc is Emscripten 6.0.8, DuckDB's build tools use 6.0.9.*"
                                    "emsdk install 6.0.9"):
            duckdb_wasm.check_emscripten("6.0.9", "6.0.8")


class SizeTest(unittest.TestCase):
    def test_growth_up_to_the_allowed_percent_passes_and_beyond_it_fails(self):
        self.assertIn("1,250 bytes gzipped against 1,000 recorded", duckdb_wasm.check_size(1000, 1250))
        with self.assertRaisesRegex(CheckError, "grew more than 25 %: 1,251 bytes.*make duckdb-wasm-size-record"):
            duckdb_wasm.check_size(1000, 1251)

    def test_a_recorded_size_that_is_not_a_positive_number_is_refused(self):
        with tempfile.TemporaryDirectory() as tmp:
            record = Path(tmp) / "size.txt"
            self.assertRaisesRegex(CheckError, "'missing' is not a positive", duckdb_wasm.recorded_size, record)
            for text in ("", "0", "-5", "12kB", "\u00b2"):
                record.write_text(text)
                with self.subTest(text=text), self.assertRaisesRegex(CheckError, "not a positive number"):
                    duckdb_wasm.recorded_size(record)
            record.write_text("650290\n")
            self.assertEqual(duckdb_wasm.recorded_size(record), 650290)

    def test_a_missing_artifact_says_to_build_it(self):
        with self.assertRaisesRegex(CheckError, "missing.*make duckdb-wasm"):
            duckdb_wasm.gzipped_size(Path("/nonexistent/oxedi.duckdb_extension.wasm"))


class MainTest(unittest.TestCase):
    def test_an_unknown_command_or_a_wrong_count_of_arguments_prints_the_usage(self):
        for args in ([], ["nope"], ["size"], ["pin", "extra"]):
            with self.subTest(args=args), contextlib.redirect_stderr(io.StringIO()):
                self.assertEqual(duckdb_wasm.main(args), 1)


if __name__ == "__main__":
    unittest.main()
