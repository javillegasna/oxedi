"""The dictionary package of a release, from the maps of its transaction sets. A segment holds the
union of its places over every map; what a map states per place and a package states once is
taken as the model's rules say, and what is not carried over is a finding. Code lists are not
written: a map's codes narrow the standard, which is the guide's work."""

import re
from collections.abc import Iterator, Mapping, Sequence
from dataclasses import dataclass

from .maps.dataele import DataElement, check
from .maps.errors import MapError
from .maps.model import ElementPlace, LoopKind, LoopNode, TransactionMap
from .maps.syntax import Located, SegmentSyntax, syntax_of
from .model import (
    Composite,
    Dictionary,
    DictionaryPackage,
    Finding,
    FindingKind,
    Header,
    PackageId,
    Segment,
    Simple,
)

FORMAT = 4
AUTHOR = "oxedi"


def _snake(text: str) -> str:
    return re.sub(r"[^a-z0-9]+", "_", text.lower()).strip("_")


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


def _segments(loop: LoopNode, file: str, trail: tuple[str, ...] = ()) -> Iterator[Located]:
    """The segment places under `loop`, each with its map file and loop path. The segments of an
    explicit loop (ISA, GS, ST and their trailers) belong to the envelope package, so they are
    not read."""
    here = (*trail, loop.xid)
    if loop.kind is not LoopKind.EXPLICIT:
        yield from (Located(file, here, place) for place in loop.segments)
    for child in loop.loops:
        yield from _segments(child, file, here)


def _unique(names: Sequence[str]) -> list[str]:
    """`name`, then `name_2`, `name_3` for a name written again."""
    seen: dict[str, int] = {}
    result = []
    for name in names:
        seen[name] = seen.get(name, 0) + 1
        result.append(name if seen[name] == 1 else f"{name}_{seen[name]}")
    return result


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
        return Simple(seen[0].place.position, _snake(element.name), element.type, element.min_length, element.max_length)

    def _parts(self, seen: Sequence[_Seen], where: tuple[str, ...]) -> tuple[Simple, ...]:
        groups = _by_position([_Seen(one.located, part) for one in seen for part in one.place.parts])
        parts = [self._simple(group, (*where, f"{group[0].place.position:02d}")) for group in groups]
        names = _unique([part.name for part in parts])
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
        return Composite(seen[0].place.position, _snake(names[0]), parts)

    def element(self, seen: Sequence[_Seen], where: tuple[str, ...]) -> Simple | Composite | None:
        """The element of one position over its places; None for a composite no place breaks
        into components, which has nothing to write."""
        return self._composite(seen, where) if _is_composite(seen, where) else self._simple(seen, where)

    def elements(self, segment_id: str, places: Sequence[Located]) -> tuple[Simple | Composite, ...]:
        """The elements of a segment over its places, by position, each name once."""
        groups = _by_position([_Seen(located, e) for located in places for e in located.place.elements])
        built = [self.element(group, (segment_id, f"{group[0].place.position:02d}")) for group in groups]
        return _renamed([element for element in built if element is not None])

    def segment(self, segment_id: str, places: Sequence[Located]) -> Segment | None:
        elements = self.elements(segment_id, places)
        syntax = syntax_of(places, frozenset(e.position for e in elements))
        self.findings += _syntax_findings(segment_id, syntax)
        if elements:
            return Segment(segment_id, elements, syntax.kept)
        labels = ", ".join(located.label for located in places)
        detail = f"no place gives it an element, so it is not written, at: {labels}"
        self.findings.append(Finding(FindingKind.SEGMENT_WITHOUT_ELEMENTS, (segment_id,), detail))
        return None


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
    names = _unique([e.name for e in elements])
    return tuple(_rename(e, name) for e, name in zip(elements, names))


def _rename(element: Simple | Composite, name: str) -> Simple | Composite:
    if isinstance(element, Simple):
        return Simple(element.position, name, element.type, element.min, element.max)
    return Composite(element.position, name, element.parts)


def dictionary(
    maps: Sequence[TransactionMap],
    data_elements: Mapping[str, DataElement],
) -> tuple[DictionaryPackage, tuple[Finding, ...]]:
    """The dictionary of the maps' release. Maps are taken by source name, so their order does not
    change the package."""
    ordered = sorted(maps, key=lambda m: (m.source, m.xid, m.guide))
    release = _release(ordered)
    for model in ordered:
        check(model, data_elements)
    places: dict[str, list[Located]] = {}
    for model in ordered:
        for located in _segments(model.root, model.source):
            places.setdefault(located.place.segment, []).append(located)
    reader = _Reader(data_elements)
    built = [reader.segment(segment_id, places[segment_id]) for segment_id in sorted(places)]
    header = Header(
        FORMAT,
        PackageId(AUTHOR, "dictionary", release, None, None),
        ("dictionary",),
        (PackageId(AUTHOR, "envelope", release, None, None),),
    )
    package = DictionaryPackage(header, Dictionary(tuple(s for s in built if s is not None)))
    return package, tuple(reader.findings)
