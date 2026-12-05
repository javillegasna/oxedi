import pathlib
import unittest

from tools.packages.maps.places import group_by, places
from tools.packages.maps.refs import pos, ref
from tools.packages.maps.reader import read_map

MAPS = pathlib.Path(__file__).parent / "maps"


class PlacesTest(unittest.TestCase):
    def test_a_reference_is_the_segment_then_the_two_digit_positions(self):
        self.assertEqual((pos(2), ref("N1", 2), ref("SV1", 7, 1)), ("02", "N102", "SV107-01"))

    def test_grouping_keeps_the_order_of_first_appearance(self):
        groups = group_by(["b1", "a1", "b2"], key=lambda s: s[0])
        self.assertEqual(groups, {"b": ["b1", "b2"], "a": ["a1"]})
        self.assertEqual(list(groups), ["b", "a"])

    def test_every_place_comes_in_map_order_with_its_loops_and_the_envelope_marked(self):
        found = [(located.loop, located.place.segment, located.envelope) for located in places(read_map(MAPS / "qualified.xml"))]
        self.assertEqual(found[0], (("GS_LOOP",), "GS", True))
        self.assertEqual(found[1], (("GS_LOOP", "ST_LOOP"), "ST", True))
        self.assertIn((("GS_LOOP", "ST_LOOP", "DETAIL", "2000", "2100"), "AMT", False), found)


if __name__ == "__main__":
    unittest.main()
