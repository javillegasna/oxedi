import json
import pathlib
import unittest

from tools.packages.emit import emit
from tools.packages.maps.model import Bounded, Unbounded
from tools.packages.model import (
    Composite,
    Dictionary,
    Guide,
    GuideLoop,
    GuideOccurrence,
    GuideUsage,
    Narrowing,
    Header,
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
            ),
        )
    )


def tiny_transaction_set() -> TransactionSet:
    return TransactionSet(
        (Occurrence("financial_information", "BPR", 10200), Occurrence("provider_adjustment", "PLB", 30100)),
        (
            Loop("1000A", "transaction", Trigger("N1", ((1, "PR"),)), (Occurrence("payer_identification", "N1", 10800),)),
            Loop(
                "2000",
                "transaction",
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

    def test_a_transaction_set_is_written_as_the_built_in_ones_are(self):
        header = Header(
            1,
            PackageId("oxedi", "transaction-set", "005010", "835", None),
            ("transaction-set",),
            (PackageId("oxedi", "dictionary", "005010", None, None),),
        )
        self.assertEqual(emit(header, tiny_transaction_set()), EXPECTED_TRANSACTION_SET.read_text())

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

    def test_a_transaction_set_without_table_segments_leaves_the_transaction_loop_out(self):
        loops = json.loads(emit(HEADER, TransactionSet((), tiny_transaction_set().loops)))["spec"]["loops"]
        self.assertEqual(list(loops), ["1000A", "2000"])

    def test_the_text_is_json_with_the_package_and_the_spec(self):
        self.assertEqual(list(json.loads(emit(HEADER, tiny()))), ["package", "spec"])

    def test_the_same_package_gives_the_same_bytes(self):
        reversed_order = Dictionary(tuple(reversed(tiny().segments)))
        self.assertEqual(emit(HEADER, tiny()), emit(HEADER, reversed_order))

    def test_an_id_from_the_model_is_quoted_as_json(self):
        odd = Dictionary((Segment('N"1', (Simple(1, "name", "AN", 1, 60),), ()),))
        self.assertEqual(list(json.loads(emit(HEADER, odd))["spec"]["segments"]), ['N"1'])

    def test_the_text_ends_with_one_newline(self):
        text = emit(HEADER, tiny())
        self.assertTrue(text.endswith("}\n") and not text.endswith("\n\n"))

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
