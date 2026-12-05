import dataclasses
import pathlib
import tempfile
import unittest

from tools.packages.findings import Finding, FindingKind
from tools.packages.loops import Copy, loops
from tools.packages.maps.model import Bounded, Unbounded, Usage
from tools.packages.maps.reader import read_map
from tools.packages.model import PackageError

MAPS = pathlib.Path(__file__).parent / "maps"


def walked(name):
    return loops(read_map(MAPS / name))


def changed(node, xid, **values):
    """`node` with the loop `xid` under it given `values`."""
    walked = {"loops": tuple(changed(child, xid, **values) for child in node.loops)}
    return dataclasses.replace(node, **(walked | values if node.xid == xid else walked))


def twice_nested():
    """The map whose loop 2300 sits under 2000A and 2000B, and that loop as the walk writes it."""
    model = read_map(MAPS / "twice_nested.xml")
    return model, next(loop.node for loop in loops(model).loops if loop.node.xid == "2300")


def walked_under(model, parent, *children):
    """The loops of `model` with the children of loop `parent` replaced by `children`."""
    return loops(dataclasses.replace(model, root=changed(model.root, parent, loops=children)))


def written(result):
    """The written loop 2300."""
    return next(loop for loop in result.loops if loop.node.xid == "2300")


def places(written):
    return [(named.name, named.place.segment, named.pos) for named in written]


class LoopsTest(unittest.TestCase):
    def test_a_loop_names_its_parent(self):
        result = walked("twice_nested.xml")
        self.assertEqual(
            [(loop.node.xid, loop.parents) for loop in result.loops],
            [("2000A", ("transaction",)), ("2300", ("2000A", "2000B")), ("2000B", ("2000A",))],
        )
        self.assertEqual(result.loops[2].path, ("GS_LOOP", "ST_LOOP", "DETAIL", "2000A", "2000B"))

    def test_positions_follow_the_table_and_the_map(self):
        result = walked("twice_nested.xml")
        self.assertEqual([named.pos for named in result.transaction], [10200, 10300, 10300])
        self.assertEqual(
            [places(loop.places) for loop in result.loops],
            [[("billing_level", "HL", 20010)], [("claim", "CLM", 21300)], [("patient_level", "HL", 20010)]],
        )

    def test_a_place_outside_any_table_keeps_its_map_position(self):
        result = walked("small.xml")
        self.assertEqual(
            [places(loop.places) for loop in result.loops],
            [[("sender_name", "N1", 10800)], [], [("detail_name", "N1", 300), ("service", "SVC", 400)]],
        )

    def test_two_places_with_one_name_get_numbered(self):
        self.assertEqual(
            places(walked("twice_nested.xml").transaction),
            [("beginning", "BGN", 10200), ("reference", "REF", 10300), ("reference_2", "REF", 10300)],
        )

    def test_a_not_used_place_is_left_out(self):
        self.assertNotIn("NTE", [named.place.segment for named in walked("twice_nested.xml").transaction])

    def test_a_loop_under_two_parents_is_written_once_with_both(self):
        result = walked("twice_nested.xml")
        claim = next(loop for loop in result.loops if loop.node.xid == "2300")
        self.assertEqual([loop.node.xid for loop in result.loops].count("2300"), 1)
        self.assertEqual(claim.parents, ("2000A", "2000B"))
        self.assertEqual(claim.path, ("GS_LOOP", "ST_LOOP", "DETAIL", "2000A", "2300"))
        self.assertEqual((claim.node.usage, claim.copies), (Usage.SITUATIONAL, (Copy("2000B", Usage.REQUIRED, Bounded(100)),)))
        self.assertEqual(result.findings, ())

    def test_walking_twice_gives_equal_loops(self):
        self.assertEqual(walked("twice_nested.xml"), walked("twice_nested.xml"))

    def test_an_occurrence_name_without_a_word_says_where_it_comes_from(self):
        text = (MAPS / "twice_nested.xml").read_text().replace("<name>Billing Level</name>", "<name>--</name>")
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "unnamed.xml"
            path.write_text(text)
            with self.assertRaises(PackageError) as raised:
                loops(read_map(path))
        self.assertEqual(
            str(raised.exception),
            'unnamed.xml · GS_LOOP/ST_LOOP/DETAIL/2000A/HL · occurrence name · "--" holds no ASCII letter or digit '
            "· give it letters or digits",
        )

    def test_a_loop_the_map_does_not_use_is_not_written_nor_what_it_holds(self):
        model = read_map(MAPS / "twice_nested.xml")
        result = loops(dataclasses.replace(model, root=changed(model.root, "2000B", usage=Usage.NOT_USED)))
        self.assertEqual([loop.node.xid for loop in result.loops], ["2000A", "2300"])
        self.assertEqual(result.findings, ())

    def test_a_copy_under_a_parent_already_met_that_equals_the_written_one_adds_nothing(self):
        model, claim = twice_nested()
        result = walked_under(model, "2000B", claim, claim)
        self.assertEqual((written(result).parents, len(written(result).copies)), (("2000A", "2000B"), 1))
        self.assertEqual(result.findings, ())

    def test_a_copy_under_a_parent_already_met_must_equal_the_written_one_even_in_usage(self):
        model, claim = twice_nested()
        result = walked_under(model, "2000A", claim, dataclasses.replace(claim, usage=Usage.REQUIRED))
        self.assertEqual([finding.detail for finding in result.findings], [self.refused("its usage is situational there and required here")])

    def test_copies_that_differ_beyond_usage_are_still_reported(self):
        model, claim = twice_nested()
        unlike = dataclasses.replace(claim, usage=Usage.REQUIRED, repeat=Bounded(5), segments=())
        result = walked_under(model, "2000B", unlike)
        self.assertEqual(
            result.findings,
            (
                Finding(
                    FindingKind.LOOP_UNDER_TWO_PARENTS,
                    ("GS_LOOP", "ST_LOOP", "DETAIL", "2000A", "2000B", "2300"),
                    self.refused(
                        "its usage is situational there and required here; its repeat is 100 there and 5 here; "
                        "its segments differ"
                    ),
                ),
            ),
        )
        self.assertEqual(written(result).parents, ("2000A",))

    def test_an_unbounded_repeat_cannot_replace_a_bounded_one_under_another_parent(self):
        model, claim = twice_nested()
        result = walked_under(model, "2000B", dataclasses.replace(claim, repeat=Unbounded()))
        self.assertEqual([finding.detail for finding in result.findings], [self.refused("its repeat is 100 there and unbounded here")])

    def test_a_bounded_repeat_may_replace_an_unbounded_one_under_another_parent(self):
        model, claim = twice_nested()
        patient = next(loop.node for loop in loops(model).loops if loop.node.xid == "2000B")
        result = walked_under(model, "2000A", dataclasses.replace(claim, repeat=Unbounded()), patient)
        self.assertEqual((written(result).parents, written(result).copies), (("2000A", "2000B"), (Copy("2000B", Usage.REQUIRED, Bounded(100)),)))
        self.assertEqual(result.findings, ())

    @staticmethod
    def refused(differences):
        """The finding text of a copy under 2000A's 2300 that differs as `differences` say."""
        return (
            f"written once, at GS_LOOP/ST_LOOP/DETAIL/2000A/2300; {differences}; equal otherwise; "
            "the format holds one subtree per loop, so this copy is not written"
        )
