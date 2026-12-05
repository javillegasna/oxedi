import unittest
from itertools import product

from tools.packages.maps.model import Bounded, ElementPlace, SegmentPlace, Usage
from tools.packages.maps.syntax import (
    _can_break,
    DropReason,
    DroppedRule,
    Located,
    SegmentSyntax,
    UnstatedRule,
    syntax_of,
)

DEFINED = frozenset({1, 2, 3, 4})
R, S, N = Usage.REQUIRED, Usage.SITUATIONAL, Usage.NOT_USED


def place(position, *syntax, usages=None, loop="1000A", file="a.xml"):
    """A place of N1 whose elements have `usages` (position to usage); every element is situational
    when none are given."""
    usages = usages or {1: S, 2: S, 3: S, 4: S}
    elements = tuple(
        ElementPlace(p, "98", "E", u, (), None, Bounded(1), (), False, ()) for p, u in sorted(usages.items())
    )
    segment = SegmentPlace("N1", "Name", R, position, Bounded(1), elements, syntax)
    return Located(file, (loop,), segment)


class SyntaxTest(unittest.TestCase):
    def test_a_rule_every_place_states_is_kept(self):
        result = syntax_of([place(100, "P0304", "C0201"), place(200, "C0201", "P0304")], DEFINED)
        self.assertEqual(result, SegmentSyntax(("P0304", "C0201"), (), ()))

    def test_a_rule_one_place_lacks_is_dropped_with_the_places_that_lack_it(self):
        places = [place(100, "P0304", loop="A"), place(200, "P0304", "C0201", loop="B"), place(300, loop="C")]
        self.assertEqual(
            syntax_of(places, DEFINED),
            SegmentSyntax(
                (),
                (
                    DroppedRule("P0304", DropReason.NOT_AT_EVERY_PLACE, ("a.xml · C/N1",)),
                    DroppedRule("C0201", DropReason.NOT_AT_EVERY_PLACE, ("a.xml · A/N1", "a.xml · C/N1")),
                ),
                (),
            ),
        )

    def test_a_rule_that_names_an_undefined_element_is_dropped(self):
        places = [place(100, "P0304", "L020405", loop="A"), place(200, "P0304", "L020405", loop="B")]
        self.assertEqual(
            syntax_of(places, DEFINED),
            SegmentSyntax(
                ("P0304",),
                (DroppedRule("L020405", DropReason.NAMES_AN_UNDEFINED_ELEMENT, ("a.xml · A/N1", "a.xml · B/N1")),),
                (),
            ),
        )

    def test_the_order_of_the_places_does_not_change_the_result(self):
        places = [place(100, "P0304", "C0201"), place(200, "C0201", "P0304"), place(300, "P0304")]
        self.assertEqual(syntax_of(places, DEFINED), syntax_of(places[::-1], DEFINED))

    def test_places_alike_but_for_the_order_of_their_rules_give_one_result(self):
        first = place(100, "P0304", "C0201")
        second = place(100, "C0201", "P0304")
        self.assertEqual(syntax_of([first, second], DEFINED), syntax_of([second, first], DEFINED))

    def test_a_place_that_cannot_break_a_rule_does_not_count_against_it(self):
        stating = place(100, "C0102", loop="A")
        lacking = place(200, usages={1: N, 2: R, 3: S, 4: S}, loop="B")
        self.assertEqual(
            syntax_of([stating, lacking], DEFINED),
            SegmentSyntax(("C0102",), (), (UnstatedRule("C0102", ("a.xml · B/N1",)),)),
        )

    def test_a_place_that_could_break_a_rule_it_lacks_drops_it(self):
        stating = place(100, "C0102", loop="A")
        vacuous = place(200, usages={1: N, 2: S}, loop="B")
        could = place(300, usages={1: R, 2: S}, loop="C")
        self.assertEqual(
            syntax_of([stating, vacuous, could], DEFINED),
            SegmentSyntax((), (DroppedRule("C0102", DropReason.NOT_AT_EVERY_PLACE, ("a.xml · C/N1",)),), ()),
        )

    def test_each_kind_of_rule_is_vacuous_or_breakable_by_its_meaning(self):
        # rule: (usages that allow no breaking, usages that allow it)
        table = {
            "P0102": ({1: N, 2: N}, {1: S, 2: S}),
            "R0102": ({1: R, 2: N}, {1: S, 2: S}),
            "E0102": ({1: N, 2: S}, {1: S, 2: S}),
            "C0102": ({1: N, 2: S}, {1: R, 2: S}),
            "L010203": ({1: N, 2: S, 3: S}, {1: R, 2: S, 3: S}),
        }
        for rule, (vacuous, breakable) in table.items():
            stating = place(100, rule, loop="A")
            with self.subTest(rule=rule, usages="vacuous"):
                result = syntax_of([stating, place(200, usages=vacuous, loop="B")], DEFINED)
                self.assertEqual((result.kept, result.dropped), ((rule,), ()))
            with self.subTest(rule=rule, usages="breakable"):
                result = syntax_of([stating, place(200, usages=breakable, loop="B")], DEFINED)
                self.assertEqual((result.kept, result.dropped[0].reason), ((), DropReason.NOT_AT_EVERY_PLACE))

    def test_the_closed_form_agrees_with_every_presence(self):
        broken = {
            "P": lambda on: any(on) and not all(on),
            "R": lambda on: not any(on),
            "E": lambda on: sum(on) > 1,
            "C": lambda on: on[0] and not all(on[1:]),
            "L": lambda on: on[0] and not any(on[1:]),
        }
        for kind, check in broken.items():
            for size in range(2, 5):
                for usages in product((R, S, N, None), repeat=size):
                    rule = kind + "".join(f"{p:02d}" for p in range(1, size + 1))
                    listed = {9: N, **{p: u for p, u in enumerate(usages, 1) if u is not None}}
                    free = [p for p in range(1, size + 1) if listed.get(p) is S]
                    every = (
                        check([dict(zip(free, chosen)).get(p, listed.get(p) is R) for p in range(1, size + 1)])
                        for chosen in product((False, True), repeat=len(free))
                    )
                    with self.subTest(rule=rule, usages=usages):
                        self.assertEqual(_can_break(rule, place(100, usages=listed).place), any(every))

    def test_a_rule_of_twenty_positions_is_judged_without_enumerating(self):
        every = {p: S for p in range(1, 21)}
        names = "".join(f"{p:02d}" for p in range(1, 21))
        self.assertTrue(_can_break("E" + names, place(100, usages=every).place))
        self.assertFalse(_can_break("R" + names, place(100, usages={**every, 1: R}).place))
