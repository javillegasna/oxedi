"""The syntax rules a segment keeps. A map states rules at each place of a segment, while a
package states them once per segment: a rule is kept when every place that could break it states
it and every element it names is defined. A place that does not state a rule, but allows no
presence of its elements that breaks it, does not count against the rule."""

from collections.abc import Callable, Sequence
from dataclasses import dataclass
from enum import Enum

from .model import SegmentPlace, Usage
from .reader import split_rule

# Whether a rule of each kind can be broken, given for the positions it names, in order, whether each
# can be present (required or situational) and whether each can be absent (situational, not used or not
# listed). The positions are free of each other, so each kind needs one pass over them.
_CAN_BREAK: dict[str, Callable[[list[bool], list[bool]], bool]] = {
    "R": lambda present, absent: all(absent),
    "E": lambda present, absent: sum(present) > 1,
    "P": lambda present, absent: any(present) and any(absent) and not (sum(present) == 1 and present == absent),
    "C": lambda present, absent: present[0] and any(absent[1:]),
    "L": lambda present, absent: present[0] and all(absent[1:]),
}


class DropReason(Enum):
    NOT_AT_EVERY_PLACE = "not at every place"
    NAMES_AN_UNDEFINED_ELEMENT = "names an undefined element"


@dataclass(frozen=True, slots=True)
class Located:
    """A segment place with where it is: the map file and the xids of its loops. `envelope` says
    the place is in an explicit loop, whose segments belong to the envelope package."""

    file: str
    loop: tuple[str, ...]
    place: SegmentPlace
    envelope: bool = False

    @property
    def label(self) -> str:
        return f"{self.file} · {'/'.join((*self.loop, self.place.segment))}"

    @property
    def key(self) -> tuple[str, tuple[str, ...], int, str, tuple[str, ...]]:
        """A total order over places, so no result depends on the order they are given in."""
        return self.file, self.loop, self.place.position, self.place.name, self.place.syntax


@dataclass(frozen=True, slots=True)
class DroppedRule:
    """`places` are the labels of the places that could break the rule and lack it
    (`NOT_AT_EVERY_PLACE`) or of the places that state it (`NAMES_AN_UNDEFINED_ELEMENT`)."""

    rule: str
    reason: DropReason
    places: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class UnstatedRule:
    """A kept rule that these places do not state, though none of them can break it."""

    rule: str
    places: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class SegmentSyntax:
    kept: tuple[str, ...]
    dropped: tuple[DroppedRule, ...]
    unstated: tuple[UnstatedRule, ...]


@dataclass(frozen=True, slots=True)
class _Stance:
    """How the places of a segment stand on one rule: the ones that lack it and the ones that state it."""

    rule: str
    lacking: tuple[Located, ...]
    stating: tuple[Located, ...]


@dataclass(frozen=True, slots=True)
class _Kept:
    """A rule that stays, with the labels of the places that do not state it."""

    rule: str
    unstated: tuple[str, ...]


def _can_break(rule: str, place: SegmentPlace) -> bool:
    """Whether some presence the place allows breaks `rule`: required elements are present, not-used
    ones absent (as are positions the place does not list), situational ones either."""
    kind, positions = split_rule(rule)
    usage = {element.position: element.usage for element in place.elements}
    present = [usage.get(p) in (Usage.REQUIRED, Usage.SITUATIONAL) for p in positions]
    absent = [usage.get(p) is not Usage.REQUIRED for p in positions]
    return _CAN_BREAK[kind](present, absent)


def _partition(ordered: Sequence[Located], rule: str) -> tuple[tuple[Located, ...], tuple[Located, ...]]:
    """The places that lack `rule` and the places that state it."""
    lacking: list[Located] = []
    stating: list[Located] = []
    for located in ordered:
        (stating if rule in located.place.syntax else lacking).append(located)
    return tuple(lacking), tuple(stating)


def _stances(ordered: Sequence[Located]) -> list[_Stance]:
    """One stance per rule, in the order of its first appearance."""
    rules = dict.fromkeys(rule for located in ordered for rule in located.place.syntax)
    return [_Stance(rule, *_partition(ordered, rule)) for rule in rules]


def _judge(stance: _Stance, defined: frozenset[int]) -> DroppedRule | _Kept:
    breakable = tuple(l.label for l in stance.lacking if _can_break(stance.rule, l.place))
    if breakable:
        return DroppedRule(stance.rule, DropReason.NOT_AT_EVERY_PLACE, breakable)
    if not set(split_rule(stance.rule)[1]) <= defined:
        return DroppedRule(stance.rule, DropReason.NAMES_AN_UNDEFINED_ELEMENT, tuple(l.label for l in stance.stating))
    return _Kept(stance.rule, tuple(l.label for l in stance.lacking))


def _split(judged: Sequence[DroppedRule | _Kept]) -> tuple[list[_Kept], list[DroppedRule]]:
    kept: list[_Kept] = []
    dropped: list[DroppedRule] = []
    for verdict in judged:
        if isinstance(verdict, _Kept):
            kept.append(verdict)
        else:
            dropped.append(verdict)
    return kept, dropped


def syntax_of(places: Sequence[Located], defined: frozenset[int]) -> SegmentSyntax:
    """The rules of the places of one segment, in the order of their first appearance."""
    ordered = sorted(places, key=lambda located: located.key)
    kept, dropped = _split([_judge(stance, defined) for stance in _stances(ordered)])
    return SegmentSyntax(
        tuple(k.rule for k in kept),
        tuple(dropped),
        tuple(UnstatedRule(k.rule, k.unstated) for k in kept if k.unstated),
    )
