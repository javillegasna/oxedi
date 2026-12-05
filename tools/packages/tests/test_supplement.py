import json
import pathlib
import tempfile
import unittest

from tools.packages.emit import package_value
from tools.packages.model import Header, PackageError, PackageId
from tools.packages.render import GUIDE, render
from tools.packages.supplement import Supplement, apply, read_supplements
from tools.packages.tests.test_emit import HEADER as DICTIONARY_HEADER
from tools.packages.tests.test_emit import tiny, tiny_guide

GUIDE_ID = "oxedi/guide/005010/835/X221A1"
HEADER = Header(
    2,
    PackageId("oxedi", "guide", "005010", "835", "X221A1"),
    ("guide",),
    (PackageId("oxedi", "transaction-set", "005010", "835", None),),
)
WHERE = "supplement s.json"
BALANCING = {
    "transaction_balance": {
        "sum": [{"occurrence": "provider_adjustment", "elements": [4], "sign": "-"}],
        "per": "transaction",
        "target": [{"occurrence": "financial_information", "elements": [2]}],
    }
}


def entry(patch, number=1):
    return Supplement(number, GUIDE_ID, "no map holds it", patch)


def refusal(call):
    with unittest.TestCase().assertRaises(PackageError) as raised:
        call()
    return str(raised.exception)


class SupplementTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.path = pathlib.Path(folder.name) / "s.json"
        self.value = package_value(HEADER, tiny_guide())

    def read(self, entries):
        self.path.write_text(json.dumps(entries))
        return read_supplements(self.path)

    def refused(self, content):
        """The refusal of a supplement file holding `content`, bytes as they are and any other value
        as JSON, its path written s.json."""
        self.path.write_bytes(content if isinstance(content, bytes) else json.dumps(content).encode())
        return refusal(lambda: read_supplements(self.path)).replace(str(self.path), "s.json")

    def test_a_supplemented_package_is_written_in_the_built_in_layout(self):
        patch = {"balancing": BALANCING, "version": {"segment": "GS", "element": 8}}
        lines = render(apply(self.value, entry(patch), WHERE), GUIDE).splitlines()
        spec = lines.index('  "spec": {')
        self.assertEqual(lines[spec + 1 : spec + 3], ['  "version": {"segment": "GS", "element": 8},', '  "loops": {'])
        self.assertEqual(
            lines[-14:],
            [
                "  },",
                '  "balancing": {',
                '    "transaction_balance": {',
                '      "per": "transaction",',
                '      "target": [',
                '        {"occurrence": "financial_information", "elements": [2]}',
                "      ],",
                '      "sum": [',
                '        {"occurrence": "provider_adjustment", "elements": [4], "sign": "-"}',
                "      ]",
                "    }",
                "  }",
                "}",
                "}",
            ],
        )

    def test_a_patch_key_that_changes_nothing_is_refused(self):
        held = refusal(lambda: apply(self.value, entry({"loops": {"1000A": {"usage": "required"}}}), WHERE))
        self.assertEqual(
            held,
            f'supplement s.json · entry 1 for {GUIDE_ID}: "loops/1000A/usage" changes nothing, the package '
            'already holds "required" · remove it from the patch, or the entry when nothing is left',
        )
        absent = refusal(lambda: apply(self.value, entry({"loops": {"1000A": {"repeat": None}}}), WHERE))
        self.assertEqual(
            absent,
            f'supplement s.json · entry 1 for {GUIDE_ID}: "loops/1000A/repeat" changes nothing, the package '
            'holds no "repeat" · remove it from the patch, or the entry when nothing is left',
        )

    def test_an_empty_object_changes_nothing_and_is_refused(self):
        self.assertEqual(
            refusal(lambda: apply(self.value, entry({"loops": {"1000A": {}}}), WHERE)),
            f'supplement s.json · entry 1 for {GUIDE_ID}: "loops/1000A" changes nothing, it is an empty object '
            "· remove it from the patch, or the entry when nothing is left",
        )
        empty = {"package": GUIDE_ID, "reason": "no map holds it", "patch": {}}
        self.assertEqual(
            self.refused([empty]),
            'supplement s.json · entry 1 holds a "patch" that is not an object with a key '
            "· give the merge patch as an object with at least one key",
        )

    def test_an_entry_that_repeats_an_earlier_one_is_refused_without_blaming_the_maps(self):
        version = entry({"version": {"segment": "GS", "element": 8}})
        again = Supplement(2, GUIDE_ID, "again", version.patch)
        message = refusal(lambda: apply(apply(self.value, version, WHERE), again, WHERE))
        self.assertIn(f'entry 2 for {GUIDE_ID}: "version/segment" changes nothing, the package already holds "GS"', message)

    def test_a_null_that_removes_a_key_and_a_new_value_are_merged(self):
        patch = {"loops": {"1000A": {"max": None, "usage": "situational"}}}
        loop = apply(self.value, entry(patch), WHERE)["spec"]["loops"]["1000A"]
        self.assertEqual((loop["usage"], "max" in loop), ("situational", False))

    def test_a_member_a_removal_leaves_empty_goes_with_it(self):
        patch = {"loops": {"transaction": {"occurrences": {"production_date": {"elements": {"1": {"codes": None}}}}}}}
        held = apply(self.value, entry(patch), WHERE)["spec"]["loops"]["transaction"]["occurrences"]["production_date"]
        self.assertEqual(held, {"usage": "situational", "max": 1})

    def test_entries_apply_in_order_and_each_needs_a_reason(self):
        first = {"package": GUIDE_ID, "reason": "no map holds it", "patch": {"version": {"segment": "GS", "element": 8}}}
        second = {**first, "patch": {"version": {"segment": "ST", "element": 3}}}
        value = self.value
        for supplement in self.read([first, second]):
            value = apply(value, supplement, WHERE)
        self.assertEqual(value["spec"]["version"], {"segment": "ST", "element": 3})
        self.assertEqual(
            self.refused([first, {**second, "reason": "  "}]),
            'supplement s.json · entry 2 gives no reason · say in "reason" why no map holds what the patch writes',
        )

    def test_an_empty_supplement_is_refused(self):
        self.assertEqual(
            self.refused([]),
            'supplement s.json · it holds no entry · give at least one {"package", "reason", "patch"}',
        )

    def test_a_supplement_that_is_not_a_list_is_refused(self):
        self.assertEqual(
            self.refused({"package": GUIDE_ID}),
            'supplement s.json · it is an object, not a list of entries · give a JSON list of {"package", "reason", "patch"}',
        )

    def test_a_supplement_that_cannot_be_read_is_refused_with_the_file_as_given(self):
        give = 'give a JSON list of {"package", "reason", "patch"}'
        self.assertEqual(self.refused(b"\xff\xfe[]"), f"supplement s.json · it is not UTF-8 text (invalid start byte at byte 0) · {give}")
        self.assertRegex(self.refused(b"[{"), r'^supplement s\.json · it is not JSON \(.+\) · give a JSON list of \{"package", "reason", "patch"\}$')
        missing = self.path.parent / "missing.json"
        self.assertEqual(
            refusal(lambda: read_supplements(missing)),
            f"supplement {missing} · it cannot be read (No such file or directory) · {give}",
        )

    def test_an_entry_with_other_keys_is_refused(self):
        self.assertEqual(
            self.refused([{"package": GUIDE_ID}]),
            'supplement s.json · the keys of entry 1 are not "package", "reason" and "patch" · write exactly those three keys',
        )

    def faults(self, patch, value=None, package=GUIDE_ID):
        supplement = Supplement(1, package, "no map holds it", patch)
        return refusal(lambda: apply(self.value if value is None else value, supplement, WHERE))

    def test_a_leaf_that_changes_the_kind_of_what_it_replaces_is_refused(self):
        held = "where the package holds"
        cases = [
            ({"loops": {"1000A": {"usage": 1}}}, f'"loops/1000A/usage" gives an integer {held} a text · give a text'),
            ({"loops": {"1000A": {"max": 1.0}}}, f'"loops/1000A/max" gives a fraction {held} an integer · give an integer'),
            ({"loops": {"1000A": "x"}}, f'"loops/1000A" gives a text {held} an object · give an object'),
            ({"loops": {"1000A": {"usage": {"a": 1}}}}, f'"loops/1000A/usage" gives an object {held} a text · give a text'),
        ]
        for patch, text in cases:
            with self.subTest(text=text):
                self.assertEqual(
                    self.faults(patch), f"supplement s.json · entry 1 for {GUIDE_ID}: {text}, as the package holds there"
                )

    def test_a_null_that_removes_no_member_and_a_number_that_is_not_finite_are_refused(self):
        listed = self.faults({"segments": {"N1": {"elements": {"1": {"codes": ["PE", None]}}}}})
        self.assertEqual(
            listed,
            f'supplement s.json · entry 1 for {GUIDE_ID}: "segments/N1/elements/1/codes" holds a null inside a list '
            "· leave the null out: a null only removes a member of an object",
        )
        inside = self.faults({"balancing": {"r": {"per": "2000", "target": [{"occurrence": "a", "sign": None}], "sum": []}}})
        self.assertIn('"balancing/r/target" holds a null inside a list', inside)
        self.assertEqual(
            self.faults({"version": {"segment": "GS", "element": float("nan")}}),
            f'supplement s.json · entry 1 for {GUIDE_ID}: "version/element" holds a number that is not finite '
            "· give a finite number",
        )

    def test_a_new_member_a_map_keys_must_be_whole(self):
        dictionary = package_value(DICTIONARY_HEADER, tiny())
        stub = self.faults({"segments": {"REF": {"elements": {"9": {"name": "x"}}}}}, dictionary, "oxedi/dictionary/005010")
        self.assertEqual(
            stub,
            'supplement s.json · entry 1 for oxedi/dictionary/005010: "segments/REF/elements/9" adds a member that is not '
            'whole, which needs ("max", "min", "name", "type") or ("composite", "name", "type") '
            "· give the whole member, or patch the one the package holds",
        )
        loop = self.faults({"loops": {"9999Z": {"usage": "required"}}})
        self.assertIn('"loops/9999Z" adds a member that is not whole, which needs ("occurrences", "usage")', loop)
        part = {"name": "q", "type": "ID", "min": 2, "max": 3}
        whole = {"segments": {"REF": {"elements": {"4": {"name": "r", "type": "AN", "composite": {"1": part}}}}}}
        added = apply(dictionary, Supplement(1, "oxedi/dictionary/005010", "C040", whole), WHERE)
        self.assertEqual(added["spec"]["segments"]["REF"]["elements"]["4"]["composite"]["1"], part)


if __name__ == "__main__":
    unittest.main()
