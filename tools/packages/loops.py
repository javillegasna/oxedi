"""The loops a map writes into a package, walked once so that every package names them alike.

An explicit loop (interchange, group, transaction) and its segments belong to the envelope
package, so they are not written. A wrapper loop is a table of the transaction set: it is not
written either, its segments are occurrences of the envelope's transaction loop and its loops
have that loop as their parent. Every other loop is written under its xid, with its used places
named once inside it. Positions share one space: a place in the n-th table is at
n * 10000 plus its map position, and a place outside any table at its map position."""

from collections.abc import Sequence
from dataclasses import dataclass, field
from itertools import count

from .findings import Finding, FindingKind
from .maps.model import LoopKind, LoopNode, SegmentPlace, TransactionMap, Usage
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
    """The places of the envelope's transaction loop, then the written loops in map order."""

    transaction: tuple[NamedPlace, ...]
    loops: tuple[WrittenLoop, ...]
    findings: tuple[Finding, ...]


def _named(places: Sequence[tuple[Located, int]]) -> tuple[NamedPlace, ...]:
    """The used places, each with where it is and its table, named in map order."""
    used = [(at, table) for at, table in places if at.place.usage is not Usage.NOT_USED]
    names = unique([snake(at.place.name, f"{at.label} · occurrence name") for at, _ in used])
    return tuple(NamedPlace(name, table * _TABLE + at.place.position, at.place) for name, (at, table) in zip(names, used))


@dataclass
class _Walk:
    source: str
    transaction: list[tuple[Located, int]] = field(default_factory=list)
    loops: list[WrittenLoop] = field(default_factory=list)
    written: dict[str, tuple[str, ...]] = field(default_factory=dict)
    findings: list[Finding] = field(default_factory=list)

    def children(self, node: LoopNode, parent: str, here: tuple[str, ...], table: int) -> None:
        """Walks the loops under `node`; a wrapper among them is the next table."""
        tables = count(1)
        for child in node.loops:
            self.visit(child, parent, here, next(tables) if child.kind is LoopKind.WRAPPER else table)

    def visit(self, node: LoopNode, parent: str, trail: tuple[str, ...], table: int) -> None:
        here = (*trail, node.xid)
        if node.kind is LoopKind.WRAPPER:
            self.transaction += self.located(node, here, table)
        elif node.kind is LoopKind.PLAIN:
            self.write(node, parent, here, table)
            parent = node.xid
        self.children(node, parent, here, table)

    def write(self, node: LoopNode, parent: str, here: tuple[str, ...], table: int) -> None:
        """Writes the loop the first time its xid is met; a package has one loop per name, so a
        loop met again is reported, not written."""
        if node.xid in self.written:
            first = "/".join(self.written[node.xid])
            self.findings.append(Finding(FindingKind.LOOP_UNDER_TWO_PARENTS, here, f"written once, at {first}"))
            return
        self.written[node.xid] = here
        self.loops.append(WrittenLoop(node, parent, here, _named(self.located(node, here, table))))

    def located(self, node: LoopNode, here: tuple[str, ...], table: int) -> list[tuple[Located, int]]:
        return [(Located(self.source, here, place), table) for place in node.segments]


def loops(model: TransactionMap) -> Loops:
    """The loops `model` writes, its top loop's parent the envelope's transaction loop."""
    walk = _Walk(model.source)
    walk.visit(model.root, TRANSACTION, (), 0)
    return Loops(_named(walk.transaction), tuple(walk.loops), tuple(walk.findings))
