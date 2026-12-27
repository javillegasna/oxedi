import json
import pathlib
import unittest
from dataclasses import replace

from tools.packages.emit import emit, package_value
from tools.packages.maps.model import Bounded, Unbounded
from tools.packages.render import GUIDE, layout_of, render
from tools.packages.model import (
    Composite,
    Dictionary,
    Guide,
    GuideLoop,
    GuideOccurrence,
    GuideUnder,
    GuideUsage,
    Narrowing,
    Header,
    Hierarchy,
    Loop,
    Occurrence,
    PackageError,
    PackageId,
    Qualifier,
    Segment,
    SegmentNarrowing,
    Simple,
    TransactionSet,
    Trigger,
)

EXPECTED = pathlib.Path(__file__).parent / "expected" / "tiny_dictionary.json"
EXPECTED_TRANSACTION_SET = EXPECTED.with_name("tiny_transaction_set.json")
EXPECTED_GUIDE = EXPECTED.with_name("tiny_guide.json")

HEADER = Header(
    4,
    PackageId("oxedi", "dictionary", "005010", None, None),
    ("dictionary",),
    (PackageId("oxedi", "envelope", "005010", None, None),),
)


def layer_header(layer: str, format: int) -> Header:
    """A header of a package of `layer` for the 835, to write it in that layer's layout."""
    return Header(format, PackageId("oxedi", layer, "005010", "835", None), (layer,), ())


def tiny() -> Dictionary:
    return Dictionary(
        (
            Segment(
                "N1",
                (
                    Simple(1, "entity_identifier_code", "ID", 2, 3),
                    Simple(2, "name", "AN", 1, 60),
                ),
                ("R0102",),
                None,
            ),
            Segment(
                "SVC",
                (
                    Composite(
                        1,
                        "composite_medical_procedure",
                        (Simple(1, "qualifier", "ID", 2, 2), Simple(2, "procedure_code", "AN", 1, 48)),
                    ),
                    Simple(2, "charge", "R", 1, 18),
                ),
                (),
                None,
            ),
        )
    )


def tiny_transaction_set() -> TransactionSet:
    return TransactionSet(
        (Occurrence("financial_information", "BPR", 10200), Occurrence("provider_adjustment", "PLB", 30100)),
        (
            Loop("1000A", ("transaction",), Trigger("N1", ((1, ("PR",)),)), (Occurrence("payer_identification", "N1", 10800),)),
            Loop(
                "2000",
                ("transaction",),
                Trigger("LX", ()),
                (Occurrence("header_number", "LX", 20030), Occurrence("provider_summary_information", "TS3", 20050)),
            ),
        ),
    )


def tiny_guide() -> Guide:
    required, situational = GuideUsage.REQUIRED, GuideUsage.SITUATIONAL
    return Guide(
        (
            GuideOccurrence("financial_information", required, Bounded(1), None, ()),
            GuideOccurrence("receiver_identification", situational, Bounded(1), Qualifier(1, None, ("EV",)), ()),
            GuideOccurrence("production_date", situational, Bounded(1), None, (Narrowing(1, False, ("405",), ()),)),
            GuideOccurrence("provider_adjustment", situational, Unbounded(), None, ()),
        ),
        (
            GuideLoop(
                "1000A",
                required,
                Bounded(1),
                (),
                (
                    GuideOccurrence(
                        "payer_identification",
                        required,
                        Bounded(1),
                        None,
                        (Narrowing(1, False, ("PR",), ()), Narrowing(4, False, (), (Narrowing(1, True, (), ()),))),
                    ),
                ),
            ),
            GuideLoop(
                "2000",
                situational,
                Unbounded(),
                (),
                (
                    GuideOccurrence("header_number", required, Bounded(1), None, ()),
                    GuideOccurrence("diagnosis", situational, Bounded(1), Qualifier(1, 1, ("ABK", "BK")), ()),
                ),
            ),
        ),
        (
            SegmentNarrowing("N1", (Narrowing(1, True, ("PE", "PR"), ()), Narrowing(3, False, ("FI", "XV"), ()))),
            SegmentNarrowing(
                "SVC",
                (
                    Narrowing(1, True, (), (Narrowing(1, True, ("AD", "HC"), ()), Narrowing(2, True, (), ()))),
                    Narrowing(6, False, (), (Narrowing(1, False, ("HC",), ()),)),
                ),
            ),
        ),
    )


class EmitTest(unittest.TestCase):
    def test_a_package_is_written_as_the_built_in_ones_are(self):
        self.assertEqual(emit(HEADER, tiny()), EXPECTED.read_text())

    def test_a_hierarchy_is_written_after_the_syntax_rules_on_one_line(self):
        level = Segment("LV", (Simple(1, "id", "AN", 1, 12), Simple(2, "parent", "AN", 1, 12)), ("P0102",), Hierarchy(1, 2, 4))
        next_one = Segment("ZZ", (Simple(1, "name", "AN", 1, 60),), (), None)
        lines = emit(HEADER, Dictionary((level, next_one))).splitlines()
        self.assertIn('    }, "syntax": ["P0102"], "hierarchy": {"id": 1, "parent": 2, "child_code": 4} },', lines)

    def test_an_element_that_repeats_writes_how_often_before_its_components(self):
        party = Composite(2, "party", (Simple(1, "code", "ID", 1, 2),), 3)
        elements = (Simple(1, "race", "ID", 1, 1, 10), party)
        text = emit(HEADER, Dictionary((Segment("DMG", elements, (), None),)))
        self.assertIn('"1": {"name": "race", "type": "ID", "min": 1, "max": 1, "max_repetitions": 10}', text)
        self.assertIn('"2": {"name": "party", "type": "AN", "max_repetitions": 3, "composite": {', text)

    def test_a_transaction_set_is_written_as_the_built_in_ones_are(self):
        header = Header(
            1,
            PackageId("oxedi", "transaction-set", "005010", "835", None),
            ("transaction-set",),
            (PackageId("oxedi", "dictionary", "005010", None, None),),
        )
        self.assertEqual(emit(header, tiny_transaction_set()), EXPECTED_TRANSACTION_SET.read_text())

    def test_the_mark_is_written_after_pos(self):
        marked = TransactionSet((), (Loop("1000A", ("transaction",), Trigger("N1", ()), (Occurrence("payer", "N1", 10800, "party"),)),))
        text = emit(layer_header("transaction-set", 1), marked)
        self.assertIn('"payer": {"segment": "N1", "pos": 10800, "block": "party"}', text)

    def test_a_guide_is_written_as_the_built_in_one_is(self):
        header = Header(
            2,
            PackageId("oxedi", "guide", "005010", "835", "X221A1"),
            ("guide",),
            (PackageId("oxedi", "transaction-set", "005010", "835", None),),
        )
        self.assertEqual(emit(header, tiny_guide()), EXPECTED_GUIDE.read_text())

    def test_an_occurrence_narrows_a_component_under_its_element_and_component_key(self):
        loops = json.loads(emit(HEADER, tiny_guide()))["spec"]["loops"]
        elements = loops["1000A"]["occurrences"]["payer_identification"]["elements"]
        self.assertEqual(elements, {"1": {"codes": ["PR"]}, "4-1": {"usage": "required"}})

    def test_a_parent_list_and_a_code_list_are_written_as_lists_and_one_item_as_a_text(self):
        listed = Loop("2310A", ("2300", "2400"), Trigger("NM1", ((1, ("DN", "P3")),)), ())
        single = Loop("2310B", ("2300",), Trigger("NM1", ((1, ("82",)),)), ())
        text = emit(layer_header("transaction-set", 1), TransactionSet((), (listed, single)))
        self.assertIn('"parent": ["2300", "2400"],\n      "trigger": { "segment": "NM1", "where": {"1": ["DN", "P3"]} }', text)
        self.assertIn('"parent": "2300",\n      "trigger": { "segment": "NM1", "where": {"1": "82"} }', text)

    def test_under_is_written_on_one_line_after_max_and_only_what_differs(self):
        under = (GuideUnder("2000C", GuideUsage.REQUIRED, Bounded(2)), GuideUnder("2000D", None, Bounded(5)))
        loop = GuideLoop("2300", GuideUsage.SITUATIONAL, Bounded(100), under, ())
        text = emit(layer_header("guide", 5), Guide((), (loop,), ()))
        self.assertIn(
            '"max": 100,\n      "under": {"2000C": {"usage": "required", "max": 2}, "2000D": {"max": 5}},\n      "occurrences"', text
        )

    def test_a_transaction_set_without_table_segments_leaves_the_transaction_loop_out(self):
        loops = json.loads(emit(HEADER, TransactionSet((), tiny_transaction_set().loops)))["spec"]["loops"]
        self.assertEqual(list(loops), ["1000A", "2000"])

    def test_the_text_is_json_with_the_package_and_the_spec(self):
        self.assertEqual(list(json.loads(emit(HEADER, tiny()))), ["package", "spec"])

    def test_the_same_package_gives_the_same_bytes(self):
        reversed_order = Dictionary(tuple(reversed(tiny().segments)))
        self.assertEqual(emit(HEADER, tiny()), emit(HEADER, reversed_order))

    def test_an_id_from_the_model_is_quoted_as_json(self):
        odd = Dictionary((Segment('N"1', (Simple(1, "name", "AN", 1, 60),), (), None),))
        self.assertEqual(list(json.loads(emit(HEADER, odd))["spec"]["segments"]), ['N"1'])

    def test_the_text_ends_with_one_newline(self):
        text = emit(HEADER, tiny())
        self.assertTrue(text.endswith("}\n") and not text.endswith("\n\n"))

    def test_a_key_met_twice_in_one_object_is_refused(self):
        twice = Dictionary((Segment("N1", (Simple(1, "a", "AN", 1, 2), Simple(1, "b", "AN", 1, 2)), (), None),))
        with self.assertRaises(PackageError) as raised:
            package_value(HEADER, twice)
        self.assertEqual(
            str(raised.exception),
            'package oxedi/dictionary/005010 · /spec/segments/N1/elements holds "1" twice, as its entries 1 and 2 '
            "· make the maps give each its own key",
        )

    def test_no_builder_lets_one_entry_hide_another(self):
        occurrence, loop = Occurrence("a", "N1", 1), tiny_transaction_set().loops[0]
        part = Simple(1, "q", "ID", 2, 2)
        said = GuideOccurrence("a", GuideUsage.REQUIRED, Bounded(1), None, ())
        codes = Narrowing(4, False, ("X",), ())
        under = GuideUnder("b", GuideUsage.REQUIRED, None)
        cases = [
            ("segment", Dictionary(tiny().segments * 2), "/spec/segments", "N1"),
            (
                "composite part",
                Dictionary((Segment("C", (Composite(1, "c", (part, part)),), (), None),)),
                "/spec/segments/C/elements/1/composite",
                "1",
            ),
            (
                "loop named as the transaction",
                TransactionSet((occurrence,), (Loop("transaction", ("x",), Trigger("N1", ()), ()),)),
                "/spec/loops",
                "transaction",
            ),
            (
                "trigger position",
                TransactionSet((), (Loop("L", ("x",), Trigger("N1", ((1, ("A",)), (1, ("B",)))), ()),)),
                "/spec/loops/L/trigger/where",
                "1",
            ),
            ("occurrence", TransactionSet((), (Loop("L", ("x",), loop.trigger, (occurrence, occurrence)),)), "/spec/loops/L/occurrences", "a"),
            ("guide loop", Guide((), (GuideLoop("L", GuideUsage.REQUIRED, Bounded(1), (), ()),) * 2, ()), "/spec/loops", "L"),
            ("guide under", Guide((), (GuideLoop("L", GuideUsage.REQUIRED, Bounded(1), (under, under), ()),), ()), "/spec/loops/L/under", "b"),
            ("guide occurrence", Guide((said, said), (), ()), "/spec/loops/transaction/occurrences", "a"),
            ("narrowed segment", Guide((), (), tiny_guide().segments[:1] * 2), "/spec/segments", "N1"),
            ("narrowing", Guide((), (), (SegmentNarrowing("N1", (codes, codes)),)), "/spec/segments/N1/elements", "4"),
            (
                "narrowing component",
                Guide((), (), (SegmentNarrowing("N1", (Narrowing(4, False, (), (codes, codes)),)),)),
                "/spec/segments/N1/elements/4/composite",
                "4",
            ),
            (
                "occurrence element",
                Guide((replace(said, elements=(codes, codes)),), (), ()),
                "/spec/loops/transaction/occurrences/a/elements",
                "4",
            ),
            (
                "occurrence component",
                Guide((replace(said, elements=(Narrowing(1, False, (), (codes, codes)),)),), (), ()),
                "/spec/loops/transaction/occurrences/a/elements",
                "1-4",
            ),
        ]
        for name, spec, path, key in cases:
            with self.subTest(case=name):
                with self.assertRaises(PackageError) as raised:
                    package_value(HEADER, spec)
                self.assertIn(f'{path} holds "{key}" twice', raised.exception.problem)

    def test_the_guide_layout_orders_what_a_supplement_adds(self):
        value = {
            "spec": {
                "balancing": {
                    "r": {"sum": [{"sign": "-", "elements": [4], "occurrence": "b", "loop": "2100"}], "target": [], "per": "2000"}
                },
                "version": {"element": 8, "segment": "GS"},
            }
        }
        self.assertEqual(
            render(value, GUIDE).splitlines()[1:9],
            [
                '  "spec": {',
                '  "version": {"segment": "GS", "element": 8},',
                '  "balancing": {',
                '    "r": {',
                '      "per": "2000",',
                '      "target": [',
                "      ],",
                '      "sum": [',
            ],
        )
        self.assertIn('        {"loop": "2100", "occurrence": "b", "elements": [4], "sign": "-"}\n', render(value, GUIDE))

    def test_a_layer_without_a_layout_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            layout_of("oxedi/envelope/005010")
        self.assertEqual(
            str(raised.exception),
            'package oxedi/envelope/005010 · its layer "envelope" has no layout '
            "· give it one of the layers dictionary, transaction-set, guide",
        )

    def test_an_id_is_written_in_the_id_grammar(self):
        self.assertEqual(str(PackageId("oxedi", "guide", "005010", "835", "X221A1")), "oxedi/guide/005010/835/X221A1")

    def test_a_guide_without_a_transaction_set_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            PackageId("oxedi", "guide", "005010", None, "X221A1")
        self.assertEqual(
            str(raised.exception),
            'package id guide · "X221A1" has no transaction set · write the transaction set first',
        )

    def test_a_part_that_breaks_the_grammar_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            PackageId("Oxedi", "dictionary", "005010", None, None)
        self.assertEqual(
            str(raised.exception),
            'package id author · "Oxedi" does not match [a-z][a-z0-9-]{0,31} · write it as the id grammar says',
        )
