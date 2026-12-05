import pathlib
import unittest

from tools.packages.findings import Finding, FindingKind
from tools.packages.maps.reader import read_map
from tools.packages.model import Loop, Occurrence, PackageError, Trigger
from tools.packages.transaction_set import transaction_set

MAPS = pathlib.Path(__file__).parent / "maps"


def generated(name):
    return transaction_set(read_map(MAPS / name))


def loop(package, name):
    return next(written for written in package.spec.loops if written.name == name)


class TransactionSetTest(unittest.TestCase):
    def test_a_loop_names_its_parent_and_trigger(self):
        package, _ = generated("several_codes.xml")
        self.assertEqual(
            loop(package, "2000"), Loop("2000", "transaction", Trigger("LX", ()), (Occurrence("line_number", "LX", 10030),))
        )
        self.assertEqual(
            (loop(package, "2100A").parent, loop(package, "2100A").trigger), ("2000", Trigger("NM1", ()))
        )
        self.assertEqual(str(package.header.id), "oxedi/transaction-set/005010/997")
        self.assertEqual([str(base) for base in package.header.bases], ["oxedi/dictionary/005010"])

    def test_a_trigger_with_one_code_is_narrowed_by_it(self):
        package, _ = generated("several_codes.xml")
        self.assertEqual(loop(package, "2100B").trigger, Trigger("NM1", ((1, "CC"),)))
        self.assertEqual(loop(package, "2100C").trigger, Trigger("NM1", ((2, "DD"),)))

    def test_a_trigger_on_several_codes_is_reported(self):
        _, findings = generated("several_codes.xml")
        self.assertEqual(
            findings,
            (
                Finding(
                    FindingKind.TRIGGER_ON_SEVERAL_CODES,
                    ("GS_LOOP", "ST_LOOP", "DETAIL", "2000", "2100A"),
                    "NM101 lists AA, BB and 2100B, 2100C open on NM1 under 2000 too; written without a condition",
                ),
            ),
        )

    def test_the_tables_add_occurrences_to_the_transaction_loop(self):
        package, findings = generated("twice_nested.xml")
        self.assertEqual(
            package.spec.transaction,
            (Occurrence("beginning", "BGN", 10200), Occurrence("reference", "REF", 10300), Occurrence("reference_2", "REF", 10300)),
        )
        self.assertEqual([written.name for written in package.spec.loops], ["2000A", "2300", "2000B"])
        self.assertEqual([finding.kind for finding in findings], [FindingKind.LOOP_UNDER_TWO_PARENTS])

    def test_a_loop_without_a_used_segment_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            generated("small.xml")
        self.assertEqual(
            str(raised.exception),
            "loop GS_LOOP/ST_LOOP/2000 · it holds no used segment to open on · give the loop its first segment",
        )
