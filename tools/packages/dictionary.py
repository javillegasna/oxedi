"""The dictionary package of a release, from the maps of its transaction sets. A segment holds the
union of its places over every map; what a map states per place and a package states once is
taken as the model's rules say, and what is not carried over is a finding. Code lists are not
written: a map's codes narrow the standard, which is the guide's work."""

from collections.abc import Mapping, Sequence
from dataclasses import dataclass, replace

from .findings import Finding, FindingKind
from .maps.dataele import DataElement, check
from .maps.errors import MapError
from .maps.model import Bounded, ElementPlace, TransactionMap
from .maps.places import group_by, own_places
from .maps.refs import pos
from .maps.syntax import Located, SegmentSyntax, syntax_of
from .model import (
    AUTHOR,
    CHILD_CODE_FORMAT,
    HIERARCHY_FORMAT,
    REPETITIONS_FORMAT,
    Composite,
    Dictionary,
    DictionaryPackage,
    Header,
    Hierarchy,
    PackageId,
    Segment,
    Simple,
)
from .names import snake, unique

FORMAT = 4
# The X12 data elements 628 (hierarchical id number) and 734 (hierarchical parent id number): a
# segment whose places carry both declares which of its elements are a level's id and parent, and,
# when they carry 736 (hierarchical child code), which is its child code.
HIERARCHICAL_ID = "628"
HIERARCHICAL_PARENT = "734"
HIERARCHICAL_CHILD_CODE = "736"


def _release(maps: Sequence[TransactionMap]) -> str:
    """The release the maps share; raises `MapError` for no map or for two releases."""
    if not maps:
        raise MapError("(no map file)", ("dictionary",), "the dictionary was given no map", "give the maps of one release")
    first = maps[0]
    for other in maps[1:]:
        if other.release != first.release:
            raise MapError(
                other.source,
                (other.transaction_set,),
                f'release {other.release} differs from release {first.release} of {first.source}',
                "give the maps of one release",
            )
    return first.release


@dataclass(frozen=True, slots=True)
class _Seen:
    """An element place with where it is."""

    located: Located
    place: ElementPlace


def _by_position(seen: Sequence[_Seen]) -> list[list[_Seen]]:
    groups: dict[int, list[_Seen]] = {}
    for one in seen:
        groups.setdefault(one.place.position, []).append(one)
    return [groups[position] for position in sorted(groups)]


def _label(seen: Sequence[_Seen], where: tuple[str, ...]) -> str:
    """The first place's label with the element's reference: `file · loops/SVC01-02`."""
    return seen[0].located.label + "-".join(where[1:])


def _labels(seen: Sequence[_Seen]) -> str:
    return ", ".join(one.located.label for one in seen)


class _Reader:
    def __init__(self, data_elements: Mapping[str, DataElement]) -> None:
        self.data_elements = data_elements
        self.findings: list[Finding] = []

    def _conflict(self, kind: FindingKind, where: tuple[str, ...], what: str, seen: Sequence[_Seen], values: Sequence[str]) -> None:
        """Reports `what` the places of one position give differently, naming each value and where
        the places are."""
        if len(values) > 1:
            self.findings.append(Finding(kind, where, f"places give {what} {', '.join(values)}; the first is used, at: {_labels(seen)}"))

    def _simple(self, seen: Sequence[_Seen], where: tuple[str, ...]) -> Simple:
        numbers = sorted({one.place.data_element for one in seen})
        self._conflict(FindingKind.CONFLICTING_DATA_ELEMENTS, where, "the data elements", seen, numbers)
        element = self.data_elements[numbers[0]]
        name = snake(element.name, f"{_label(seen, where)} · name of data element {element.number}")
        return Simple(seen[0].place.position, name, element.type, element.min_length, element.max_length)

    def _parts(self, seen: Sequence[_Seen], where: tuple[str, ...]) -> tuple[Simple, ...]:
        groups = _by_position([_Seen(one.located, part) for one in seen for part in one.place.parts])
        parts = [self._simple(group, (*where, pos(group[0].place.position))) for group in groups]
        names = unique([part.name for part in parts])
        return tuple(Simple(p.position, name, p.type, p.min, p.max) for p, name in zip(parts, names))

    def _composite(self, seen: Sequence[_Seen], where: tuple[str, ...]) -> Composite | None:
        numbers = sorted({one.place.data_element for one in seen})
        self._conflict(FindingKind.CONFLICTING_DATA_ELEMENTS, where, "the composite data elements", seen, numbers)
        names = sorted({one.place.name for one in seen})
        self._conflict(FindingKind.CONFLICTING_NAMES, where, "the names", seen, names)
        parts = self._parts(seen, where)
        if not parts:
            self.findings.append(
                Finding(FindingKind.COMPOSITE_WITHOUT_COMPONENTS, where, f"no place gives it components, so it is not written, at: {_labels(seen)}")
            )
            return None
        return Composite(seen[0].place.position, snake(names[0], f"{_label(seen, where)} · composite name"), parts)

    def element(self, seen: Sequence[_Seen], where: tuple[str, ...]) -> Simple | Composite | None:
        """The element of one position over its places; None for a composite no place breaks
        into components, which has nothing to write."""
        built = self._composite(seen, where) if _is_composite(seen, where) else self._simple(seen, where)
        return None if built is None else replace(built, max_repetitions=self._repetitions(seen, where))

    def _repetitions(self, seen: Sequence[_Seen], where: tuple[str, ...]) -> int:
        """The most times the element repeats at any place, which a guide may narrow; places that
        differ are a finding."""
        counts = sorted({_count(one, where) for one in seen}, reverse=True)
        if len(counts) > 1:
            given = ", ".join(str(count) for count in counts)
            detail = f"places give the repeats {given}; the largest is used, at: {_labels(seen)}"
            self.findings.append(Finding(FindingKind.CONFLICTING_REPETITIONS, where, detail))
        return counts[0]

    def elements(self, segment_id: str, places: Sequence[Located]) -> tuple[Simple | Composite, ...]:
        """The elements of a segment over its places, by position, each name once."""
        groups = _by_position([_Seen(located, e) for located in places for e in located.place.elements])
        built = [self.element(group, (segment_id, pos(group[0].place.position))) for group in groups]
        return _renamed([element for element in built if element is not None])

    def segment(self, segment_id: str, places: Sequence[Located]) -> Segment | None:
        elements = self.elements(segment_id, places)
        syntax = syntax_of(places, frozenset(e.position for e in elements))
        self.findings += _syntax_findings(segment_id, syntax)
        if elements:
            return Segment(segment_id, elements, syntax.kept, self._hierarchy(segment_id, places))
        labels = ", ".join(located.label for located in places)
        detail = f"no place gives it an element, so it is not written, at: {labels}"
        self.findings.append(Finding(FindingKind.SEGMENT_WITHOUT_ELEMENTS, (segment_id,), detail))
        return None

    def _position_of(self, segment_id: str, places: Sequence[Located], data_element: str, declares: str) -> int | None:
        """The one position whose places carry `data_element`; None when none does, and None with a
        finding when it sits at several positions, which leaves the segment without what it
        `declares`."""
        found = [(e.position, located.label) for located in places for e in located.place.elements if e.data_element == data_element]
        positions = sorted({position for position, _ in found})
        if len(positions) > 1:
            at = ", ".join(segment_id + pos(position) for position in positions)
            labels = ", ".join(dict.fromkeys(label for _, label in found))
            detail = f"data element {data_element} sits at {at}, so the segment declares no {declares}, at: {labels}"
            self.findings.append(Finding(FindingKind.HIERARCHY_AT_SEVERAL_POSITIONS, (segment_id,), detail))
        return positions[0] if len(positions) == 1 else None

    def _hierarchy(self, segment_id: str, places: Sequence[Located]) -> Hierarchy | None:
        """The hierarchy a segment declares: the positions of its hierarchical id and parent, both
        present, each at one position, and of its child code when it has one."""
        id_position = self._position_of(segment_id, places, HIERARCHICAL_ID, "hierarchy")
        parent_position = self._position_of(segment_id, places, HIERARCHICAL_PARENT, "hierarchy")
        if id_position is None or parent_position is None:
            return None
        child_code = self._position_of(segment_id, places, HIERARCHICAL_CHILD_CODE, "child code")
        return Hierarchy(id_position, parent_position, child_code)


def _is_composite(seen: Sequence[_Seen], where: tuple[str, ...]) -> bool:
    """Whether the places of one position are composites; raises `MapError` when some are and some
    are not."""
    composites = [one for one in seen if one.place.composite]
    if composites and len(composites) < len(seen):
        plain = [one for one in seen if not one.place.composite]
        raise MapError(
            seen[0].located.file,
            (*seen[0].located.loop, *where),
            f"position {where[-1]} is a composite at {_labels(composites)} and an element at {_labels(plain)}",
            "make every map give the position one kind",
        )
    return bool(composites)


def _count(one: _Seen, where: tuple[str, ...]) -> int:
    """The element's repeat at one place; raises `MapError` for one with no limit."""
    if isinstance(one.place.repeat, Bounded):
        return one.place.repeat.count
    raise MapError(
        one.located.file,
        (*one.located.loop, *where),
        "the element repeats without a limit",
        "give its repeat a number, which the package writes as max_repetitions",
    )


def _syntax_findings(segment_id: str, syntax: SegmentSyntax) -> list[Finding]:
    dropped = [
        Finding(FindingKind.DROPPED_RULE, (segment_id, d.rule), f"{d.reason.value}: {', '.join(d.places)}")
        for d in syntax.dropped
    ]
    unstated = [
        Finding(
            FindingKind.UNSTATED_RULE,
            (segment_id, u.rule),
            f"kept, though no presence of its elements breaks it at: {', '.join(u.places)}",
        )
        for u in syntax.unstated
    ]
    return dropped + unstated


def _renamed(elements: Sequence[Simple | Composite]) -> tuple[Simple | Composite, ...]:
    names = unique([e.name for e in elements])
    return tuple(_rename(e, name) for e, name in zip(elements, names))


def _rename(element: Simple | Composite, name: str) -> Simple | Composite:
    return replace(element, name=name)


def _format(segments: Sequence[Segment]) -> int:
    """The lowest format that reads what the segments declare."""
    if any(element.max_repetitions > 1 for segment in segments for element in segment.elements):
        return REPETITIONS_FORMAT
    hierarchies = [s.hierarchy for s in segments if s.hierarchy is not None]
    if any(h.child_code is not None for h in hierarchies):
        return CHILD_CODE_FORMAT
    return HIERARCHY_FORMAT if hierarchies else FORMAT


def dictionary(
    maps: Sequence[TransactionMap],
    data_elements: Mapping[str, DataElement],
    author: str = AUTHOR,
) -> tuple[DictionaryPackage, tuple[Finding, ...]]:
    """The dictionary of the maps' release, under `author`. Maps are taken by source name, so their order does not
    change the package."""
    ordered = sorted(maps, key=lambda m: (m.source, m.xid, m.guide))
    release = _release(ordered)
    for model in ordered:
        check(model, data_elements)
    places = group_by(own_places(ordered), lambda located: located.place.segment)
    reader = _Reader(data_elements)
    built = [reader.segment(segment_id, places[segment_id]) for segment_id in sorted(places)]
    segments = tuple(s for s in built if s is not None)
    header = Header(
        _format(segments),
        PackageId(author, "dictionary", release, None, None),
        ("dictionary",),
        (PackageId(AUTHOR, "envelope", release, None, None),),
    )
    package = DictionaryPackage(header, Dictionary(segments))
    return package, tuple(reader.findings)
