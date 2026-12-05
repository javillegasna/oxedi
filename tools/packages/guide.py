"""The guide package of a map: how often each loop and occurrence of the transaction set may be
present and whether it must be, and what it narrows of each segment's elements. It names the
loops and occurrences through the same walk as the transaction-set package, so both packages name
them alike.

A segment's element is narrowed over every used place of the segment in the map: it is required
when every place requires it, and it takes the union of the places' codes when every place that
uses it lists codes and none names an external code set (an external set leaves it open). A place
that does not use the element holds no value, so its codes do not count. The map gives no lengths
per place, so a guide narrows no length."""

from collections.abc import Iterable, Iterator, Mapping, Sequence

from .findings import Finding, FindingKind
from .loops import Loops, NamedPlace, WrittenLoop, loops
from .maps.model import ElementPlace, SegmentPlace, TransactionMap, Usage
from .model import (
    AUTHOR,
    DictionaryPackage,
    Guide,
    GuideLoop,
    GuideOccurrence,
    GuidePackage,
    GuideUsage,
    Header,
    Narrowing,
    PackageId,
    SegmentNarrowing,
)

FORMAT = 2
# The walk keeps only the loops and places a map uses, so every usage it gives is one of these.
_USAGES = {Usage.REQUIRED: GuideUsage.REQUIRED, Usage.SITUATIONAL: GuideUsage.SITUATIONAL}


def _occurrence(named: NamedPlace) -> GuideOccurrence:
    return GuideOccurrence(named.name, _USAGES[named.place.usage], named.place.max_use)


def _occurrences(places: Sequence[NamedPlace]) -> tuple[GuideOccurrence, ...]:
    return tuple(_occurrence(named) for named in places)


def _loop(loop: WrittenLoop) -> GuideLoop:
    return GuideLoop(loop.node.xid, _USAGES[loop.node.usage], loop.node.repeat, _occurrences(loop.places))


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


def _externals(elements: Sequence[ElementPlace], ref: str) -> Iterator[tuple[str, str]]:
    """The external code sets the elements name, each with the reference of its element."""
    for element in elements:
        here = f"{ref}{element.position:02d}"
        if element.external_codes is not None:
            yield here, element.external_codes
        yield from _externals(element.parts, f"{here}-")


def _by_segment(places: Iterable[SegmentPlace]) -> dict[str, list[SegmentPlace]]:
    """The places of each segment, the segments in the order the map first holds them."""
    found: dict[str, list[SegmentPlace]] = {}
    for place in places:
        found.setdefault(place.segment, []).append(place)
    return found


def _every_place(walked: Loops) -> Iterator[SegmentPlace]:
    yield from walked.envelope
    yield from (named.place for named in walked.transaction)
    yield from (named.place for loop in walked.loops for named in loop.places)


class _Segments:
    """Narrows every segment of a walk, reporting what it cannot write."""

    def __init__(self, dictionary: DictionaryPackage, code_sets: Mapping[str, frozenset[str]]) -> None:
        self.defined = {s.id: frozenset(e.position for e in s.elements) for s in dictionary.spec.segments}
        self.code_sets = code_sets
        self.findings: list[Finding] = []

    def _unknown(self, segment: str, places: Sequence[SegmentPlace]) -> None:
        named = sorted({pair for place in places for pair in _externals(place.elements, segment)})
        for ref, code_set in named:
            if code_set not in self.code_sets:
                detail = f'names code set "{code_set}", which the code set file does not hold; its codes are left open'
                self.findings.append(Finding(FindingKind.UNKNOWN_CODE_SET, (segment, ref), detail))

    def kept(self, segment: str, narrowed: Sequence[Narrowing]) -> tuple[Narrowing, ...]:
        """`narrowed` without the elements the dictionary does not define, each reported. A segment
        the dictionary does not hold is the envelope's, whose elements this package cannot see."""
        defined = self.defined.get(segment)
        if defined is None:
            return tuple(narrowed)
        undefined = [n for n in narrowed if n.position not in defined]
        for n in undefined:
            detail = "the dictionary does not define it, so the guide does not narrow it"
            self.findings.append(Finding(FindingKind.NARROWS_AN_UNDEFINED_ELEMENT, (segment, f"{n.position:02d}"), detail))
        return tuple(n for n in narrowed if n.position in defined)

    def segment(self, segment: str, places: Sequence[SegmentPlace]) -> SegmentNarrowing:
        self._unknown(segment, places)
        return SegmentNarrowing(segment, self.kept(segment, _narrowings([place.elements for place in places])))


def _header(model: TransactionMap) -> Header:
    """The guide's id is the part of the map's version after its release (`X221A1`)."""
    guide = model.guide[len(model.release) :]
    return Header(
        FORMAT,
        PackageId(AUTHOR, "guide", model.release, model.transaction_set, guide),
        ("guide",),
        (PackageId(AUTHOR, "transaction-set", model.release, model.transaction_set, None),),
    )


def guide(
    model: TransactionMap,
    dictionary: DictionaryPackage,
    code_sets: Mapping[str, frozenset[str]],
) -> tuple[GuidePackage, tuple[Finding, ...]]:
    """The guide of `model` over `dictionary`, with the code sets of the code set file. The walk's
    own findings are the transaction-set package's, so they are not reported again."""
    walked = loops(model)
    narrower = _Segments(dictionary, code_sets)
    built = [narrower.segment(segment, places) for segment, places in _by_segment(_every_place(walked)).items()]
    segments = tuple(narrowed for narrowed in built if narrowed.elements)
    spec = Guide(_occurrences(walked.transaction), tuple(_loop(loop) for loop in walked.loops), segments)
    return GuidePackage(_header(model), spec), tuple(narrower.findings)
