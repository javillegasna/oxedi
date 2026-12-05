import pathlib
import tempfile
import unittest

from tools.packages.findings import Finding, FindingKind
from tools.packages.loops import loops
from tools.packages.maps.reader import read_map
from tools.packages.model import PackageError

MAPS = pathlib.Path(__file__).parent / "maps"


def walked(name):
    return loops(read_map(MAPS / name))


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
                    "written once, at GS_LOOP/ST_LOOP/DETAIL/2000A/2300",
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
