import dataclasses
import json
import pathlib
import unittest

from tools.packages.dictionary import dictionary
from tools.packages.emit import emit
from tools.packages.findings import Finding, FindingKind
from tools.packages.guide import guide
from tools.packages.maps.codes import read_code_sets
from tools.packages.maps.dataele import read_data_elements
from tools.packages.maps.model import Bounded, Unbounded
from tools.packages.maps.reader import read_map
from tools.packages.model import GuideOccurrence, GuideUsage, Narrowing

MAPS = pathlib.Path(__file__).parent / "maps"
REQUIRED, SITUATIONAL = GuideUsage.REQUIRED, GuideUsage.SITUATIONAL


def generated(name="qualified.xml", without=""):
    """The guide of map `name` over its own dictionary, the segment `without` given no element
    there."""
    model = read_map(MAPS / name)
    base, _ = dictionary([model], read_data_elements(MAPS / "dataele.xml"))
    segments = tuple(dataclasses.replace(s, elements=()) if s.id == without else s for s in base.spec.segments)
    base = dataclasses.replace(base, spec=dataclasses.replace(base.spec, segments=segments))
    return guide(model, base, read_code_sets(MAPS / "codes.xml"))


def narrowed(package, segment):
    return next(said.elements for said in package.spec.segments if said.segment == segment)


def loop(package, name):
    return next(written for written in package.spec.loops if written.name == name)


def occurrence(occurrences, name):
    return next(said for said in occurrences if said.name == name)


class GuideTest(unittest.TestCase):
    def test_usage_and_repeat_are_written_per_loop_and_occurrence(self):
        package, _ = generated()
        self.assertEqual(
            [(said.name, said.usage, said.max) for said in package.spec.loops],
            [("1000A", REQUIRED, Bounded(1)), ("2000", SITUATIONAL, Unbounded()), ("2100", SITUATIONAL, Bounded(5))],
        )
        self.assertEqual(
            occurrence(package.spec.transaction, "beginning"), GuideOccurrence("beginning", REQUIRED, Bounded(1))
        )
        self.assertEqual(
            occurrence(loop(package, "2000").occurrences, "line_date"), GuideOccurrence("line_date", SITUATIONAL, Bounded(2))
        )
        self.assertEqual(str(package.header.id), "oxedi/guide/005010/998/X998A1")
        self.assertEqual([str(base) for base in package.header.bases], ["oxedi/transaction-set/005010/998"])

    def test_an_unbounded_repeat_writes_no_max(self):
        package, _ = generated()
        loops = json.loads(emit(package.header, package.spec))["spec"]["loops"]
        self.assertEqual(loops["2000"]["usage"], "situational")
        self.assertNotIn("max", loops["2000"])
        self.assertEqual(loops["2100"]["max"], 5)
        self.assertEqual(loops["1000A"]["occurrences"]["technical_contact"], {"usage": "required"})
        self.assertEqual(loops["1000A"]["occurrences"]["business_contact"], {"usage": "situational", "max": 1})

    def test_a_place_the_map_does_not_use_is_not_written(self):
        package, _ = generated()
        self.assertEqual(
            [said.name for said in package.spec.transaction],
            ["beginning", "sender_reference", "version_reference", "production_date"],
        )

    def test_a_segment_takes_the_codes_of_all_its_places(self):
        package, _ = generated()
        self.assertEqual(narrowed(package, "REF"), (Narrowing(1, True, ("EV", "F2"), ()), Narrowing(2, True, (), ())))
        self.assertEqual(narrowed(package, "DTM"), (Narrowing(1, True, ("150", "151", "405"), ()),))
        self.assertEqual(
            [said.segment for said in package.spec.segments], ["GS", "ST", "BGN", "REF", "DTM", "N1", "PER", "SVC"]
        )
        self.assertEqual(narrowed(package, "GS"), (Narrowing(8, True, ("005010X998A1",), ()),))

    def test_a_place_that_does_not_use_an_element_neither_requires_nor_codes_it(self):
        package, _ = generated()
        self.assertEqual(narrowed(package, "N1"), (Narrowing(1, True, ("PE", "PR"), ()), Narrowing(3, False, ("XV",), ())))

    def test_a_composite_narrows_its_components(self):
        package, _ = generated()
        parts = (Narrowing(1, True, ("AD", "HC"), ()), Narrowing(2, True, (), ()))
        self.assertEqual(narrowed(package, "SVC"), (Narrowing(1, True, (), parts),))

    def test_a_code_set_the_code_set_file_lacks_is_reported(self):
        _, findings = generated()
        detail = 'names code set "planets", which the code set file does not hold; its codes are left open'
        self.assertEqual(findings, (Finding(FindingKind.UNKNOWN_CODE_SET, ("N1", "N102"), detail),))

    def test_an_element_the_dictionary_does_not_define_is_not_narrowed(self):
        package, findings = generated(without="BGN")
        self.assertNotIn("BGN", [said.segment for said in package.spec.segments])
        detail = "the dictionary does not define it, so the guide does not narrow it"
        self.assertIn(Finding(FindingKind.NARROWS_AN_UNDEFINED_ELEMENT, ("BGN", "01"), detail), findings)
