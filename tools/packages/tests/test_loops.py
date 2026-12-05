import dataclasses
import pathlib
import tempfile
import unittest

from tools.packages.findings import Finding, FindingKind
from tools.packages.loops import loops
from tools.packages.maps.model import Bounded, Usage
from tools.packages.maps.reader import read_map
from tools.packages.model import PackageError

MAPS = pathlib.Path(__file__).parent / "maps"


def walked(name):
    return loops(read_map(MAPS / name))


def changed(node, xid, **values):
    """`node` with the loop `xid` under it given `values`."""
    walked = {"loops": tuple(changed(child, xid, **values) for child in node.loops)}
    return dataclasses.replace(node, **(walked | values if node.xid == xid else walked))


def places(written):
    return [(named.name, named.place.segment, named.pos) for named in written]


class LoopsTest(unittest.TestCase):
    def test_a_loop_names_its_parent(self):
        result = walked("twice_nested.xml")
        self.assertEqual(
            [(loop.node.xid, loop.parent) for loop in result.loops],
            [("2000A", "transaction"), ("2300", "2000A"), ("2000B", "2000A")],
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

    def test_a_loop_under_two_parents_is_written_once_and_reported(self):
        result = walked("twice_nested.xml")
        self.assertEqual([loop.node.xid for loop in result.loops].count("2300"), 1)
        self.assertEqual(
            result.findings,
            (
                Finding(
                    FindingKind.LOOP_UNDER_TWO_PARENTS,
                    ("GS_LOOP", "ST_LOOP", "DETAIL", "2000A", "2000B", "2300"),
                    "written once, at GS_LOOP/ST_LOOP/DETAIL/2000A/2300; a copy under this parent is read under that one, "
                    "with no diagnostic; its usage is situational there and "
                    "required here; equal otherwise",
                ),
            ),
        )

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

    def test_a_loop_under_two_parents_says_whether_its_copies_are_equal(self):
        model = read_map(MAPS / "twice_nested.xml")
        same = changed(model.root, "2300", usage=Usage.REQUIRED)
        self.assertEqual(
            loops(dataclasses.replace(model, root=same)).findings[0].detail,
            "written once, at GS_LOOP/ST_LOOP/DETAIL/2000A/2300, which this copy equals; "
            "a copy under this parent is read under that one, with no diagnostic",
        )
        claim = next(loop.node for loop in loops(model).loops if loop.node.xid == "2300")
        unlike = dataclasses.replace(claim, usage=Usage.REQUIRED, repeat=Bounded(5), segments=())
        other = changed(model.root, "2000B", loops=(unlike,))
        self.assertEqual(
            loops(dataclasses.replace(model, root=other)).findings[0].detail,
            "written once, at GS_LOOP/ST_LOOP/DETAIL/2000A/2300; a copy under this parent is read under that one, "
                    "with no diagnostic; its usage is situational there and required here; "
            "its repeat is 100 there and 5 here; its segments differ; equal otherwise",
        )
