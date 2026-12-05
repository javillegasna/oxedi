"""The typed model of a pyx12 map. An element place's `position` is its 1-based `seq`; a loop's
or a segment place's is the map's `pos` as written (0100 is 100)."""

from dataclasses import dataclass
from enum import Enum


class Usage(Enum):
    REQUIRED = "R"
    SITUATIONAL = "S"
    NOT_USED = "N"


class LoopKind(Enum):
    EXPLICIT = "explicit"
    WRAPPER = "wrapper"
    PLAIN = "plain"


@dataclass(frozen=True, slots=True)
class Bounded:
    count: int


@dataclass(frozen=True, slots=True)
class Unbounded:
    """`>1` in a map."""


Repeat = Bounded | Unbounded


@dataclass(frozen=True, slots=True)
class ElementPlace:
    """An element, or a composite (`composite`) with its components in `parts`: a composite a map
    does not use has none."""

    position: int
    data_element: str
    name: str
    usage: Usage
    codes: tuple[str, ...]
    external_codes: str | None
    repeat: Repeat
    regex: tuple[str, ...]
    composite: bool
    parts: tuple["ElementPlace", ...]


@dataclass(frozen=True, slots=True)
class SegmentPlace:
    segment: str
    name: str
    usage: Usage
    position: int
    max_use: Repeat
    elements: tuple[ElementPlace, ...]
    syntax: tuple[str, ...]


@dataclass(frozen=True, slots=True)
class LoopNode:
    xid: str
    name: str
    kind: LoopKind
    usage: Usage
    position: int
    repeat: Repeat
    segments: tuple[SegmentPlace, ...]
    loops: tuple["LoopNode", ...]


@dataclass(frozen=True, slots=True)
class TransactionMap:
    transaction_set: str
    release: str
    guide: str
    source: str
    xid: str
    root: LoopNode
