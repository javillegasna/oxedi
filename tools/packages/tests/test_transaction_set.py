import pathlib
import unittest

from tools.packages.blocks import Blocks
from tools.packages.emit import emit
from tools.packages.findings import Finding, FindingKind
from tools.packages.maps.reader import read_map
from tools.packages.model import Loop, Occurrence, PackageError, PackageId, Trigger
from tools.packages.transaction_set import _excludes, transaction_set

MAPS = pathlib.Path(__file__).parent / "maps"


def generated(name):
    return transaction_set(read_map(MAPS / name))


def loop(package, name):
    return next(written for written in package.spec.loops if written.name == name)


class TransactionSetTest(unittest.TestCase):
    def test_a_loop_names_its_parent_and_trigger(self):
        package, _ = generated("several_codes.xml")
        self.assertEqual(
            loop(package, "2000"), Loop("2000", ("transaction",), Trigger("LX", ()), (Occurrence("line_number", "LX", 10030),))
        )
        self.assertEqual(
            (loop(package, "2100A").parent, loop(package, "2100A").trigger), (("2000",), Trigger("NM1", ((1, ("AA", "BB")),)))
        )
        self.assertEqual(str(package.header.id), "oxedi/transaction-set/005010/997")
        self.assertEqual([str(base) for base in package.header.bases], ["oxedi/dictionary/005010"])

    def test_a_blocks_package_is_the_base_of_the_transaction_set(self):
        model = read_map(MAPS / "several_codes.xml")
        plain, _ = transaction_set(model)
        blocks = Blocks(PackageId("oxedi", "blocks", "005010", None, None), {})
        based, _ = transaction_set(model, blocks)
        self.assertEqual([str(base) for base in based.header.bases], ["oxedi/blocks/005010"])
        self.assertEqual(based.header.format, 7)
        self.assertEqual([str(base) for base in plain.header.bases], ["oxedi/dictionary/005010"])
        self.assertEqual(plain.header.format, 5)
        self.assertEqual(based.spec, plain.spec)

    def test_an_occurrence_on_a_form_of_a_block_is_marked(self):
        model = read_map(MAPS / "code_lists.xml")
        blocks = Blocks(PackageId("oxedi", "blocks", "005010", None, None), {"NM1": "party"})
        package, _ = transaction_set(model, blocks)
        places = [place for written in package.spec.loops for place in written.occurrences] + list(package.spec.transaction)
        self.assertEqual({place.segment for place in places if place.block == "party"}, {"NM1"})
        self.assertNotEqual({place.segment for place in places}, {"NM1"})
        self.assertTrue(all(place.block is None for place in places if place.segment != "NM1"))

    def test_without_blocks_no_occurrence_is_marked(self):
        package, _ = generated("code_lists.xml")
        places = [place for written in package.spec.loops for place in written.occurrences]
        self.assertTrue(places)
        self.assertEqual({place.block for place in places}, {None})
        self.assertNotIn('"block"', emit(package.header, package.spec))

    def test_a_trigger_with_one_code_is_narrowed_by_it(self):
        package, _ = generated("several_codes.xml")
        self.assertEqual(loop(package, "2100B").trigger, Trigger("NM1", ((1, ("CC",)),)))
        self.assertEqual(loop(package, "2100C").trigger, Trigger("NM1", ((2, ("DD",)),)))

    def test_a_trigger_on_several_codes_is_written_as_a_list(self):
        package, findings = generated("code_lists.xml")
        self.assertEqual(loop(package, "2100A").trigger, Trigger("NM1", ((1, ("DN", "P3")),)))
        self.assertEqual([loop(package, name).trigger.where for name in ("2100B", "2100C")], [((1, ("82",)),), ((1, ("77",)),)])
        self.assertEqual(findings, ())
        self.assertEqual(package.header.format, 5)

    def test_a_code_list_that_meets_a_siblings_code_is_written_without_condition(self):
        package, findings = generated("code_lists_meeting.xml")
        self.assertEqual(loop(package, "2100A").trigger, Trigger("NM1", ()))
        self.assertEqual(loop(package, "2100B").trigger, Trigger("NM1", ((1, ("P3",)),)))
        self.assertEqual(
            findings,
            (
                Finding(
                    FindingKind.TRIGGERS_OVERLAP,
                    ("GS_LOOP", "ST_LOOP", "DETAIL", "2000", "2100B"),
                    "2100A opens on any NM1 and 2100B on NM101 P3 under 2000; one NM1 can open either; "
                    "NM101 lists DN, P3 in 2100A, so it is written without a condition",
                ),
            ),
        )

    def test_a_code_list_with_no_sibling_to_tell_apart_opens_on_the_segment_alone(self):
        package, findings = generated("qualified.xml")
        self.assertEqual(loop(package, "2100").trigger, Trigger("N1", ()))
        self.assertEqual((package.header.format, findings), (1, ()))

    def test_a_package_that_needs_no_list_keeps_format_one(self):
        package, _ = generated("code_lists_meeting.xml")
        self.assertEqual(package.header.format, 1)

    def test_a_parent_list_makes_the_package_format_five(self):
        package, _ = generated("twice_nested.xml")
        self.assertEqual(package.header.format, 5)

    def test_the_tables_add_occurrences_to_the_transaction_loop(self):
        package, findings = generated("twice_nested.xml")
        self.assertEqual(
            package.spec.transaction,
            (Occurrence("beginning", "BGN", 10200), Occurrence("reference", "REF", 10300), Occurrence("reference_2", "REF", 10300)),
        )
        self.assertEqual([written.name for written in package.spec.loops], ["2000A", "2300", "2000B"])
        self.assertEqual(findings, ())
        self.assertEqual(loop(package, "2300").parent, ("2000A", "2000B"))

    def test_a_loop_without_a_used_segment_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            generated("small.xml")
        self.assertEqual(
            str(raised.exception),
            "loop GS_LOOP/ST_LOOP/2000 · it holds no used segment to open on · give the loop its first segment",
        )

    def test_siblings_one_segment_can_open_both_of_are_reported(self):
        _, findings = generated("several_codes.xml")
        self.assertEqual(
            tuple(finding for finding in findings if finding.kind is FindingKind.TRIGGERS_OVERLAP),
            (
                Finding(
                    FindingKind.TRIGGERS_OVERLAP,
                    ("GS_LOOP", "ST_LOOP", "DETAIL", "2000", "2100C"),
                    "2100A opens on NM101 AA or BB and 2100C on NM102 DD under 2000; one NM1 can open either",
                ),
                Finding(
                    FindingKind.TRIGGERS_OVERLAP,
                    ("GS_LOOP", "ST_LOOP", "DETAIL", "2000", "2100C"),
                    "2100B opens on NM101 CC and 2100C on NM102 DD under 2000; one NM1 can open either",
                ),
            ),
        )

    def test_triggers_exclude_each_other_only_by_different_codes_at_one_position(self):
        cases = [
            (((1, ("CC",)),), ((1, ("DD",)),), True),
            (((1, ("CC",)),), ((1, ("CC",)),), False),
            (((1, ("CC",)),), ((2, ("DD",)),), False),
            (((1, ("CC",)),), (), False),
            (((1, ("CC", "DD")),), ((1, ("DD", "EE")),), False),
            (((1, ("CC", "DD")),), ((1, ("EE",)),), True),
            ((), (), False),
        ]
        for first, second, excluded in cases:
            with self.subTest(first=first, second=second):
                self.assertEqual(_excludes(Trigger("NM1", first), Trigger("NM1", second)), excluded)
                self.assertEqual(_excludes(Trigger("NM1", second), Trigger("NM1", first)), excluded)
