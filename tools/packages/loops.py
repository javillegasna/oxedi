"""The loops a map writes into a package, walked once so that every package names them alike.

An explicit loop (interchange, group, transaction) and its segments belong to the envelope
package, so they are not written; its used places are kept apart, as a guide narrows them. A
wrapper loop is a table of the transaction set: it is not written either, its segments are
occurrences of the envelope's transaction loop and its loops have that loop as their parent.
Every other loop is written under its xid, with its used places named once inside it. Positions
share one space: a place in the n-th table is at n * 10000 plus its map position, and a place
outside any table at its map position."""

from collections.abc import Sequence
from dataclasses import dataclass, field, fields
from enum import Enum
from itertools import count

from .findings import Finding, FindingKind
from .maps.model import Bounded, LoopKind, LoopNode, SegmentPlace, TransactionMap, Unbounded, Usage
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
class WrittenLoop:
    """A loop a package writes: `node` is the map loop, `parent` the name of the loop it opens in
    and `path` the xids from the map's top loop down to it."""

    node: LoopNode
    parent: str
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


def _differences(written: LoopNode, again: LoopNode) -> list[str]:
    """How the copy met again differs from the written one, field by field."""
    pairs = [(f.name, getattr(written, f.name), getattr(again, f.name)) for f in fields(LoopNode)]
    return [_field(name, there, here) for name, there, here in pairs if there != here]


@dataclass
class _Walk:
    source: str
    transaction: list[tuple[Located, int]] = field(default_factory=list)
    envelope: list[SegmentPlace] = field(default_factory=list)
    loops: list[WrittenLoop] = field(default_factory=list)
    written: dict[str, tuple[tuple[str, ...], LoopNode]] = field(default_factory=dict)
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
        """Writes the loop the first time its xid is met; a package has one loop per name, so a
        loop met again is reported with how it differs from the written one, not written."""
        if node.xid in self.written:
            self.findings.append(Finding(FindingKind.LOOP_UNDER_TWO_PARENTS, here, self.again(node)))
            return
        self.written[node.xid] = (here, node)
        self.loops.append(WrittenLoop(node, parent, here, _named(self.located(node, here, table))))

    def again(self, node: LoopNode) -> str:
        """What a loop met again says: where it was written and how this copy differs from that one."""
        first, written = self.written[node.xid]
        read = "a copy under this parent is read under that one, with no diagnostic"
        differing = _differences(written, node)
        if not differing:
            return f"written once, at {'/'.join(first)}, which this copy equals; {read}"
        return f"written once, at {'/'.join(first)}; {read}; {'; '.join(differing)}; equal otherwise"

    def located(self, node: LoopNode, here: tuple[str, ...], table: int) -> list[tuple[Located, int]]:
        return [(Located(self.source, here, place), table) for place in node.segments]


def loops(model: TransactionMap) -> Loops:
    """The loops `model` writes, its top loop's parent the envelope's transaction loop."""
    walk = _Walk(model.source)
    walk.visit(model.root, TRANSACTION, (), 0)
    return Loops(_named(walk.transaction), tuple(walk.loops), tuple(walk.envelope), tuple(walk.findings))
