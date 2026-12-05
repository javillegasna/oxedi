import unittest

from tools.packages.model import PackageError
from tools.packages.render import DICTIONARY, Block, Flush, Headed, Layout, Line, Rows, Spaced, Tailed, render


def layout(*forms):
    return Layout(forms, ())


class RenderTest(unittest.TestCase):
    def test_each_form_writes_its_shape(self):
        cases = [
            ("Block", {"a": 1, "b": [1, 2]}, layout(((), Block())), ["{", '  "a": 1,', '  "b": [1, 2]', "}"]),
            ("Line", {"a": 1, "b": "é"}, layout(((), Line())), ['{"a": 1, "b": "é"}']),
            (
                "Spaced",
                {"trigger": {"segment": "N1", "where": {"1": "PR"}}},
                layout(((), Block()), (("trigger",), Spaced())),
                ["{", '  "trigger": { "segment": "N1", "where": {"1": "PR"} }', "}"],
            ),
            (
                "Headed",
                {"segments": {"N1": {"elements": {"1": {"name": "a"}}, "syntax": ["P0102"]}}},
                layout(((), Block()), (("segments",), Block()), (("segments", "N1"), Headed("elements"))),
                ["{", '  "segments": {', '    "N1": { "elements": {', '      "1": {"name": "a"}', '    }, "syntax": ["P0102"] }', "  }", "}"],
            ),
            (
                "Tailed",
                {"1": {"name": "c", "composite": {"1": {"name": "a"}, "2": {"name": "b"}}}},
                layout(((), Block()), (("1",), Tailed("composite"))),
                ["{", '  "1": {"name": "c", "composite": {', '    "1": {"name": "a"},', '    "2": {"name": "b"}', "  }}", "}"],
            ),
            (
                "Tailed without its key",
                {"1": {"name": "a", "type": "AN"}},
                layout(((), Block()), (("1",), Tailed("composite"))),
                ["{", '  "1": {"name": "a", "type": "AN"}', "}"],
            ),
            (
                "Headed and Tailed over a null",
                {"segments": {"RDM": None, "N4": {"elements": {"7": None}}}},
                layout(
                    ((), Block()),
                    (("segments",), Block()),
                    (("segments", "*"), Headed("elements")),
                    (("segments", "*", "elements", "*"), Tailed("composite")),
                ),
                ["{", '  "segments": {', '    "RDM": null,', '    "N4": { "elements": {', '      "7": null', "    } }", "  }", "}"],
            ),
            (
                "Rows",
                {"rows": [["a", 1], ["b", 2]]},
                layout(((), Block()), (("rows",), Rows())),
                ["{", '  "rows": [', '    ["a", 1],', '    ["b", 2]', "  ]", "}"],
            ),
            (
                "Flush",
                {"spec": {"a": 1, "b": 2}},
                layout(((), Block()), (("spec",), Flush())),
                ["{", '  "spec": {', '  "a": 1,', '  "b": 2', "}", "}"],
            ),
        ]
        for name, value, shape, lines in cases:
            with self.subTest(form=name):
                self.assertEqual(render(value, shape), "\n".join(lines) + "\n")

    def test_positions_are_written_in_numeric_order(self):
        value = {"11": "k", "5": "e", "4-1": "d1", "4": "d"}
        self.assertEqual(render(value, layout()), '{"4": "d", "4-1": "d1", "5": "e", "11": "k"}\n')

    def test_a_key_the_order_lists_comes_first(self):
        value = {"spec": {"segments": {"N1": {"elements": {"1": {"max": 1, "name": "a"}}}}}}
        self.assertIn('      "1": {"name": "a", "max": 1}\n', render(value, DICTIONARY))

    def test_other_keys_keep_their_order_after_the_listed_ones(self):
        value = {"package": {"zeta": 1, "id": "x", "alpha": 2, "format": 4}}
        lines = render(value, DICTIONARY).splitlines()[1:7]
        self.assertEqual(lines, ['  "package": {', '    "format": 4,', '    "id": "x",', '    "zeta": 1,', '    "alpha": 2', "  }"])

    def test_headed_and_tailed_refuse_a_value_that_is_neither_an_object_nor_null(self):
        for form in (Headed("elements"), Tailed("composite")):
            with self.subTest(form=form):
                with self.assertRaises(PackageError) as raised:
                    render({"REF": "x"}, layout(((), Block()), (("REF",), form)))
                self.assertEqual(
                    str(raised.exception),
                    f"layout /REF · {form} writes an object and the value is a text "
                    "· give the path a form that writes a text",
                )

    def test_a_form_that_does_not_fit_its_value_is_refused(self):
        with self.assertRaises(PackageError) as raised:
            render({"spec": [1, 2]}, layout(((), Block()), (("spec",), Flush())))
        self.assertEqual(
            str(raised.exception),
            "layout /spec · Flush() writes an object and the value is a list · give the path a form that writes a list",
        )
