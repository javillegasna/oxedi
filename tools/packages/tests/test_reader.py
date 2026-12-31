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
            (model.transaction_set, model.release, model.guide, model.source, model.xid),
            ("999", "005010", "005010X999A1", "small.xml", "999W1"),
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
        unused = detail[1].elements[1]
        self.assertEqual((unused.composite, unused.parts, composite.composite), (True, (), True))
        self.assertEqual((sender.elements[1].codes, sender.elements[1].external_codes), ((), "places"))

    def read_changed(self, *replacements, name="small.xml"):
        """small.xml with each `(old, new)` of `replacements` applied, read as `name`."""
        text = SMALL.read_text()
        for old, new in replacements:
            self.assertIn(old, text)
            text = text.replace(old, new)
        with tempfile.TemporaryDirectory() as folder:
            path = pathlib.Path(folder) / name
            path.write_text(text)
            return read_map(path)

    def read_broken(self, name, old, new, *more):
        """The error read from small.xml with `old` replaced by `new`, and each pair of `more`,
        written as `name`."""
        with self.assertRaises(MapError) as raised:
            self.read_changed((old, new), *more, name=name)
        return str(raised.exception)

    def test_a_repeat_written_as_greater_than_one_is_unbounded(self):
        loops = list(loops_in_order(read_map(SMALL).root))
        self.assertEqual((loops[0].repeat, loops[4].repeat), (Unbounded(), Unbounded()))

    def test_an_unknown_child_is_an_error_with_its_path(self):
        self.assertEqual(
            self.read_broken("broken_child.xml", "<pos>0200</pos><repeat>999", "<bogus/><pos>0200</pos><repeat>999"),
            "broken_child.xml · 999W1/GS_LOOP/ST_LOOP/2000/2100/bogus · "
            "<bogus> is not a child of <loop> in the model · "
            "remove it, or teach the model: it knows loop, name, pos, repeat, segment, usage",
        )

    def test_a_node_without_xid_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken_noxid.xml", '<loop xid="2100">', "<loop>"),
            "broken_noxid.xml · 999W1/GS_LOOP/ST_LOOP/2000 · <loop> has no xid · write the xid attribute",
        )

    def test_a_composite_without_xid_is_named_by_its_reference(self):
        self.assertEqual(
            self.read_broken(
                "broken.xml",
                '<composite xid="SVC01">',
                "<composite>",
                ("<name>Qualifier</name><usage>R</usage>", "<name>Qualifier</name><usage>X</usage>"),
            ),
            'broken.xml · 999W1/GS_LOOP/ST_LOOP/2000/2100/SVC/SVC01/SVC01-01/usage · usage is "X" · write R, S or N',
        )

    def test_a_composite_may_restate_its_reference(self):
        restated = ('<composite xid="SVC01">', "<composite><refdes>SVC01</refdes>")
        self.assertEqual(self.read_changed(restated), read_map(SMALL))
        self.assertEqual(
            self.read_broken("broken.xml", '<composite xid="SVC01">', "<composite><refdes>SVC02</refdes>"),
            'broken.xml · 999W1/GS_LOOP/ST_LOOP/2000/2100/SVC/SVC01/refdes · <refdes> is "SVC02", not SVC01, '
            "the name the composite is read by · write the composite's own reference in <refdes>, or remove it",
        )

    def test_an_element_without_xid_is_still_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", '<element xid="SVC01-01">', "<element>"),
            "broken.xml · 999W1/GS_LOOP/ST_LOOP/2000/2100/SVC/SVC01 · <element> has no xid · write the xid attribute",
        )

    def test_a_three_digit_position_is_scaled_to_four(self):
        model = self.read_changed(("<pos>0800</pos><max_use>", "<pos>080</pos><max_use>"))
        sender = list(loops_in_order(model.root))[3].segments[0]
        self.assertEqual((sender.segment, sender.position), ("N1", 800))
        self.assertEqual(model, read_map(SMALL))

    def test_a_position_of_another_width_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", "<pos>0800</pos><max_use>", "<pos>08000</pos><max_use>"),
            "broken.xml · 999W1/GS_LOOP/ST_LOOP/HEADER/1000A/N1 · "
            '<pos> is "08000", not three or four digits · write the position as pyx12 does: 080 or 0800',
        )

    def test_a_position_that_is_not_a_number_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken_pos.xml", "<pos>0300</pos><max_use>", "<pos>3rd</pos><max_use>"),
            "broken_pos.xml · 999W1/GS_LOOP/ST_LOOP/2000/2100/N1/pos · "
            '<pos> is "3rd", not a number · write digits in <pos>',
        )

    def test_a_usage_that_is_not_r_s_or_n_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken_usage.xml", "<usage>S</usage><pos>0100", "<usage>Q</usage><pos>0100"),
            'broken_usage.xml · 999W1/GS_LOOP/ST_LOOP/2000/usage · usage is "Q" · write R, S or N',
        )

    def test_a_transaction_without_xid_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", '<transaction xid="999W1">', "<transaction>"),
            "broken.xml · transaction · <transaction> has no xid · write the xid attribute",
        )

    def test_a_transaction_without_name_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", "<name>Invented Notice 005010X999A1</name>", ""),
            "broken.xml · 999W1 · 0 <name> children, wanted 1 · write one <name>",
        )

    def test_an_unknown_child_of_valid_codes_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", "<code>AA</code>", "<bogus>AA</bogus>"),
            "broken.xml · 999W1/GS_LOOP/ST_LOOP/HEADER/1000A/N1/N101/valid_codes/bogus · "
            "<bogus> is not a child of <valid_codes> in the model · remove it, or teach the model: it knows code",
        )

    def test_an_attribute_the_reader_does_not_read_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", '<loop xid="2000">', '<loop xid="2000" foo="1">'),
            'broken.xml · 999W1/GS_LOOP/ST_LOOP/2000 · attribute "foo" of <loop> is not read by the model · '
            "remove it, or teach the model: it reads pos, repeat, type, usage, xid",
        )

    def test_a_value_written_as_attribute_and_child_must_agree(self):
        self.assertEqual(
            self.read_broken("broken.xml", '<loop xid="2000">', '<loop xid="2000" usage="N">'),
            'broken.xml · 999W1/GS_LOOP/ST_LOOP/2000/usage · usage is "N" as an attribute and "S" as a child · '
            "write usage once, or the same both ways",
        )

    def test_a_value_written_as_attribute_is_read(self):
        changed = self.read_changed(("<usage>S</usage><pos>0100", "<pos>0100"), ('<loop xid="2000">', '<loop xid="2000" usage="S">'))
        self.assertEqual(changed, read_map(SMALL))

    def test_two_elements_on_one_seq_are_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", "<usage>N</usage><seq>03</seq>", "<usage>N</usage><seq>02</seq>"),
            "broken.xml · 999W1/GS_LOOP/ST_LOOP/HEADER/1000A/N1 · seq 2 is written twice · "
            "give each element its own seq",
        )

    def test_a_file_that_is_not_xml_is_an_error_with_its_position(self):
        last = len(SMALL.read_text().splitlines()) + 1  # the parser stops after the final line break
        self.assertEqual(
            self.read_broken("broken.xml", "</transaction>", ""),
            f"broken.xml · xml · the file is not valid XML: no element found: line {last}, column 0 · "
            f"fix the XML at line {last}, column 0",
        )

    def test_a_file_that_cannot_be_opened_is_an_error(self):
        with tempfile.TemporaryDirectory() as folder:
            with self.assertRaises(MapError) as raised:
                read_map(pathlib.Path(folder) / "missing.xml")
        self.assertEqual(
            str(raised.exception),
            f"missing.xml · xml · the file cannot be read: [Errno 2] No such file or directory: "
            f"'{folder}/missing.xml' · check that it exists and can be read",
        )

    def test_a_syntax_rule_that_is_not_written_as_x12_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", "<syntax>P0304</syntax>", "<syntax>Q0304</syntax>"),
            "broken.xml · 999W1/GS_LOOP/ST_LOOP/HEADER/1000A/N1/syntax · "
            'the syntax rule "Q0304" is not a letter of E, P, C, L or R and two or more 2-digit positions · '
            "write the rule as X12 does, for example P0304",
        )

    def test_an_empty_syntax_rule_is_an_error(self):
        self.assertEqual(
            self.read_broken("broken.xml", "<syntax>P0304</syntax>", "<syntax/>"),
            "broken.xml · 999W1/GS_LOOP/ST_LOOP/HEADER/1000A/N1/syntax · "
            'the syntax rule "" is not a letter of E, P, C, L or R and two or more 2-digit positions · '
            "write the rule as X12 does, for example P0304",
        )

    def test_the_components_of_a_composite_come_in_seq_order(self):
        component = '<seq>{}</seq></element>\n              <element xid="SVC01-02">'
        model = self.read_changed((component.format("01"), component.format("03")))
        composite = list(loops_in_order(model.root))[5].segments[1].elements[0]
        self.assertEqual([p.position for p in composite.parts], [2, 3])

    def test_reading_twice_gives_equal_models(self):
        self.assertEqual(read_map(SMALL), read_map(SMALL))


if __name__ == "__main__":
    unittest.main()
