import json
import pathlib
import tempfile
import unittest

from tools.packages.envelope import read_envelope
from tools.packages.model import Narrowing, PackageError
from tools.packages.tests.test_guide import loop, narrowed
from tools.packages.guide import guide
from tools.packages.dictionary import dictionary
from tools.packages.maps.codes import read_code_sets
from tools.packages.maps.dataele import read_data_elements
from tools.packages.maps.reader import read_map

DATA = pathlib.Path(__file__).parent / "data"
MAPS = pathlib.Path(__file__).parent / "maps"
TINY = DATA / "tiny_envelope.json"


def guided(envelope):
    """The guide of small.xml over its own dictionary, given `envelope`."""
    model = read_map(MAPS / "small.xml")
    base, _ = dictionary([model], read_data_elements(MAPS / "dataele.xml"))
    package, _ = guide(model, base, read_code_sets(MAPS / "codes.xml"), envelope)
    return package


HEADER = {"format": 3, "id": "oxedi/envelope/005010", "layers": ["envelope"], "bases": []}


def refusal(content):
    """The refusal of a file holding `content`, its path written FILE."""
    with tempfile.TemporaryDirectory() as folder:
        path = pathlib.Path(folder) / "envelope.json"
        path.write_bytes(content if isinstance(content, bytes) else content.encode())
        with unittest.TestCase().assertRaises(PackageError) as raised:
            read_envelope(path)
    return str(raised.exception).replace(str(path), "FILE")


def package(segments, **header):
    return json.dumps({"package": {**HEADER, **header}, "spec": {"segments": segments}})


class EnvelopeTest(unittest.TestCase):
    def test_a_guide_does_not_repeat_the_envelope(self):
        package = guided(read_envelope(TINY))
        self.assertEqual(narrowed(package, "GS"), (Narrowing(8, False, ("005010X999A1",), ()),))
        self.assertEqual(narrowed(package, "ST"), (Narrowing(1, False, ("999",), ()),))

    def test_a_segment_the_envelope_states_whole_is_left_out(self):
        envelope = dict(read_envelope(TINY))
        envelope["ST"] = (Narrowing(1, True, ("999",), ()),)
        self.assertNotIn("ST", [said.segment for said in guided(envelope).spec.segments])

    def test_without_an_envelope_every_entry_is_written(self):
        package = guided({})
        self.assertEqual(narrowed(package, "GS"), (Narrowing(8, True, ("005010X999A1",), ()),))
        self.assertEqual(narrowed(package, "ST"), (Narrowing(1, True, ("999",), ()),))

    def test_an_envelope_is_read_as_narrowings(self):
        self.assertEqual(
            read_envelope(TINY)["GS"], (Narrowing(1, True, (), ()), Narrowing(8, True, (), ()))
        )
        self.assertEqual(read_envelope(TINY)["ST"][1], Narrowing(3, False, (), ()))

    def test_an_occurrence_still_narrows_beyond_the_whole_segment(self):
        package = guided({"N1": (Narrowing(1, True, (), ()),)})
        self.assertNotIn("N1", [said.segment for said in package.spec.segments])
        self.assertEqual(loop(package, "1000A").occurrences[0].elements, (Narrowing(1, False, ("AA", "BB"), ()),))

    def test_a_file_that_is_not_a_full_envelope_package_is_refused(self):
        give = "give an oxedi envelope package"
        cases = [
            (
                package({}, bases=["oxedi/envelope/005010"]),
                "it has bases (oxedi/envelope/005010) · give a full envelope package, one with no bases",
            ),
            (package({}, bases="oxedi/envelope/005010"), f'"package/bases" is a text, not a list · {give}'),
            (
                package({}, layers=["dictionary"], id="oxedi/dictionary/005010"),
                f'its layers are ["dictionary"], so it is not an envelope package · {give}, layers ["envelope"]',
            ),
            (
                package({}, id="oxedi/guide/005010/835/X221A1"),
                f'its id "oxedi/guide/005010/835/X221A1" is not an envelope package\'s · {give}, id oxedi/envelope/<release>',
            ),
            (json.dumps({"spec": {"segments": {}}}), f'it holds no "package" · {give}'),
            (json.dumps({"package": HEADER, "spec": {}}), f'it holds no "spec/segments" · {give}'),
            ("[]", f"it is a list, not an object · {give}"),
        ]
        for content, text in cases:
            with self.subTest(text=text):
                self.assertEqual(refusal(content), f"envelope FILE · {text}")

    def test_an_entry_not_written_as_an_envelope_writes_it_is_refused(self):
        give, digits = "give an oxedi envelope package", "is not keyed by a 1-based position written in digits with no leading zero"
        cases = [
            ({"GS": 5}, f'"spec/segments/GS" is an integer, not an object · {give}'),
            ({"GS": {"elements": [1]}}, f'"spec/segments/GS/elements" is a list, not an object · {give}'),
            ({"GS": {"syntax": []}}, f'it holds no "spec/segments/GS/elements" · {give}'),
            ({"GS": {"elements": {"a": {}}}}, f'"spec/segments/GS/elements/a" {digits} · {give}'),
            ({"GS": {"elements": {"01": {}}}}, f'"spec/segments/GS/elements/01" {digits} · {give}'),
            (
                {"GS": {"elements": {"1": {"composite": {"x": {}}}}}},
                f'"spec/segments/GS/elements/1/composite/x" {digits} · {give}',
            ),
            (
                {"GS": {"elements": {"1": {"usage": "Required"}}}},
                f'"spec/segments/GS/elements/1/usage" is "Required", not one of "required", "situational" · {give}',
            ),
            (
                {"GS": {"elements": {"1": {"usage": 5}}}},
                f'"spec/segments/GS/elements/1/usage" is 5, not one of "required", "situational" · {give}',
            ),
            (
                {"GS": {"elements": {"1": {"codes": "HP"}}}},
                f'"spec/segments/GS/elements/1/codes" is a text, not a list of texts · {give}',
            ),
        ]
        for segments, text in cases:
            with self.subTest(text=text):
                self.assertEqual(refusal(package(segments)), f"envelope FILE · {text}")

    def test_a_file_that_cannot_be_read_or_is_not_json_is_refused(self):
        self.assertRegex(refusal("{"), r"^envelope FILE · it is not JSON \(.+\) · give an oxedi envelope package$")
        self.assertEqual(
            refusal(b"\xff\xfe{}"),
            "envelope FILE · it is not UTF-8 text (invalid start byte at byte 0) · give an oxedi envelope package",
        )
        with self.assertRaises(PackageError) as raised:
            read_envelope(DATA / "missing.json")
        self.assertEqual(
            str(raised.exception),
            f"envelope {DATA / 'missing.json'} · it cannot be read (No such file or directory) "
            "· give an oxedi envelope package",
        )
