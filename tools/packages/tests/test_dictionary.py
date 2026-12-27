import unittest
from dataclasses import replace

from tools.packages.dictionary import dictionary
from tools.packages.maps.dataele import DataElement
from tools.packages.maps.errors import MapError
from tools.packages.maps.model import (
    Bounded,
    ElementPlace,
    LoopKind,
    LoopNode,
    SegmentPlace,
    TransactionMap,
    Unbounded,
    Usage,
)
from tools.packages.findings import Finding, FindingKind
from tools.packages.model import Composite, Hierarchy, PackageError, Simple

DATA = {
    "98": DataElement("98", "Entity Code", "ID", 2, 3),
    "93": DataElement("93", "Name", "AN", 1, 60),
    "66": DataElement("66", "Qualifier", "ID", 1, 2),
    "628": DataElement("628", "Hierarchical ID Number", "AN", 1, 12),
    "734": DataElement("734", "Hierarchical Parent ID Number", "AN", 1, 12),
    "736": DataElement("736", "Hierarchical Child Code", "ID", 1, 1),
}


def element(position, data_element, *, codes=(), external=None, usage=Usage.SITUATIONAL):
    return ElementPlace(
        position, data_element, "Place", usage, codes, external, Bounded(1), (), False, ()
    )


def composite(position, *parts, data_element="C003", name="Procedure"):
    return ElementPlace(
        position, data_element, name, Usage.SITUATIONAL, (), None, Bounded(1), (), True, tuple(parts)
    )


def segment(position, elements, *syntax, name="N1"):
    return SegmentPlace(name, "Name", Usage.REQUIRED, position, Bounded(1), tuple(elements), syntax)


def transaction(source, segments, release="005010", kind=LoopKind.PLAIN):
    loop = LoopNode("1000A", "Loop", kind, Usage.REQUIRED, 100, Bounded(1), tuple(segments), ())
    return TransactionMap("835", release, "005010X221A1", source, "835W1", loop)


def names(package, segment_id):
    found = next(s for s in package.spec.segments if s.id == segment_id)
    return {e.position: e.name for e in found.elements}


class DictionaryTest(unittest.TestCase):
    def test_a_segment_holds_the_union_of_its_places(self):
        first = transaction("a.xml", [segment(100, [element(1, "98")]), segment(200, [element(2, "93")])])
        second = transaction("b.xml", [segment(100, [element(3, "66")])])
        package, findings = dictionary([first, second], DATA)
        self.assertEqual(names(package, "N1"), {1: "entity_code", 2: "name", 3: "qualifier"})
        self.assertEqual(str(package.header.id), "oxedi/dictionary/005010")
        self.assertEqual(findings, ())

    def test_the_dictionary_holds_no_codes(self):
        listed = element(1, "98", codes=("AA", "BB"))
        external = element(2, "93", external="places")
        package, findings = dictionary([transaction("a.xml", [segment(100, [listed, external])])], DATA)
        self.assertEqual(package.spec.segments[0].elements, (Simple(1, "entity_code", "ID", 2, 3), Simple(2, "name", "AN", 1, 60)))
        self.assertEqual(findings, ())

    def test_an_element_that_repeats_states_how_often(self):
        race = replace(element(1, "98"), repeat=Bounded(10))
        procedure = replace(composite(2, element(1, "66")), repeat=Bounded(3))
        package, findings = dictionary([transaction("a.xml", [segment(100, [race, procedure, element(3, "93")])])], DATA)
        self.assertEqual([e.max_repetitions for e in package.spec.segments[0].elements], [10, 3, 1])
        self.assertEqual(package.header.format, 9)
        self.assertEqual(findings, ())

    def test_places_that_repeat_differently_give_the_largest_with_a_finding(self):
        places = [segment(100, [element(1, "98")]), segment(200, [replace(element(1, "98"), repeat=Bounded(9))])]
        package, findings = dictionary([transaction("a.xml", places)], DATA)
        self.assertEqual(package.spec.segments[0].elements[0].max_repetitions, 9)
        detail = "places give the repeats 9, 1; the largest is used, at: a.xml · 1000A/N1, a.xml · 1000A/N1"
        self.assertEqual(findings, (Finding(FindingKind.CONFLICTING_REPETITIONS, ("N1", "01"), detail),))

    def test_an_element_that_repeats_without_a_limit_is_refused(self):
        endless = replace(element(1, "98"), repeat=Unbounded())
        with self.assertRaises(MapError) as raised:
            dictionary([transaction("a.xml", [segment(100, [endless])])], DATA)
        self.assertIn("the element repeats without a limit", str(raised.exception))

    def test_a_dropped_rule_is_a_finding(self):
        places = [segment(100, [element(1, "98"), element(2, "93")], "P0102"), segment(200, [element(1, "98")])]
        package, findings = dictionary([transaction("a.xml", places)], DATA)
        self.assertEqual(package.spec.segments[0].syntax, ())
        self.assertEqual(
            findings,
            (Finding(FindingKind.DROPPED_RULE, ("N1", "P0102"), "not at every place: a.xml · 1000A/N1"),),
        )

    def test_a_rule_kept_though_a_place_does_not_state_it_is_a_finding(self):
        places = [
            segment(100, [element(1, "98", usage=Usage.REQUIRED), element(2, "93")], "C0102"),
            segment(200, [element(1, "98", usage=Usage.NOT_USED), element(2, "93")]),
        ]
        package, findings = dictionary([transaction("a.xml", places)], DATA)
        self.assertEqual(package.spec.segments[0].syntax, ("C0102",))
        self.assertEqual(
            findings,
            (
                Finding(
                    FindingKind.UNSTATED_RULE,
                    ("N1", "C0102"),
                    "kept, though no presence of its elements breaks it at: a.xml · 1000A/N1",
                ),
            ),
        )

    def test_a_segment_with_the_hierarchical_id_and_parent_declares_its_hierarchy(self):
        level = segment(100, [element(1, "628"), element(2, "734")], name="LV")
        package, findings = dictionary([transaction("a.xml", [level])], DATA)
        self.assertEqual(package.spec.segments[0].hierarchy, Hierarchy(1, 2, None))
        self.assertEqual(package.header.format, 6)
        self.assertEqual(findings, ())

    def test_a_hierarchy_names_the_child_code_the_segment_has(self):
        level = segment(100, [element(1, "628"), element(2, "734"), element(4, "736")], name="LV")
        package, findings = dictionary([transaction("a.xml", [level])], DATA)
        self.assertEqual(package.spec.segments[0].hierarchy, Hierarchy(1, 2, 4))
        self.assertEqual(package.header.format, 8)
        self.assertEqual(findings, ())

    def test_a_segment_with_one_of_them_declares_none(self):
        level = segment(100, [element(1, "628"), element(2, "93")], name="LV")
        package, _ = dictionary([transaction("a.xml", [level])], DATA)
        self.assertIsNone(package.spec.segments[0].hierarchy)
        self.assertEqual(package.header.format, 4)

    def test_a_number_at_two_positions_declares_no_hierarchy_with_a_finding(self):
        level = segment(100, [element(1, "628"), element(2, "734"), element(3, "628")], name="LV")
        package, findings = dictionary([transaction("a.xml", [level])], DATA)
        self.assertIsNone(package.spec.segments[0].hierarchy)
        self.assertEqual(package.header.format, 4)
        detail = "data element 628 sits at LV01, LV03, so the segment declares no hierarchy, at: a.xml · 1000A/LV"
        self.assertEqual(findings, (Finding(FindingKind.HIERARCHY_AT_SEVERAL_POSITIONS, ("LV",), detail),))

    def test_the_order_of_the_maps_does_not_change_the_package(self):
        first = transaction("a.xml", [segment(100, [element(1, "98")], name="N1")])
        second = transaction("b.xml", [segment(100, [element(2, "93")], name="N1"), segment(200, [element(1, "66")], name="N2")])
        self.assertEqual(dictionary([first, second], DATA), dictionary([second, first], DATA))

    def test_maps_of_two_releases_are_refused(self):
        first = transaction("a.xml", [segment(100, [element(1, "98")])])
        second = transaction("b.xml", [segment(100, [element(1, "98")])], release="004010")
        with self.assertRaises(MapError) as raised:
            dictionary([first, second], DATA)
        self.assertEqual(
            str(raised.exception),
            "b.xml · 835 · release 004010 differs from release 005010 of a.xml · give the maps of one release",
        )

    def test_a_composite_takes_its_part_names_from_the_parts_data_elements(self):
        place = composite(1, element(1, "98"), element(2, "93"), element(3, "98"))
        package, _ = dictionary([transaction("a.xml", [segment(100, [place])])], DATA)
        self.assertEqual(
            package.spec.segments[0].elements,
            (Composite(1, "procedure", (Simple(1, "entity_code", "ID", 2, 3), Simple(2, "name", "AN", 1, 60), Simple(3, "entity_code_2", "ID", 2, 3))),),
        )

    def test_elements_of_one_name_in_a_segment_are_numbered(self):
        package, _ = dictionary([transaction("a.xml", [segment(100, [element(1, "98"), element(2, "98"), element(3, "98")])])], DATA)
        self.assertEqual(names(package, "N1"), {1: "entity_code", 2: "entity_code_2", 3: "entity_code_3"})

    def test_a_composite_holds_the_parts_of_every_place(self):
        bare = composite(1)
        first = transaction("a.xml", [segment(100, [composite(1, element(1, "98"))]), segment(200, [bare])])
        second = transaction("b.xml", [segment(100, [composite(1, element(1, "98"), element(2, "93"))])])
        package, findings = dictionary([first, second], DATA)
        self.assertEqual([p.name for p in package.spec.segments[0].elements[0].parts], ["entity_code", "name"])
        self.assertEqual(findings, ())

    def test_a_composite_no_place_breaks_into_parts_is_left_out_with_a_finding(self):
        places = [segment(100, [composite(1), element(2, "93")]), segment(200, [composite(1)])]
        package, findings = dictionary([transaction("a.xml", places)], DATA)
        self.assertEqual(names(package, "N1"), {2: "name"})
        self.assertEqual(
            findings,
            (
                Finding(
                    FindingKind.COMPOSITE_WITHOUT_COMPONENTS,
                    ("N1", "01"),
                    "no place gives it components, so it is not written, at: a.xml · 1000A/N1, a.xml · 1000A/N1",
                ),
            ),
        )

    def test_a_segment_without_an_element_is_left_out_with_a_finding(self):
        package, findings = dictionary([transaction("a.xml", [segment(100, []), segment(100, [element(1, "98")], name="N2")])], DATA)
        self.assertEqual([s.id for s in package.spec.segments], ["N2"])
        self.assertEqual(
            findings,
            (Finding(FindingKind.SEGMENT_WITHOUT_ELEMENTS, ("N1",), "no place gives it an element, so it is not written, at: a.xml · 1000A/N1"),),
        )

    def test_the_segments_of_an_explicit_loop_belong_to_the_envelope(self):
        package, _ = dictionary([transaction("a.xml", [segment(100, [element(1, "98")])], kind=LoopKind.EXPLICIT)], DATA)
        self.assertEqual(package.spec.segments, ())

    def test_places_that_name_two_data_elements_are_a_finding(self):
        places = [segment(100, [element(1, "98")]), segment(200, [element(1, "66")])]
        package, findings = dictionary([transaction("a.xml", places)], DATA)
        self.assertEqual(names(package, "N1"), {1: "qualifier"})
        self.assertEqual(
            findings,
            (
                Finding(
                    FindingKind.CONFLICTING_DATA_ELEMENTS,
                    ("N1", "01"),
                    "places give the data elements 66, 98; the first is used, at: a.xml · 1000A/N1, a.xml · 1000A/N1",
                ),
            ),
        )

    def test_composites_that_differ_in_name_or_data_element_are_findings(self):
        places = [
            segment(100, [composite(1, element(1, "98"), data_element="C003", name="Procedure")]),
            segment(200, [composite(1, element(1, "98"), data_element="C004", name="Other")]),
        ]
        _, findings = dictionary([transaction("a.xml", places)], DATA)
        self.assertEqual(
            [(f.kind, f.detail) for f in findings],
            [
                (
                    FindingKind.CONFLICTING_DATA_ELEMENTS,
                    "places give the composite data elements C003, C004; the first is used, at: a.xml · 1000A/N1, a.xml · 1000A/N1",
                ),
                (
                    FindingKind.CONFLICTING_NAMES,
                    "places give the names Other, Procedure; the first is used, at: a.xml · 1000A/N1, a.xml · 1000A/N1",
                ),
            ],
        )

    def test_a_position_that_is_a_composite_and_an_element_is_refused(self):
        first = transaction("a.xml", [segment(100, [composite(1, element(1, "98"))])])
        second = transaction("b.xml", [segment(100, [element(1, "98")])])
        with self.assertRaises(MapError) as raised:
            dictionary([first, second], DATA)
        self.assertEqual(
            str(raised.exception),
            "a.xml · 1000A/N1/01 · position 01 is a composite at a.xml · 1000A/N1 and an element at b.xml · 1000A/N1"
            " · make every map give the position one kind",
        )

    def test_no_map_is_refused(self):
        with self.assertRaises(MapError) as raised:
            dictionary([], DATA)
        self.assertEqual(str(raised.exception), "(no map file) · dictionary · the dictionary was given no map · give the maps of one release")

    def test_a_name_without_a_word_says_where_it_comes_from(self):
        unnamed = {**DATA, "93": DataElement("93", "--", "AN", 1, 60)}
        cases = [
            (DATA, [composite(1, element(1, "98"), name="()")], "a.xml · 1000A/N101 · composite name"),
            (unnamed, [element(2, "93")], "a.xml · 1000A/N102 · name of data element 93"),
            (unnamed, [composite(1, element(2, "93"))], "a.xml · 1000A/N101-02 · name of data element 93"),
        ]
        for data, elements, where in cases:
            with self.subTest(where=where), self.assertRaises(PackageError) as raised:
                dictionary([transaction("a.xml", [segment(100, elements)])], data)
            text = '"--" holds' if data is unnamed else '"()" holds'
            self.assertEqual(str(raised.exception), f"{where} · {text} no ASCII letter or digit · give it letters or digits")
