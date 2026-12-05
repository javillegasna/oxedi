import json
import pathlib
import subprocess
import sys
import tempfile
import unittest

ROOT = pathlib.Path(__file__).resolve().parents[3]
MAPS = pathlib.Path(__file__).parent / "maps"
GUIDE_ID = "oxedi/guide/005010/998/X998A1"


def run(out, *extra, map_name="qualified.xml"):
    """The command over a synthetic map, as a subprocess from the repository root."""
    command = [sys.executable, "-B", "-m", "tools.packages", "--maps", str(MAPS), "--map", map_name, "--out", str(out), *extra]
    return subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)


def supplement(folder, **fields):
    path = pathlib.Path(folder) / "supplement.json"
    path.write_text(json.dumps({"package": GUIDE_ID, "reason": "no map holds it", "patch": {"version": {"segment": "GS", "element": 8}}, **fields}))
    return path


class CommandTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.folder = pathlib.Path(folder.name)

    def test_the_command_writes_the_three_packages(self):
        result = run(self.folder / "out")
        self.assertEqual(result.returncode, 0, result.stderr)
        written = sorted(str(p.relative_to(self.folder / "out")) for p in (self.folder / "out").rglob("*.json"))
        self.assertEqual(written, ["dictionary/005010.json", "guide/005010/998/X998A1.json", "transaction-set/005010/998.json"])
        guide = (self.folder / "out/guide/005010/998/X998A1.json").read_text()
        self.assertEqual(json.loads(guide)["package"]["id"], GUIDE_ID)

    def test_findings_are_printed_and_do_not_fail(self):
        result = run(self.folder / "out")
        self.assertEqual(result.returncode, 0, result.stderr)
        lines = result.stdout.splitlines()
        self.assertIn(
            'unknown code set · N1/N102 · names code set "planets", which the code set file does not hold; its codes are left open',
            lines,
        )
        self.assertEqual(lines[-1], "3 packages written, 5 findings")
        self.assertEqual(len(lines), 6)

    def test_an_error_exits_two_with_its_text(self):
        result = run(self.folder / "out", map_name="small.xml")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(
            result.stderr,
            "error: loop GS_LOOP/ST_LOOP/2000 · it holds no used segment to open on · give the loop its first segment\n",
        )
        self.assertFalse((self.folder / "out").exists())

    def test_a_supplement_is_merged_and_needs_a_reason(self):
        result = run(self.folder / "out", "--supplement", str(supplement(self.folder)))
        self.assertEqual(result.returncode, 0, result.stderr)
        merged = json.loads((self.folder / "out/guide/005010/998/X998A1.json").read_text())
        self.assertEqual(merged["spec"]["version"], {"segment": "GS", "element": 8})
        self.assertIn("loops", merged["spec"])
        run(self.folder / "plain")
        for name in ("dictionary/005010.json", "transaction-set/005010/998.json"):
            self.assertEqual((self.folder / "out" / name).read_text(), (self.folder / "plain" / name).read_text())
        refused = run(self.folder / "none", "--supplement", str(supplement(self.folder, reason="  ")))
        self.assertEqual(refused.returncode, 2)
        self.assertIn("supplement.json · it gives no reason · say in", refused.stderr)

    def test_a_supplement_for_a_package_not_generated_is_an_error(self):
        result = run(self.folder / "out", "--supplement", str(supplement(self.folder, package="oxedi/guide/005010/998/X999A1")))
        self.assertEqual(result.returncode, 2)
        self.assertIn('"oxedi/guide/005010/998/X999A1" is not a generated package', result.stderr)

    def test_a_write_that_fails_names_the_path_and_what_to_do(self):
        blocked = self.folder / "out"
        blocked.write_text("a file, not a folder")
        result = run(blocked)
        self.assertEqual(result.returncode, 2)
        self.assertRegex(result.stderr, r"^error: out .*dictionary/005010\.json · it cannot be written \(.*\) · give a writable folder\n$")

    def test_two_maps_giving_one_package_are_both_named(self):
        result = run(self.folder / "out", "--map", "qualified.xml")
        self.assertEqual(result.returncode, 2)
        self.assertIn(
            "package oxedi/transaction-set/005010/998 · the maps qualified.xml and qualified.xml both give it: "
            "they share a release, a transaction set and a guide · give one map per transaction set and guide in a run",
            result.stderr,
        )

    def test_a_supplement_with_a_wrong_kind_of_value_is_refused(self):
        path = self.folder / "supplement.json"
        path.write_text(json.dumps({"package": GUIDE_ID, "reason": "no map holds it", "patch": [1]}))
        result = run(self.folder / "out", "--supplement", str(path))
        self.assertEqual(result.returncode, 2)
        self.assertIn('supplement.json · "patch" is not an object · give the merge patch as an object', result.stderr)


if __name__ == "__main__":
    unittest.main()
