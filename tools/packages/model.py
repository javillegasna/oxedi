"""The typed model of a package: its id, its header and the spec it holds."""

import re
from dataclasses import dataclass
from enum import Enum

from .maps.model import Repeat

# The author of the packages this tool writes.
AUTHOR = "oxedi"
# The envelope package's loop of one transaction set: a transaction-set package adds the
# segments of its tables to it as occurrences, and its top loops name it as their parent.
TRANSACTION = "transaction"
# The format number of a package that holds a parent list, a code list or a guide's `under`: the
# core reads those from this number on, so a package that needs none keeps its lower number.
LISTS_FORMAT = 5
# The format number of a package that holds a segment's hierarchy declaration.
HIERARCHY_FORMAT = 6
# The format number of a package based on a blocks package.
BLOCKS_FORMAT = 7
# The format number of a package whose hierarchy declaration names the child code.
CHILD_CODE_FORMAT = 8
# The format number of a package that holds an element's `max_repetitions`.
REPETITIONS_FORMAT = 9
_AUTHOR = re.compile(r"[a-z][a-z0-9-]{0,31}")
_RELEASE = re.compile(r"[0-9]{6}")
_TRANSACTION_SET = re.compile(r"[0-9]{3}")
_GUIDE = re.compile(r"[A-Z][A-Z0-9]{0,15}")


# A JSON value as `json.loads` gives it.
Json = None | bool | int | float | str | list["Json"] | dict[str, "Json"]


def layer_of(package_id: str) -> str:
    """The layer of a package id, its second part: `guide` for `oxedi/guide/005010/835/X221A1`."""
    return package_id.partition("/")[2].partition("/")[0]


class PackageError(Exception):
    """A package cannot be built: where it failed, what failed and what to do."""

    def __init__(self, where: str, problem: str, remedy: str) -> None:
        super().__init__(where, problem, remedy)
        self.where = where
        self.problem = problem
        self.remedy = remedy

    def __str__(self) -> str:
        return f"{self.where} · {self.problem} · {self.remedy}"


def _check(part: str, value: str, grammar: re.Pattern[str]) -> None:
    if not grammar.fullmatch(value):
        raise PackageError(
            f"package id {part}", f'"{value}" does not match {grammar.pattern}', "write it as the id grammar says"
        )


@dataclass(frozen=True, slots=True)
class PackageId:
    """`<author>/<layer>/<release>[/<transaction set>[/<guide>]]`; a guide needs its
    transaction set."""

    author: str
    layer: str
    release: str
    transaction_set: str | None
    guide: str | None

    def __post_init__(self) -> None:
        _check("author", self.author, _AUTHOR)
        _check("layer", self.layer, _AUTHOR)
        _check("release", self.release, _RELEASE)
        if self.transaction_set is not None:
            _check("transaction set", self.transaction_set, _TRANSACTION_SET)
        if self.guide is not None:
            _check("guide", self.guide, _GUIDE)
            if self.transaction_set is None:
                raise PackageError(
                    "package id guide", f'"{self.guide}" has no transaction set', "write the transaction set first"
                )

    def __str__(self) -> str:
        parts = (self.author, self.layer, self.release, self.transaction_set, self.guide)
        return "/".join(part for part in parts if part is not None)


@dataclass(frozen=True, slots=True)
class Header:
    format: int
    id: PackageId
    layers: tuple[str, ...]
    bases: tuple[PackageId, ...]


@dataclass(frozen=True, slots=True)
class Simple:
    """An element with a type and lengths. `position` is the element's 1-based position and
    `max_repetitions` the most times it repeats, 1 when it does not."""

    position: int
    name: str
    type: str
    min: int
    max: int
    max_repetitions: int = 1


@dataclass(frozen=True, slots=True)
class Composite:
    """An element made of components; `parts` is never empty (a composite with no components is
    not written) and no part repeats: the whole element does, up to `max_repetitions` times."""

    position: int
    name: str
    parts: tuple[Simple, ...]
    max_repetitions: int = 1


@dataclass(frozen=True, slots=True)
class Hierarchy:
    """The 1-based positions of a segment's hierarchical id, of its parent's id and of its child
    code, None when the segment has no child code."""

    id: int
    parent: int
    child_code: int | None


@dataclass(frozen=True, slots=True)
class Segment:
    id: str
    elements: tuple[Simple | Composite, ...]
    syntax: tuple[str, ...]
    hierarchy: Hierarchy | None


@dataclass(frozen=True, slots=True)
class Dictionary:
    segments: tuple[Segment, ...]


@dataclass(frozen=True, slots=True)
class DictionaryPackage:
    header: Header
    spec: Dictionary


@dataclass(frozen=True, slots=True)
class Occurrence:
    """A place of a segment in a loop; `pos` is its position in the transaction's one space and
    `block` the block the segment is a form of, when a blocks package has one for it."""

    name: str
    segment: str
    pos: int
    block: str | None = None


@dataclass(frozen=True, slots=True)
class Trigger:
    """The segment a loop opens on. `where` pairs a 1-based element position with the codes it
    may hold, one at least and sorted; empty, the segment alone opens the loop."""

    segment: str
    where: tuple[tuple[int, tuple[str, ...]], ...]


@dataclass(frozen=True, slots=True)
class Loop:
    """A loop of the transaction set; `parent` names the loops it opens in, one at least, in map
    order."""

    name: str
    parent: tuple[str, ...]
    trigger: Trigger
    occurrences: tuple[Occurrence, ...]


@dataclass(frozen=True, slots=True)
class TransactionSet:
    """`transaction` holds the occurrences the package adds to the envelope's transaction loop;
    `loops` the loops it writes, in map order."""

    transaction: tuple[Occurrence, ...]
    loops: tuple[Loop, ...]


@dataclass(frozen=True, slots=True)
class TransactionSetPackage:
    header: Header
    spec: TransactionSet


class GuideUsage(Enum):
    REQUIRED = "required"
    SITUATIONAL = "situational"


@dataclass(frozen=True, slots=True)
class Narrowing:
    """What a guide narrows of one element: `required` when every place must hold it, `codes` the
    values it may take (empty: as its base says) and `parts` a composite's components.
    `position` is the element's 1-based position."""

    position: int
    required: bool
    codes: tuple[str, ...]
    parts: tuple["Narrowing", ...]

    def narrows(self) -> bool:
        """Whether it says anything its base does not: a narrowing that does not is not written."""
        return self.required or bool(self.codes) or bool(self.parts)


@dataclass(frozen=True, slots=True)
class SegmentNarrowing:
    """What a guide narrows of a segment wherever it occurs."""

    segment: str
    elements: tuple[Narrowing, ...]


@dataclass(frozen=True, slots=True)
class Qualifier:
    """The codes an occurrence holds at its 1-based `element`, or at the 1-based `component` of it
    when the element is a composite told apart by a component, which tell it from the other
    occurrences of its segment in its loop."""

    element: int
    component: int | None
    codes: tuple[str, ...]

    @property
    def path(self) -> tuple[int, ...]:
        return (self.element,) if self.component is None else (self.element, self.component)


@dataclass(frozen=True, slots=True)
class GuideOccurrence:
    """What a guide says of an occurrence; a `max` that is `Unbounded` is not written. `qualifier`
    is absent when the occurrence is the only place of its segment in its loop or no element or
    component tells the places apart; `elements` is what its place narrows beyond the guide's segment."""

    name: str
    usage: GuideUsage
    max: Repeat
    qualifier: Qualifier | None
    elements: tuple[Narrowing, ...]


@dataclass(frozen=True, slots=True)
class GuideUnder:
    """What differs under one parent of a loop with several: its `usage` and its `max`, each
    absent when the loop's own applies there. An absent `max` is never an unbounded one."""

    parent: str
    usage: GuideUsage | None
    max: Repeat | None


@dataclass(frozen=True, slots=True)
class GuideLoop:
    """`under` lists, for each parent after the first, what differs there from `usage` and `max`,
    which are the first parent's."""

    name: str
    usage: GuideUsage
    max: Repeat
    under: tuple[GuideUnder, ...]
    occurrences: tuple[GuideOccurrence, ...]


@dataclass(frozen=True, slots=True)
class Selector:
    """The element whose codes say a file follows the guide, by its 1-based position."""

    segment: str
    element: int


@dataclass(frozen=True, slots=True)
class Guide:
    """`version` is absent when the map does not say which element selects the guide; `transaction` holds what the guide says of the envelope's transaction loop's occurrences,
    `loops` the loops of the transaction set, in map order, and `segments` what it narrows of each
    segment, in the order the map first holds them."""

    transaction: tuple[GuideOccurrence, ...]
    loops: tuple[GuideLoop, ...]
    segments: tuple[SegmentNarrowing, ...]
    version: Selector | None = None


@dataclass(frozen=True, slots=True)
class GuidePackage:
    header: Header
    spec: Guide
