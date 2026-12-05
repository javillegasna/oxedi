import pathlib
import tempfile
import unittest

from tools.packages.maps.errors import MapError
from tools.packages.maps.model import Bounded, LoopKind, Unbounded, Usage
from tools.packages.maps.reader import read_map

SMALL = pathlib.Path(__file__).parent / "maps" / "small.xml"


def loops_in_order(loop):
    yield loop
    for child in loop.loops:
        yield from loops_in_order(child)


class ReaderTest(unittest.TestCase):
    def test_a_small_map_is_read_whole(self):
        model = read_map(SMALL)
        self.assertEqual(
            (model.transaction_set, model.release, model.guide, model.source),
            ("999", "005010", "005010X999A1", "small.xml"),
        )
        loops = list(loops_in_order(model.root))
        self.assertEqual(
            [(n.xid, n.kind, n.usage, n.position, n.repeat) for n in loops],
            [
                ("GS_LOOP", LoopKind.EXPLICIT, Usage.REQUIRED, 200, Unbounded()),
                ("ST_LOOP", LoopKind.EXPLICIT, Usage.REQUIRED, 300, Unbounded()),
                ("HEADER", LoopKind.WRAPPER, Usage.REQUIRED, 200, Bounded(1)),
                ("1000A", LoopKind.PLAIN, Usage.REQUIRED, 800, Bounded(1)),
                ("2000", LoopKind.PLAIN, Usage.SITUATIONAL, 100, Unbounded()),
                ("2100", LoopKind.PLAIN, Usage.SITUATIONAL, 200, Bounded(999)),
            ],
        )
        sender = loops[3].segments[0]
        self.assertEqual((sender.segment, sender.syntax), ("N1", ("P0304",)))
        self.assertEqual([(e.position, e.usage, e.codes) for e in sender.elements], [
            (1, Usage.REQUIRED, ("AA", "BB")), (2, Usage.SITUATIONAL, ()), (3, Usage.NOT_USED, ())])
        detail = loops[5].segments
        self.assertEqual([(s.segment, s.max_use) for s in detail], [("N1", Unbounded()), ("SVC", Bounded(1))])
        composite = detail[1].elements[0]
        self.assertEqual(composite.data_element, "C003")
        self.assertEqual([(p.position, p.name) for p in composite.parts], [(1, "Qualifier"), (2, "Code")])

    def test_an_unknown_child_is_an_error_with_its_path(self):
        text = SMALL.read_text().replace("<pos>0200</pos><repeat>999", "<bogus/><pos>0200</pos><repeat>999")
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / "broken_child.xml"
            path.write_text(text)
            with self.assertRaises(MapError) as raised:
                read_map(path)
        self.assertEqual(
            str(raised.exception),
            "broken_child.xml · 999W1/GS_LOOP/ST_LOOP/2000/2100/bogus · "
            "<bogus> is not a child of <loop> in the model · "
            "remove it, or teach the model: it knows loop, name, pos, repeat, segment, usage",
        )


if __name__ == "__main__":
    unittest.main()
