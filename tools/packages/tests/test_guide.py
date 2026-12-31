import dataclasses
import json
import pathlib
import tempfile
import unittest

from tools.packages.dictionary import dictionary
from tools.packages.emit import emit
from tools.packages.findings import Finding, FindingKind
from tools.packages.guide import guide
from tools.packages.maps.codes import read_code_sets
from tools.packages.maps.dataele import read_data_elements
from tools.packages.maps.model import Bounded, Unbounded, Usage
from tools.packages.maps.reader import read_map
from tools.packages.model import GuideOccurrence, GuideUnder, GuideUsage, Narrowing, Qualifier, Selector

MAPS = pathlib.Path(__file__).parent / "maps"
REQUIRED, SITUATIONAL = GuideUsage.REQUIRED, GuideUsage.SITUATIONAL


def changed(segment, without, numeric):
    if segment.id == without:
        return dataclasses.replace(segment, elements=())
    if segment.id == numeric:
        return dataclasses.replace(segment, elements=tuple(dataclasses.replace(e, type="N0") for e in segment.elements))
    return segment


def generated(name="qualified.xml", without="", numeric=""):
    """The guide of map `name` over its own dictionary, the segment `without` given no element
    there and the elements of the segment `numeric` typed as numbers."""
    return guided(read_map(MAPS / name), without, numeric)


def guided(model, without="", numeric=""):
    """The same for a map already read."""
    base, _ = dictionary([model], read_data_elements(MAPS / "dataele.xml"))
    segments = tuple(changed(s, without, numeric) for s in base.spec.segments)
    base = dataclasses.replace(base, spec=dataclasses.replace(base.spec, segments=segments))
    return guide(model, base, read_code_sets(MAPS / "codes.xml"), {})


def narrowed(package, segment):
    return next(said.elements for said in package.spec.segments if said.segment == segment)


def loop(package, name):
    return next(written for written in package.spec.loops if written.name == name)


def occurrence(occurrences, name):
    return next(said for said in occurrences if said.name == name)


def under_b(model, **values):
    """`model` with the loop 2300 under 2000B given `values`."""

    def edit(node):
        loops = tuple(edit(child) for child in node.loops)
        if node.xid == "2000B":
            loops = tuple(dataclasses.replace(child, **values) for child in loops)
        return dataclasses.replace(node, loops=loops)

    return dataclasses.replace(model, root=edit(model.root))


class GuideTest(unittest.TestCase):
    def test_gs08_selects_the_guide_when_the_map_gives_it_the_guides_own_id(self):
        model = read_map(MAPS / "qualified.xml")
        self.assertEqual(guided(model)[0].spec.version, Selector("GS", 8))
        other = dataclasses.replace(model, guide="005010X997")
        self.assertIsNone(guided(other)[0].spec.version)

    def test_a_loop_under_two_parents_says_under_the_second_what_differs(self):
        package, findings = generated("twice_nested.xml")
        claim = loop(package, "2300")
        self.assertEqual((claim.usage, claim.max, claim.under), (SITUATIONAL, Bounded(100), (GuideUnder("2000B", REQUIRED, None),)))
        self.assertEqual(package.header.format, 5)
        self.assertEqual(loop(package, "2000B").under, ())
        self.assertNotIn(FindingKind.LOOP_UNDER_TWO_PARENTS, [finding.kind for finding in findings])

    def test_under_says_only_what_differs_and_a_guide_without_it_keeps_its_format(self):
        model = read_map(MAPS / "twice_nested.xml")
        same, _ = guided(under_b(model, usage=Usage.SITUATIONAL))
        self.assertEqual((loop(same, "2300").under, same.header.format), ((), 2))
        fewer, _ = guided(under_b(model, usage=Usage.SITUATIONAL, repeat=Bounded(5)))
        self.assertEqual(loop(fewer, "2300").under, (GuideUnder("2000B", None, Bounded(5)),))
        both, _ = guided(under_b(model, repeat=Bounded(5)))
        self.assertEqual(loop(both, "2300").under, (GuideUnder("2000B", REQUIRED, Bounded(5)),))

    def test_usage_and_repeat_are_written_per_loop_and_occurrence(self):
        package, _ = generated()
        self.assertEqual(
            [(said.name, said.usage, said.max) for said in package.spec.loops],
            [("1000A", REQUIRED, Bounded(1)), ("2000", SITUATIONAL, Unbounded()), ("2100", SITUATIONAL, Bounded(5))],
        )
        self.assertEqual(
            occurrence(package.spec.transaction, "beginning"), GuideOccurrence("beginning", REQUIRED, Bounded(1), None, ())
        )
        self.assertEqual(
            occurrence(loop(package, "2000").occurrences, "line_date"),
            GuideOccurrence(
                "line_date", SITUATIONAL, Bounded(2), None, (Narrowing(1, False, ("150", "151"), ()), Narrowing(2, True, (), ()))
            ),
        )
        self.assertEqual(str(package.header.id), "oxedi/guide/005010/998/X998A1")
        self.assertEqual([str(base) for base in package.header.bases], ["oxedi/transaction-set/005010/998"])

    def test_an_unbounded_repeat_writes_no_max(self):
        package, _ = generated()
        loops = json.loads(emit(package.header, package.spec))["spec"]["loops"]
        self.assertEqual(loops["2000"]["usage"], "situational")
        self.assertNotIn("max", loops["2000"])
        self.assertEqual(loops["2100"]["max"], 5)
        self.assertEqual(loops["2000"]["occurrences"]["service"], {"usage": "required"})
        self.assertEqual(loops["transaction"]["occurrences"]["beginning"], {"usage": "required", "max": 1})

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
            [said.segment for said in package.spec.segments], ["GS", "ST", "BGN", "REF", "DTM", "N1", "PER", "SVC", "TRN", "HI", "AMT"]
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
        self.assertIn(Finding(FindingKind.UNKNOWN_CODE_SET, ("N1", "N102"), detail), findings)

    def test_an_element_the_dictionary_does_not_define_is_not_narrowed(self):
        package, findings = generated(without="BGN")
        self.assertNotIn("BGN", [said.segment for said in package.spec.segments])
        detail = "the dictionary does not define it, so the guide does not narrow it"
        undefined = [finding for finding in findings if finding.kind is FindingKind.NARROWS_AN_UNDEFINED_ELEMENT]
        self.assertEqual(undefined, [Finding(FindingKind.NARROWS_AN_UNDEFINED_ELEMENT, ("BGN", "01"), detail)])

    def test_places_of_one_segment_are_told_apart_by_their_codes(self):
        package, _ = generated()
        said = {o.name: (o.qualifier, o.elements) for o in package.spec.transaction}
        self.assertEqual(said["sender_reference"], (Qualifier(1, None, ("EV",)), ()))
        self.assertEqual(said["version_reference"], (Qualifier(1, None, ("F2",)), ()))

    def test_a_single_place_narrows_codes_in_its_elements(self):
        package, _ = generated()
        self.assertEqual(
            occurrence(package.spec.transaction, "production_date").elements, (Narrowing(1, False, ("405",), ()),)
        )
        payer = occurrence(loop(package, "1000A").occurrences, "payer_name")
        self.assertEqual((payer.qualifier, payer.elements), (None, (Narrowing(1, False, ("PR",), ()), Narrowing(2, True, (), ()))))

    def test_nothing_is_written_where_the_place_equals_the_dictionary(self):
        package, _ = generated()
        self.assertEqual(occurrence(package.spec.transaction, "beginning").elements, ())
        self.assertEqual(occurrence(loop(package, "2000").occurrences, "service").elements, ())
        self.assertEqual(occurrence(loop(package, "2100").occurrences, "detail_name").elements, ())

    def test_places_whose_codes_overlap_are_reported(self):
        package, findings = generated()
        detail = (
            "PER01 lists CX at more than one of business_contact, technical_contact; written without a qualifier, "
            "so the core refuses the loop until a qualifier tells them apart"
        )
        where = ("GS_LOOP", "ST_LOOP", "HEADER", "1000A", "PER")
        self.assertIn(Finding(FindingKind.QUALIFIER_OVERLAPS, where, detail), findings)
        contact = occurrence(loop(package, "1000A").occurrences, "business_contact")
        self.assertEqual((contact.qualifier, contact.elements), (None, (Narrowing(1, False, ("CX", "IC"), ()),)))

    def test_places_at_one_position_keep_each_shared_code_at_the_first(self):
        text = (MAPS / "qualified.xml").read_text()
        moved = "<name>Technical Contact</name><usage>R</usage><pos>1000</pos>"
        self.assertIn(moved.replace("1000", "1100"), text)
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "one_position.xml"
            path.write_text(text.replace(moved.replace("1000", "1100"), moved))
            package, findings = guided(read_map(path))
        said = {o.name: (o.qualifier, o.elements) for o in loop(package, "1000A").occurrences}
        self.assertEqual(said["business_contact"], (Qualifier(1, None, ("CX", "IC")), ()))
        self.assertEqual(said["technical_contact"], (Qualifier(1, None, ("BL",)), ()))
        detail = (
            "PER01 lists CX at more than one of business_contact, technical_contact, all at one position; each code "
            "is the qualifier of the first that lists it, as pyx12 reads a segment at the first place it fits"
        )
        where = ("GS_LOOP", "ST_LOOP", "HEADER", "1000A", "PER")
        self.assertIn(Finding(FindingKind.QUALIFIER_OVERLAPS, where, detail), findings)

    def test_places_no_element_lists_codes_for_are_reported(self):
        _, findings = generated()
        detail = (
            "no element of AMT lists codes at every one of amount, other_amount; written without a qualifier, "
            "so the core refuses the loop until a qualifier tells them apart"
        )
        where = ("GS_LOOP", "ST_LOOP", "DETAIL", "2000", "2100", "AMT")
        self.assertIn(Finding(FindingKind.QUALIFIER_OVERLAPS, where, detail), findings)

    def test_places_no_element_tells_apart_are_told_apart_by_a_component(self):
        package, findings = generated()
        said = {o.name: (o.qualifier, o.elements) for o in loop(package, "2100").occurrences}
        self.assertEqual(said["diagnosis"], (Qualifier(1, 1, ("ABK", "BK")), ()))
        self.assertEqual(said["condition"], (Qualifier(1, 1, ("BG",)), ()))
        self.assertNotIn(("GS_LOOP", "ST_LOOP", "DETAIL", "2000", "2100", "HI"), [finding.where for finding in findings])
        loops = json.loads(emit(package.header, package.spec))["spec"]["loops"]
        self.assertEqual(
            loops["2100"]["occurrences"]["condition"],
            {"usage": "situational", "max": 1, "qualifier": {"element": 1, "component": 1, "codes": ["BG"]}},
        )

    def test_a_qualifier_every_place_requires_is_preferred(self):
        package, _ = generated()
        said = {o.name: o.qualifier for o in loop(package, "2000").occurrences}
        self.assertEqual(said["line_trace"], Qualifier(2, None, ("XX",)))
        self.assertEqual(said["line_other_trace"], Qualifier(2, None, ("YY",)))

    def test_places_whose_component_codes_overlap_are_reported(self):
        _, findings = generated()
        detail = (
            "HI01-01 lists BK at more than one of line_diagnosis, line_other_diagnosis; written without a qualifier, "
            "so the core refuses the loop until a qualifier tells them apart"
        )
        where = ("GS_LOOP", "ST_LOOP", "DETAIL", "2000", "HI")
        self.assertIn(Finding(FindingKind.QUALIFIER_OVERLAPS, where, detail), findings)

    def test_codes_on_a_number_are_left_open_and_reported_once(self):
        package, findings = generated(numeric="DTM")
        self.assertEqual(narrowed(package, "DTM"), (Narrowing(1, True, (), ()),))
        self.assertEqual(occurrence(package.spec.transaction, "production_date").elements, ())
        self.assertEqual(occurrence(loop(package, "2000").occurrences, "line_date").elements, (Narrowing(2, True, (), ()),))
        detail = "lists 150, 151, 405 on a number, which the core does not allow; left open"
        numbers = [finding for finding in findings if finding.kind is FindingKind.CODES_ON_A_NUMBER]
        self.assertEqual(numbers, [Finding(FindingKind.CODES_ON_A_NUMBER, ("DTM", "01"), detail)])
