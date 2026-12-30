"""The guide package of a map: how often each loop and occurrence of the transaction set may be
present and whether it must be (per parent for a loop under several), and what it narrows of each
segment's elements. It names the loops and occurrences through the same walk as the
transaction-set package, so both packages name them alike.

A segment's element is narrowed over every used place of the segment in the map: it is required
when every place requires it, and it takes the union of the places' codes when every place that
uses it lists codes and none names an external code set (an external set leaves it open). A place
that does not use the element holds no value, so its codes do not count. The map gives no lengths
per place, so a guide narrows no length. The core refuses codes on a number, which has several
spellings, so those are left open and reported.

An occurrence says what its place narrows beyond its segment. When a loop holds several places of
one segment, an element or component at which every place lists codes and no two places share one
is their qualifier: each occurrence is told apart by its codes there. Places at one position that
share codes are told apart as pyx12 reads them, which takes the first place of a position that a
segment fits: each code is the qualifier of the first place in map order that lists it, and that is
reported. Places nothing tells apart are written without a qualifier and reported, as the core
refuses such a loop."""

import re
from collections import Counter
from collections.abc import Iterator, Mapping, Sequence
from dataclasses import replace

from .envelope import Envelope
from .findings import Finding, FindingKind
from .loops import Loops, NamedPlace, WrittenLoop, loops
from .maps.model import ElementPlace, SegmentPlace, TransactionMap, Usage
from .maps.places import group_by
from .maps.refs import pos, ref
from .model import (
    AUTHOR,
    LISTS_FORMAT,
    TRANSACTION,
    Composite,
    DictionaryPackage,
    Guide,
    GuideLoop,
    GuideOccurrence,
    GuidePackage,
    GuideUnder,
    GuideUsage,
    Header,
    Narrowing,
    PackageId,
    Qualifier,
    Segment,
    SegmentNarrowing,
    Selector,
)

FORMAT = 2
# Every X12 group header holds the id of the guide its transactions follow in GS08.
_GROUP_VERSION = Selector("GS", 8)
# The types the core holds as numbers, on which it refuses a list of codes.
_NUMERIC = re.compile(r"N[0-9]|R")
# The walk keeps only the loops and places a map uses, so every usage it gives is one of these.
_USAGES = {Usage.REQUIRED: GuideUsage.REQUIRED, Usage.SITUATIONAL: GuideUsage.SITUATIONAL}


def _used(places: Sequence[Sequence[ElementPlace]], position: int) -> list[ElementPlace]:
    return [e for elements in places for e in elements if e.position == position and e.usage is not Usage.NOT_USED]


def _codes(used: Sequence[ElementPlace]) -> tuple[str, ...]:
    if any(e.external_codes is not None for e in used) or not all(e.codes for e in used):
        return ()
    return tuple(sorted({code for e in used for code in e.codes}))


def _narrowing(position: int, places: Sequence[Sequence[ElementPlace]]) -> Narrowing:
    """The element at `position` over `places`, each the elements of one place."""
    used = _used(places, position)
    required = len(used) == len(places) and all(e.usage is Usage.REQUIRED for e in used)
    return Narrowing(position, required, _codes(used), _narrowings([e.parts for e in used if e.composite]))


def _narrowings(places: Sequence[Sequence[ElementPlace]]) -> tuple[Narrowing, ...]:
    """What `places` narrow, by position; an element they leave as it is is not written."""
    positions = sorted({e.position for elements in places for e in elements})
    built = (_narrowing(position, places) for position in positions)
    return tuple(n for n in built if n.narrows())


def _beyond(own: Narrowing, base: Narrowing | None) -> Narrowing:
    """What `own` narrows that `base`, the segment's narrowing of the same element, does not."""
    if base is None:
        return own
    codes = own.codes if own.codes != base.codes else ()
    return Narrowing(own.position, own.required and not base.required, codes, _beyond_all(own.parts, base.parts))


def _beyond_all(own: Sequence[Narrowing], base: Sequence[Narrowing]) -> tuple[Narrowing, ...]:
    by_position = {n.position: n for n in base}
    built = (_beyond(n, by_position.get(n.position)) for n in own)
    return tuple(n for n in built if n.narrows())


# Where a qualifier sits: an element's 1-based position, then a component's when it is one.
_Path = tuple[int, ...]
_Listing = list[tuple[_Path, tuple[tuple[str, ...], ...]]]


def _at(elements: Sequence[ElementPlace], path: _Path) -> list[ElementPlace]:
    """The used element or component at `path` among `elements`."""
    used = _used([elements], path[0])
    return used if len(path) == 1 else [part for e in used for part in _at(e.parts, path[1:])]


def _listed(places: Sequence[NamedPlace], path: _Path) -> tuple[tuple[str, ...], ...]:
    """The codes each place lists at `path`; empty for a place that leaves it open."""
    return tuple(_codes(_at(named.place.elements, path)) for named in places)


def _paths(places: Sequence[NamedPlace]) -> list[_Path]:
    """Every element position in order, then every component position of each element."""
    elements = [e for named in places for e in named.place.elements]
    components = {(e.position, part.position) for e in elements for part in e.parts}
    return [(position,) for position in sorted({e.position for e in elements})] + sorted(components)


def _listing(places: Sequence[NamedPlace]) -> _Listing:
    """The paths at which every place lists codes, elements first, with each place's codes."""
    return [(path, listed) for path in _paths(places) if all(listed := _listed(places, path))]


def _required(elements: Sequence[ElementPlace], path: _Path) -> bool:
    """Whether the element at `path`, and each composite on the way to it, is required."""
    found = [e for e in _used([elements], path[0]) if e.usage is Usage.REQUIRED]
    return any(len(path) == 1 or _required(e.parts, path[1:]) for e in found)


def _required_everywhere(places: Sequence[NamedPlace], path: _Path) -> bool:
    return all(_required(named.place.elements, path) for named in places)


def _disjoint(listed: Sequence[tuple[str, ...]]) -> bool:
    return sum(len(codes) for codes in listed) == len({code for codes in listed for code in codes})


def _qualifier(path: _Path, codes: tuple[str, ...]) -> Qualifier:
    return Qualifier(path[0], path[1] if len(path) > 1 else None, codes)


def _trimmed(narrowing: Narrowing, path: _Path) -> Narrowing:
    """`narrowing` without its component at `path` when it is the element `path` names."""
    return replace(narrowing, parts=_without(narrowing.parts, path[1:])) if narrowing.position == path[0] else narrowing


def _without(narrowings: Sequence[Narrowing], path: _Path) -> tuple[Narrowing, ...]:
    """`narrowings` without the one at `path`; a composite whose other parts say nothing goes too."""
    if len(path) == 1:
        return tuple(n for n in narrowings if n.position != path[0])
    return tuple(n for n in (_trimmed(n, path) for n in narrowings) if n.narrows())


def _shared(listed: Sequence[tuple[str, ...]]) -> list[str]:
    """The codes more than one place lists."""
    counted = Counter(code for codes in listed for code in codes)
    return sorted(code for code, places_listing in counted.items() if places_listing > 1)


def _first_kept(listed: Sequence[tuple[str, ...]]) -> tuple[tuple[str, ...], ...]:
    """Each place's codes without those an earlier place lists."""
    seen: set[str] = set()
    kept = []
    for codes in listed:
        kept.append(tuple(code for code in codes if code not in seen))
        seen.update(codes)
    return tuple(kept)


def _first_fit(segment: str, places: Sequence[NamedPlace], path: _Path, listed: Sequence[tuple[str, ...]]) -> str:
    """What was done with the codes several places at one position list at `path`."""
    names = ", ".join(named.name for named in places)
    return (
        f"{ref(segment, *path)} lists {', '.join(_shared(listed))} at more than one of {names}, all at one position; "
        "each code is the qualifier of the first that lists it, as pyx12 reads a segment at the first place it fits"
    )


_REFUSED = (
    "written without a qualifier, so the core refuses the loop until a qualifier tells them apart"
)


def _overlap(segment: str, places: Sequence[NamedPlace], listing: _Listing) -> str:
    """Why nothing tells `places` apart: the codes the first listing path shares, or that no
    element or component lists codes at every place."""
    names = ", ".join(named.name for named in places)
    if not listing:
        return f"no element of {segment} lists codes at every one of {names}; {_REFUSED}"
    path, listed = listing[0]
    return f"{ref(segment, *path)} lists {', '.join(_shared(listed))} at more than one of {names}; {_REFUSED}"


def _externals(elements: Sequence[ElementPlace], segment: str, above: _Path = ()) -> Iterator[tuple[str, str]]:
    """The external code sets the elements name, each with the reference of its element."""
    for element in elements:
        path = (*above, element.position)
        if element.external_codes is not None:
            yield ref(segment, *path), element.external_codes
        yield from _externals(element.parts, segment, path)


def _every_place(walked: Loops) -> Iterator[SegmentPlace]:
    yield from walked.envelope
    yield from (named.place for named in walked.transaction)
    yield from (named.place for loop in walked.loops for named in loop.places)


def _typed(segment: Segment) -> Iterator[tuple[_Path, str]]:
    """The path and type of each element and component of a dictionary segment."""
    for element in segment.elements:
        if isinstance(element, Composite):
            yield from (((element.position, part.position), part.type) for part in element.parts)
        else:
            yield (element.position,), element.type


class _Segments:
    """Narrows every segment of a walk, reporting what it cannot write."""

    def __init__(self, dictionary: DictionaryPackage, code_sets: Mapping[str, frozenset[str]]) -> None:
        self.defined = {s.id: frozenset(e.position for e in s.elements) for s in dictionary.spec.segments}
        self.numeric = frozenset(
            (s.id, path) for s in dictionary.spec.segments for path, kind in _typed(s) if _NUMERIC.fullmatch(kind)
        )
        self.code_sets = code_sets
        self.findings: list[Finding] = []
        self.reported: set[tuple[str, int]] = set()
        self.uncoded: set[tuple[str, _Path]] = set()

    def _unknown(self, segment: str, places: Sequence[SegmentPlace]) -> None:
        named = sorted({pair for place in places for pair in _externals(place.elements, segment)})
        for name, code_set in named:
            if code_set not in self.code_sets:
                detail = f'names code set "{code_set}", which the code set file does not hold; its codes are left open'
                self.findings.append(Finding(FindingKind.UNKNOWN_CODE_SET, (segment, name), detail))

    def kept(self, segment: str, narrowed: Sequence[Narrowing]) -> tuple[Narrowing, ...]:
        """`narrowed` without the elements the dictionary does not define, each reported once. A
        segment the dictionary does not hold is the envelope's, whose elements this package cannot
        see."""
        defined = self.defined.get(segment)
        if defined is None:
            return tuple(narrowed)
        undefined = {(segment, n.position) for n in narrowed if n.position not in defined} - self.reported
        for _, position in sorted(undefined):
            detail = "the dictionary does not define it, so the guide does not narrow it"
            self.findings.append(Finding(FindingKind.NARROWS_AN_UNDEFINED_ELEMENT, (segment, pos(position)), detail))
        self.reported |= undefined
        return self._uncoded(segment, [n for n in narrowed if n.position in defined], ())

    def _uncoded(self, segment: str, narrowed: Sequence[Narrowing], above: _Path) -> tuple[Narrowing, ...]:
        """`narrowed` without the codes of a numeric element or component, which the core refuses:
        a number has several spellings, so a list of codes cannot hold it. Each is reported once."""
        built = (self._uncode(segment, n, (*above, n.position)) for n in narrowed)
        return tuple(n for n in built if n.narrows())

    def _uncode(self, segment: str, narrowing: Narrowing, path: _Path) -> Narrowing:
        parts = self._uncoded(segment, narrowing.parts, path)
        if not narrowing.codes or (segment, path) not in self.numeric:
            return replace(narrowing, parts=parts)
        if (segment, path) not in self.uncoded:
            self.uncoded.add((segment, path))
            detail = f"lists {', '.join(narrowing.codes)} on a number, which the core does not allow; left open"
            self.findings.append(Finding(FindingKind.CODES_ON_A_NUMBER, (segment, "-".join(map(pos, path))), detail))
        return replace(narrowing, codes=(), parts=parts)

    def segment(self, segment: str, places: Sequence[SegmentPlace]) -> SegmentNarrowing:
        self._unknown(segment, places)
        return SegmentNarrowing(segment, self.kept(segment, _narrowings([place.elements for place in places])))


class _Occurrences:
    """What the guide says of each occurrence: its usage and max, the qualifier that tells it from
    the other places of its segment in its loop, and what its place narrows beyond its segment."""

    def __init__(self, segments: _Segments, narrowed: Sequence[SegmentNarrowing]) -> None:
        self.segments = segments
        self.base = {said.segment: said.elements for said in narrowed}

    def _qualifiers(self, segment: str, places: Sequence[NamedPlace], loop_path: tuple[str, ...]) -> dict[str, Qualifier]:
        """Each place's qualifier by occurrence name, at a path where every place lists codes and
        no two places share one. Of those, the first that every place requires wins, as a segment
        that may leave its qualifier out could match no occurrence; else the first: elements come
        before components, each by position. With no such path, places at one position keep each
        code at the first of them that lists it, where that leaves every place a code, and that
        is reported. None found, the mapping is empty and that is reported."""
        listing = _listing(places)
        separating = [(path, listed) for path, listed in listing if _disjoint(listed)]
        shared = not separating and len({named.pos for named in places}) == 1
        if shared:
            separating = [(path, kept) for path, listed in listing if all(kept := _first_kept(listed))]
        if not separating:
            self._report(segment, loop_path, _overlap(segment, places, listing))
            return {}
        path, listed = min(separating, key=lambda item: not _required_everywhere(places, item[0]))
        if shared:
            self._report(segment, loop_path, _first_fit(segment, places, path, dict(listing)[path]))
        return {named.name: _qualifier(path, codes) for named, codes in zip(places, listed)}

    def _report(self, segment: str, loop_path: tuple[str, ...], detail: str) -> None:
        self.segments.findings.append(Finding(FindingKind.QUALIFIER_OVERLAPS, (*loop_path, segment), detail))

    def _occurrence(self, named: NamedPlace, qualifier: Qualifier | None) -> GuideOccurrence:
        """The qualifier's element is not narrowed again."""
        place = named.place
        own = self.segments.kept(place.segment, _narrowings([place.elements]))
        elements = _beyond_all(own, self.base.get(place.segment, ()))
        if qualifier is not None:
            elements = _without(elements, qualifier.path)
        return GuideOccurrence(named.name, _USAGES[place.usage], place.max_use, qualifier, elements)

    def of(self, places: Sequence[NamedPlace], path: tuple[str, ...]) -> tuple[GuideOccurrence, ...]:
        """The occurrences of one loop; `path` is the loop's map path, for a finding."""
        qualifiers: dict[str, Qualifier] = {}
        for segment, group in group_by(places, lambda named: named.place.segment).items():
            if len(group) > 1:
                qualifiers |= self._qualifiers(segment, group, path)
        return tuple(self._occurrence(named, qualifiers.get(named.name)) for named in places)

    def loop(self, loop: WrittenLoop) -> GuideLoop:
        usage, repeat = _USAGES[loop.node.usage], loop.node.repeat
        return GuideLoop(loop.node.xid, usage, repeat, _under(loop), self.of(loop.places, loop.path))


def _under(loop: WrittenLoop) -> tuple[GuideUnder, ...]:
    """What each copy of the loop under a later parent says that its first parent's does not;
    a copy that says nothing more is left out."""
    node = loop.node
    said = (
        GuideUnder(
            copy.parent,
            _USAGES[copy.usage] if copy.usage is not node.usage else None,
            copy.repeat if copy.repeat != node.repeat else None,
        )
        for copy in loop.copies
    )
    return tuple(under for under in said if under.usage is not None or under.max is not None)


def guide_name(model: TransactionMap) -> str:
    """The guide's name in an id: the part of the map's version after its release (`X221A1`)."""
    return model.guide[len(model.release) :]


def _header(model: TransactionMap, loops: Sequence[GuideLoop], transaction_set: PackageId | None) -> Header:
    """The guide builds on `transaction_set`, the set's own id when none is given."""
    base = transaction_set or PackageId(AUTHOR, "transaction-set", model.release, model.transaction_set, None)
    return Header(
        LISTS_FORMAT if any(loop.under for loop in loops) else FORMAT,
        PackageId(AUTHOR, "guide", model.release, model.transaction_set, guide_name(model)),
        ("guide",),
        (base,),
    )


def _beyond_envelope(narrowed: Sequence[SegmentNarrowing], envelope: Envelope) -> tuple[SegmentNarrowing, ...]:
    """`narrowed` as what each segment says beyond the envelope's; a segment left with nothing goes."""
    built = (SegmentNarrowing(n.segment, _beyond_all(n.elements, envelope.get(n.segment, ()))) for n in narrowed)
    return tuple(n for n in built if n.elements)


def _selector(guide_id: str, narrowed: Sequence[SegmentNarrowing]) -> Selector | None:
    """GS08 when the map gives it the guide's own id and no other code; a map that lists another
    guide's, or several, does not tell its files apart by it."""
    at = _GROUP_VERSION
    held = [e.codes for n in narrowed if n.segment == at.segment for e in n.elements if e.position == at.element]
    return at if held == [(guide_id,)] else None


def guide(
    model: TransactionMap,
    dictionary: DictionaryPackage,
    code_sets: Mapping[str, frozenset[str]],
    envelope: Envelope,
    transaction_set: PackageId | None = None,
) -> tuple[GuidePackage, tuple[Finding, ...]]:
    """The guide of `model` over `dictionary`, with the code sets of the code set file, based on
    the package `transaction_set` when the map's set is held under an id of its own. A segment
    the envelope states writes only what goes beyond it, and one left with nothing is not written;
    an occurrence still narrows beyond the segment's whole narrowing. The walk's own findings are
    the transaction-set package's, so they are not reported again."""
    walked = loops(model)
    narrower = _Segments(dictionary, code_sets)
    by_segment = group_by(_every_place(walked), lambda place: place.segment)
    built = [narrower.segment(segment, places) for segment, places in by_segment.items()]
    whole = tuple(narrowed for narrowed in built if narrowed.elements)
    segments = _beyond_envelope(whole, envelope)
    occurrences = _Occurrences(narrower, whole)
    transaction = occurrences.of(walked.transaction, (TRANSACTION,))
    spec = Guide(transaction, tuple(occurrences.loop(loop) for loop in walked.loops), segments, _selector(model.guide, whole))
    return GuidePackage(_header(model, spec.loops, transaction_set), spec), tuple(narrower.findings)
