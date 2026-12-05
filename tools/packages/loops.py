"""The loops a map writes into a package, walked once so that every package names them alike.

An explicit loop (interchange, group, transaction) and its segments belong to the envelope
package, so they are not written; its used places are kept apart, as a guide narrows them. A
wrapper loop is a table of the transaction set: it is not written either, its segments are
occurrences of the envelope's transaction loop and its loops have that loop as their parent.
Every other loop is written under its xid, with its used places named once inside it and each
parent the map places it under. Positions share one space: a place in the n-th table is at
n * 10000 plus its map position, and a place outside any table at its map position."""

from collections.abc import Sequence
from dataclasses import dataclass, field, fields
from enum import Enum
from itertools import count

from .findings import Finding, FindingKind
from .maps.model import Bounded, LoopKind, LoopNode, Repeat, SegmentPlace, TransactionMap, Unbounded, Usage
from .maps.syntax import Located
from .model import TRANSACTION
from .names import snake, unique

_TABLE = 10000


@dataclass(frozen=True, slots=True)
class NamedPlace:
    """A used segment place with its occurrence name and its position in the transaction."""

    name: str
    pos: int
    place: SegmentPlace


@dataclass(frozen=True, slots=True)
class Copy:
    """A copy of a loop met under one more parent: the usage and repeat the map gives it there."""

    parent: str
    usage: Usage
    repeat: Repeat


@dataclass(frozen=True, slots=True)
class WrittenLoop:
    """A loop a package writes: `node` is the map loop at its first place, `parents` the names of
    the loops it opens in (the first place's parent, then each other one it was met under, in map
    order), `copies` what the map says of it under each parent after the first, and `path` the
    xids from the map's top loop down to its first place."""

    node: LoopNode
    parents: tuple[str, ...]
    copies: tuple[Copy, ...]
    path: tuple[str, ...]
    places: tuple[NamedPlace, ...]


@dataclass(frozen=True, slots=True)
class Loops:
    """The places of the envelope's transaction loop, then the written loops in map order.
    `envelope` holds the used places of the explicit loops, which no package of a map writes as
    occurrences but whose elements a guide narrows."""

    transaction: tuple[NamedPlace, ...]
    loops: tuple[WrittenLoop, ...]
    envelope: tuple[SegmentPlace, ...]
    findings: tuple[Finding, ...]


def _named(places: Sequence[tuple[Located, int]]) -> tuple[NamedPlace, ...]:
    """The used places, each with where it is and its table, named in map order."""
    used = [(at, table) for at, table in places if at.place.usage is not Usage.NOT_USED]
    names = unique([snake(at.place.name, f"{at.label} · occurrence name") for at, _ in used])
    return tuple(NamedPlace(name, table * _TABLE + at.place.position, at.place) for name, (at, table) in zip(names, used))


def _shown(value: object) -> str:
    if isinstance(value, Enum):
        return value.name.lower().replace("_", " ")
    if isinstance(value, Bounded):
        return str(value.count)
    return "unbounded" if isinstance(value, Unbounded) else str(value)


def _field(name: str, there: object, here: object) -> str:
    """How one field of two copies of a loop differs; a tuple of segments or loops is not shown."""
    if isinstance(there, tuple):
        return f"its {name} differ"
    return f"its {name} is {_shown(there)} there and {_shown(here)} here"


# What a guide may say per parent; any other field of a copy must equal the written loop's.
_PER_PARENT = frozenset({"usage", "repeat"})
_ONE_SUBTREE = "the format holds one subtree per loop, so this copy is not written"


def _differing(written: LoopNode, again: LoopNode) -> dict[str, tuple[object, object]]:
    """The fields in which the copy met again differs from the written loop, each with both values."""
    pairs = {f.name: (getattr(written, f.name), getattr(again, f.name)) for f in fields(LoopNode)}
    return {name: pair for name, pair in pairs.items() if pair[0] != pair[1]}


def _fits(differing: dict[str, tuple[object, object]], written: LoopNode, again: LoopNode, same_parent: bool) -> bool:
    """Whether the copy needs nothing the format lacks. Under a parent already met it must equal
    the written loop; under another it may differ in usage and repeat, but an unbounded repeat
    cannot replace a bounded one, as an `under` that leaves its `max` out keeps the loop's."""
    if same_parent:
        return not differing
    unbounded_over_bounded = isinstance(written.repeat, Bounded) and isinstance(again.repeat, Unbounded)
    return differing.keys() <= _PER_PARENT and not unbounded_over_bounded


@dataclass
class _Written:
    """A loop written at its first place, and the parents it was met under after it."""

    node: LoopNode
    path: tuple[str, ...]
    places: tuple[NamedPlace, ...]
    parents: list[str]
    copies: list[Copy] = field(default_factory=list)

    def refusal(self, again: LoopNode, parent: str) -> str | None:
        """Why the copy met again cannot be the loop's, with where it was written and how the copy
        differs; absent when the copy adds nothing or only a parent."""
        differing = _differing(self.node, again)
        if _fits(differing, self.node, again, parent in self.parents):
            return None
        said = "; ".join(_field(name, *pair) for name, pair in differing.items())
        return f"written once, at {'/'.join(self.path)}; {said}; equal otherwise; {_ONE_SUBTREE}"

    def meet(self, again: LoopNode, parent: str) -> None:
        """Adds the parent of a copy that `refusal` accepted, unless the loop has it already."""
        if parent not in self.parents:
            self.parents.append(parent)
            self.copies.append(Copy(parent, again.usage, again.repeat))

    def freeze(self) -> WrittenLoop:
        return WrittenLoop(self.node, tuple(self.parents), tuple(self.copies), self.path, self.places)


@dataclass
class _Walk:
    source: str
    transaction: list[tuple[Located, int]] = field(default_factory=list)
    envelope: list[SegmentPlace] = field(default_factory=list)
    written: dict[str, _Written] = field(default_factory=dict)
    findings: list[Finding] = field(default_factory=list)

    def children(self, node: LoopNode, parent: str, here: tuple[str, ...], table: int) -> None:
        """Walks the loops under `node`; a wrapper among them is the next table. A plain loop the
        map does not use is not written, nor anything under it, as a place it does not use is not."""
        tables = count(1)
        for child in node.loops:
            if child.kind is not LoopKind.PLAIN or child.usage is not Usage.NOT_USED:
                self.visit(child, parent, here, next(tables) if child.kind is LoopKind.WRAPPER else table)

    def visit(self, node: LoopNode, parent: str, trail: tuple[str, ...], table: int) -> None:
        here = (*trail, node.xid)
        if node.kind is LoopKind.WRAPPER:
            self.transaction += self.located(node, here, table)
        elif node.kind is LoopKind.PLAIN:
            self.write(node, parent, here, table)
            parent = node.xid
        else:
            self.envelope += [place for place in node.segments if place.usage is not Usage.NOT_USED]
        self.children(node, parent, here, table)

    def write(self, node: LoopNode, parent: str, here: tuple[str, ...], table: int) -> None:
        """Writes the loop the first time its xid is met. A copy met again adds its parent when
        it differs from the written loop in usage or repeat only; any other difference is
        reported, as a package has one subtree per loop."""
        held = self.written.get(node.xid)
        if held is None:
            places = _named(self.located(node, here, table))
            self.written[node.xid] = _Written(node, here, places, [parent])
            return
        reason = held.refusal(node, parent)
        if reason is None:
            held.meet(node, parent)
        else:
            self.findings.append(Finding(FindingKind.LOOP_UNDER_TWO_PARENTS, here, reason))

    def located(self, node: LoopNode, here: tuple[str, ...], table: int) -> list[tuple[Located, int]]:
        return [(Located(self.source, here, place), table) for place in node.segments]


def loops(model: TransactionMap) -> Loops:
    """The loops `model` writes, its top loop's parent the envelope's transaction loop."""
    walk = _Walk(model.source)
    walk.visit(model.root, TRANSACTION, (), 0)
    written = tuple(held.freeze() for held in walk.written.values())
    return Loops(_named(walk.transaction), written, tuple(walk.envelope), tuple(walk.findings))
