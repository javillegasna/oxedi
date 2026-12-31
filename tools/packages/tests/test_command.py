import json
import pathlib
import shutil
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
    """A supplement file of one entry, another place for the guide's `version`, with `fields`
    replacing its own."""
    path = pathlib.Path(folder) / "supplement.json"
    entry = {"package": GUIDE_ID, "reason": "no map holds it", "patch": {"version": {"element": 7}}, **fields}
    path.write_text(json.dumps([entry]))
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
        self.assertEqual(written, ["oxedi/dictionary/005010.json", "oxedi/guide/005010/998/X998A1.json", "oxedi/transaction-set/005010/998.json"])
        guide = (self.folder / "out/oxedi/guide/005010/998/X998A1.json").read_text()
        self.assertEqual(json.loads(guide)["package"]["id"], GUIDE_ID)

    def test_the_dictionary_of_another_author_is_the_base_of_the_transaction_set(self):
        result = run(self.folder / "out", "--dictionary-author", "other")
        self.assertEqual(result.returncode, 0, result.stderr)
        read = lambda name: json.loads((self.folder / "out" / name).read_text())["package"]
        self.assertEqual(read("other/dictionary/005010.json")["bases"], ["oxedi/envelope/005010"])
        self.assertEqual(read("oxedi/transaction-set/005010/998.json")["bases"], ["other/dictionary/005010"])

    def test_a_loop_under_two_parents_is_written_once_with_both(self):
        result = run(self.folder / "out", map_name="twice_nested.xml")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertNotIn("loop under two parents", result.stdout)
        out = self.folder / "out"
        transaction_set = json.loads((out / "oxedi/transaction-set/005010/998.json").read_text())
        guide = json.loads((out / "oxedi/guide/005010/998/X998A1.json").read_text())
        self.assertEqual(transaction_set["spec"]["loops"]["2300"]["parent"], ["2000A", "2000B"])
        self.assertEqual(
            {key: guide["spec"]["loops"]["2300"][key] for key in ("usage", "under")},
            {"usage": "situational", "under": {"2000B": {"usage": "required"}}},
        )
        self.assertEqual((transaction_set["package"]["format"], guide["package"]["format"]), (5, 5))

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
        text = (self.folder / "out/oxedi/guide/005010/998/X998A1.json").read_text()
        self.assertIn('\n  "spec": {\n  "version": {"segment": "GS", "element": 7},\n  "loops": {\n', text)
        run(self.folder / "plain")
        for name in ("oxedi/dictionary/005010.json", "oxedi/transaction-set/005010/998.json"):
            self.assertEqual((self.folder / "out" / name).read_text(), (self.folder / "plain" / name).read_text())
        refused = run(self.folder / "none", "--supplement", str(supplement(self.folder, reason="  ")))
        self.assertEqual(refused.returncode, 2)
        self.assertIn("supplement.json · entry 1 gives no reason · say in", refused.stderr)

    def test_a_supplement_for_a_package_not_generated_is_an_error(self):
        result = run(self.folder / "out", "--supplement", str(supplement(self.folder, package="oxedi/guide/005010/998/X999A1")))
        self.assertEqual(result.returncode, 2)
        self.assertIn('entry 1: "oxedi/guide/005010/998/X999A1" is not a generated package', result.stderr)

    def test_an_envelope_that_is_refused_exits_two_and_writes_nothing(self):
        dictionary = ROOT / "crates/oxedi_core/specs/oxedi/dictionary/005010.json"
        result = run(self.folder / "out", "--envelope", str(dictionary))
        self.assertEqual(result.returncode, 2)
        self.assertEqual(
            result.stderr,
            f'error: envelope {dictionary} · its layers are ["dictionary"], so it is not an envelope package '
            '· give an oxedi envelope package, layers ["envelope"]\n',
        )
        self.assertFalse((self.folder / "out").exists())

    def test_a_blocks_package_of_another_release_is_refused(self):
        blocks = self.blocks_file(id="oxedi/blocks/004010")
        result = run(self.folder / "out", "--blocks", str(blocks))
        self.assertEqual(result.returncode, 2)
        self.assertEqual(
            result.stderr,
            f'error: blocks {blocks} · its id "oxedi/blocks/004010" is release 004010 and the map is release 005010 '
            "· give the blocks package of the map's release\n",
        )
        self.assertFalse((self.folder / "out").exists())

    def test_a_blocks_file_that_is_not_a_blocks_package_is_refused(self):
        dictionary = ROOT / "crates/oxedi_core/specs/oxedi/dictionary/005010.json"
        result = run(self.folder / "out", "--blocks", str(dictionary))
        self.assertEqual(result.returncode, 2)
        self.assertEqual(
            result.stderr,
            f'error: blocks {dictionary} · its id "oxedi/dictionary/005010" is of layer "dictionary", not "blocks" '
            "· give an oxedi blocks package, id oxedi/blocks/<release>\n",
        )
        self.assertFalse((self.folder / "out").exists())

    def blocks_file(self, **header):
        path = self.folder / "blocks.json"
        path.write_text(json.dumps({"package": {"id": "oxedi/blocks/005010", "layers": ["blocks"], **header}}))
        return path

    def test_a_segment_two_blocks_hold_a_form_of_is_refused_and_nothing_is_written(self):
        path = self.folder / "blocks.json"
        header = {"id": "oxedi/blocks/005010", "layers": ["blocks"]}
        blocks = {"party": {"forms": {"NM1": {}}}, "person": {"forms": {"NM1": {}}}}
        path.write_text(json.dumps({"package": header, "spec": {"blocks": blocks}}))
        result = run(self.folder / "out", "--blocks", str(path))
        self.assertEqual(result.returncode, 2)
        self.assertIn("the segment NM1 is a form of the blocks party and person", result.stderr)
        self.assertFalse((self.folder / "out").exists())

    def test_a_blocks_id_of_the_wrong_shape_is_refused_with_its_shape(self):
        blocks = self.blocks_file(id="oxedi/blocks/005010/835")
        result = run(self.folder / "out", "--blocks", str(blocks))
        self.assertEqual(result.returncode, 2)
        self.assertEqual(
            result.stderr,
            f'error: blocks {blocks} · its id "oxedi/blocks/005010/835" is not <author>/blocks/<release> '
            "· give an oxedi blocks package, id oxedi/blocks/<release>\n",
        )

    def test_a_blocks_file_with_other_layers_is_refused(self):
        blocks = self.blocks_file(layers=["dictionary"])
        result = run(self.folder / "out", "--blocks", str(blocks))
        self.assertEqual(result.returncode, 2)
        self.assertEqual(
            result.stderr,
            f'error: blocks {blocks} · its layers are ["dictionary"], so it is not a blocks package '
            '· give an oxedi blocks package, layers ["blocks"]\n',
        )

    def test_a_blocks_id_that_is_not_valid_names_the_file(self):
        blocks = self.blocks_file(id="Bad Author/blocks/005010")
        result = run(self.folder / "out", "--blocks", str(blocks))
        self.assertEqual(result.returncode, 2)
        self.assertRegex(result.stderr, rf"^error: blocks {blocks} · its id \"Bad Author/blocks/005010\" is not valid: ")

    def test_a_blocks_package_is_the_base_of_the_written_transaction_set(self):
        blocks = ROOT / "crates/oxedi_core/specs/oxedi/blocks/005010.json"
        result = run(self.folder / "out", "--blocks", str(blocks))
        self.assertEqual(result.returncode, 0, result.stderr)
        header = json.loads((self.folder / "out/oxedi/transaction-set/005010/998.json").read_text())["package"]
        self.assertEqual((header["format"], header["bases"]), (7, ["oxedi/blocks/005010"]))

    def test_a_write_that_fails_names_the_path_and_what_to_do(self):
        blocked = self.folder / "out"
        blocked.write_text("a file, not a folder")
        result = run(blocked)
        self.assertEqual(result.returncode, 2)
        self.assertRegex(result.stderr, r"^error: out .*oxedi/dictionary/005010\.json · it cannot be written \(.*\) · give a writable folder\n$")

    def variant(self, *replacements):
        """A copy of the maps folder with `qualified.xml` also given as `copy.xml`, each pair replaced."""
        folder = self.folder / "maps"
        shutil.copytree(MAPS, folder)
        text = (MAPS / "qualified.xml").read_text()
        for before, after in replacements:
            self.assertIn(before, text)
            text = text.replace(before, after)
        (folder / "copy.xml").write_text(text)
        return folder

    def run_both(self, folder, out):
        command = [sys.executable, "-B", "-m", "tools.packages", "--maps", str(folder), "--map", "qualified.xml", "--map", "copy.xml", "--out", str(out)]
        return subprocess.run(command, cwd=ROOT, capture_output=True, text=True, check=False)

    def test_two_maps_of_one_transaction_set_write_it_once(self):
        folder = self.variant(("005010X998A1", "005010X998A2"))
        result = self.run_both(folder, self.folder / "out")
        self.assertEqual(result.returncode, 0, result.stderr)
        written = sorted(str(p.relative_to(self.folder / "out")) for p in (self.folder / "out").rglob("*.json"))
        self.assertEqual(
            written,
            [
                "oxedi/dictionary/005010.json",
                "oxedi/guide/005010/998/X998A1.json",
                "oxedi/guide/005010/998/X998A2.json",
                "oxedi/transaction-set/005010/998.json",
            ],
        )

    def test_a_later_map_whose_transaction_set_differs_writes_its_own_under_its_guide(self):
        folder = self.variant(("005010X998A1", "005010X998A2"), ("<name>Line Name</name>", "<name>Row Name</name>"))
        result = self.run_both(folder, self.folder / "out")
        self.assertEqual(result.returncode, 0, result.stderr)
        out = self.folder / "out"
        own = json.loads((out / "oxedi/transaction-set/005010/998/X998A2.json").read_text())
        self.assertEqual(own["package"]["id"], "oxedi/transaction-set/005010/998/X998A2")
        self.assertIn("row_name", json.dumps(own))
        bases = lambda guide: json.loads((out / f"oxedi/guide/005010/998/{guide}.json").read_text())["package"]["bases"]
        self.assertEqual(bases("X998A1"), ["oxedi/transaction-set/005010/998"])
        self.assertEqual(bases("X998A2"), ["oxedi/transaction-set/005010/998/X998A2"])
        run(self.folder / "alone")
        for name in ("oxedi/transaction-set/005010/998.json", "oxedi/guide/005010/998/X998A1.json"):
            self.assertEqual((out / name).read_text(), (self.folder / "alone" / name).read_text())

    def test_two_maps_giving_one_guide_differently_are_refused_at_the_first_difference(self):
        folder = self.variant(("<name>Line Name</name>", "<name>Row Name</name>"))
        result = self.run_both(folder, self.folder / "out")
        self.assertEqual(result.returncode, 2)
        self.assertEqual(
            result.stderr,
            "error: package oxedi/guide/005010/998/X998A1 · the maps qualified.xml and copy.xml both give it and they differ "
            'at line 6:     "bases": ["oxedi/transaction-set/005010/998"] against     "bases": ["oxedi/transaction-set/005010/998/X998A1"] '
            "· give one of these maps per run, and run the tool once more for the other\n",
        )
        self.assertFalse((self.folder / "out").exists())

    def test_the_same_map_given_twice_writes_its_packages_once(self):
        result = run(self.folder / "out", "--map", "qualified.xml")
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertTrue(result.stdout.splitlines()[-1].startswith("3 packages written"), result.stdout)

    def test_a_supplement_with_a_wrong_kind_of_value_is_refused(self):
        result = run(self.folder / "out", "--supplement", str(supplement(self.folder, patch=[1])))
        self.assertEqual(result.returncode, 2)
        self.assertIn(
            'supplement.json · entry 1 holds a "patch" that is not an object with a key '
            "· give the merge patch as an object with at least one key",
            result.stderr,
        )


if __name__ == "__main__":
    unittest.main()
