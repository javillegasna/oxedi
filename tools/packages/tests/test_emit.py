import json
import pathlib
import unittest

from tools.packages.emit import emit
from tools.packages.model import Composite, Dictionary, Header, PackageError, PackageId, Segment, Simple

EXPECTED = pathlib.Path(__file__).parent / "expected" / "tiny_dictionary.json"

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


class EmitTest(unittest.TestCase):
    def test_a_package_is_written_as_the_built_in_ones_are(self):
        self.assertEqual(emit(HEADER, tiny()), EXPECTED.read_text())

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
