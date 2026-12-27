"""Writes a package in the layout of the built-in packages: the model is built into the package's
JSON value, which the renderer writes in its layer's layout. Each object of the value is keyed by
what the model names (a segment id, a position, a loop or occurrence name); a key met twice in one
object is refused, so no entry hides another."""

from collections.abc import Iterable, Sequence
from dataclasses import dataclass

from .maps.model import Bounded, Repeat
from .model import Json, PackageError, PackageId
from .model import (
    TRANSACTION,
    Composite,
    Dictionary,
    Guide,
    GuideLoop,
    GuideOccurrence,
    GuideUnder,
    Header,
    Hierarchy,
    Loop,
    Narrowing,
    Occurrence,
    Qualifier,
    Segment,
    SegmentNarrowing,
    Simple,
    TransactionSet,
    Trigger,
)
from .render import layout_of, render


@dataclass(frozen=True, slots=True)
class _Path:
    """The package a value is built for and the key path of the object being built."""

    package: PackageId
    keys: tuple[str, ...]

    def child(self, *keys: str) -> "_Path":
        return _Path(self.package, (*self.keys, *keys))


def _keyed(pairs: Iterable[tuple[str, Json]], path: _Path) -> dict[str, Json]:
    """The object of `pairs` in their order; a key met twice raises `PackageError` naming the
    package, the object, the key and the 1-based entries that hold it."""
    value: dict[str, Json] = {}
    entries: dict[str, int] = {}
    for entry, (key, item) in enumerate(pairs, 1):
        if entries.setdefault(key, entry) != entry:
            raise PackageError(
                f"package {path.package}",
                f'/{"/".join(path.keys)} holds "{key}" twice, as its entries {entries[key]} and {entry}',
                "make the maps give each its own key",
            )
        value[key] = item
    return value


def _max(repeat: Repeat) -> dict[str, Json]:
    """The `max` of a bounded repeat; an unbounded one writes none."""
    return {"max": repeat.count} if isinstance(repeat, Bounded) else {}


def _simple(element: Simple) -> dict[str, Json]:
    return {"name": element.name, "type": element.type, "min": element.min, "max": element.max}


def _element(element: Simple | Composite, path: _Path) -> dict[str, Json]:
    repeats: dict[str, Json] = {"max_repetitions": element.max_repetitions} if element.max_repetitions > 1 else {}
    if isinstance(element, Simple):
        return {**_simple(element), **repeats}
    at = path.child(str(element.position), "composite")
    parts = _keyed(((str(p.position), _simple(p)) for p in element.parts), at)
    return {"name": element.name, "type": "AN", **repeats, "composite": parts}


def _hierarchy(hierarchy: Hierarchy) -> dict[str, Json]:
    child_code: dict[str, Json] = {} if hierarchy.child_code is None else {"child_code": hierarchy.child_code}
    return {"id": hierarchy.id, "parent": hierarchy.parent, **child_code}


def _segment(segment: Segment, path: _Path) -> dict[str, Json]:
    at = path.child(segment.id, "elements")
    syntax: dict[str, Json] = {"syntax": list(segment.syntax)} if segment.syntax else {}
    hierarchy: dict[str, Json] = {"hierarchy": _hierarchy(segment.hierarchy)} if segment.hierarchy else {}
    return {"elements": _keyed(((str(e.position), _element(e, at)) for e in segment.elements), at), **syntax, **hierarchy}


def _dictionary(spec: Dictionary, path: _Path) -> dict[str, Json]:
    """The segments by id."""
    at = path.child("segments")
    return {"segments": _keyed(((s.id, _segment(s, at)) for s in sorted(spec.segments, key=lambda s: s.id)), at)}


def _one_or_many(values: tuple[str, ...]) -> Json:
    """One value as a text, several as a list."""
    return values[0] if len(values) == 1 else list(values)


def _trigger(trigger: Trigger, path: _Path) -> dict[str, Json]:
    at = path.child("where")
    asked = ((str(position), _one_or_many(codes)) for position, codes in trigger.where)
    where = {"where": _keyed(asked, at)} if trigger.where else {}
    return {"segment": trigger.segment, **where}


def _place(occurrence: Occurrence) -> dict[str, Json]:
    block: dict[str, Json] = {} if occurrence.block is None else {"block": occurrence.block}
    return {"segment": occurrence.segment, "pos": occurrence.pos, **block}


def _placed(occurrences: Sequence[Occurrence], path: _Path) -> dict[str, Json]:
    at = path.child("occurrences")
    return {"occurrences": _keyed(((o.name, _place(o)) for o in occurrences), at)}


def _loop(loop: Loop, path: _Path) -> dict[str, Json]:
    here = path.child(loop.name)
    return {"parent": _one_or_many(loop.parent), "trigger": _trigger(loop.trigger, here.child("trigger")), **_placed(loop.occurrences, here)}


def _transaction_set(spec: TransactionSet, path: _Path) -> dict[str, Json]:
    """The loops in the order the spec holds them, the transaction loop first when it adds
    occurrences."""
    at = path.child("loops")
    loops = [(TRANSACTION, _placed(spec.transaction, at.child(TRANSACTION)))] if spec.transaction else []
    return {"loops": _keyed([*loops, *((loop.name, _loop(loop, at)) for loop in spec.loops)], at)}


def _facets(narrowing: Narrowing) -> dict[str, Json]:
    usage: dict[str, Json] = {"usage": "required"} if narrowing.required else {}
    return {**usage, **({"codes": list(narrowing.codes)} if narrowing.codes else {})}


def _narrowings(narrowings: Sequence[Narrowing], path: _Path) -> dict[str, Json]:
    """Each narrowing under its position, a composite's components under it."""
    return _keyed(((str(n.position), _narrowing(n, path)) for n in narrowings), path)


def _narrowing(narrowing: Narrowing, path: _Path) -> dict[str, Json]:
    parts = path.child(str(narrowing.position), "composite")
    composite = {"composite": _narrowings(narrowing.parts, parts)} if narrowing.parts else {}
    return {**_facets(narrowing), **composite}


def _qualifier(qualifier: Qualifier | None) -> dict[str, Json]:
    if qualifier is None:
        return {}
    component = {"component": qualifier.component} if qualifier.component is not None else {}
    return {"qualifier": {"element": qualifier.element, **component, "codes": list(qualifier.codes)}}


def _flat(narrowings: Sequence[Narrowing]) -> Iterable[tuple[str, Json]]:
    """An occurrence's narrowings keyed as the core reads them: an element under its position when
    it narrows itself, then each component under `<element>-<component>`, each only its usage and
    codes."""
    for narrowing in narrowings:
        if narrowing.required or narrowing.codes:
            yield str(narrowing.position), _facets(narrowing)
        yield from ((f"{narrowing.position}-{part.position}", _facets(part)) for part in narrowing.parts)


def _said(occurrence: GuideOccurrence, path: _Path) -> dict[str, Json]:
    """What the guide says of an occurrence: usage, max, qualifier, then what it narrows."""
    elements = path.child(occurrence.name, "elements")
    narrowed = {"elements": _keyed(_flat(occurrence.elements), elements)} if occurrence.elements else {}
    return {"usage": occurrence.usage.value, **_max(occurrence.max), **_qualifier(occurrence.qualifier), **narrowed}


def _occurrences(occurrences: Sequence[GuideOccurrence], path: _Path) -> dict[str, Json]:
    at = path.child("occurrences")
    return {"occurrences": _keyed(((o.name, _said(o, at)) for o in occurrences), at)}


def _differs(under: GuideUnder) -> dict[str, Json]:
    usage: dict[str, Json] = {"usage": under.usage.value} if under.usage is not None else {}
    return {**usage, **(_max(under.max) if under.max is not None else {})}


def _under(loop: GuideLoop, path: _Path) -> dict[str, Json]:
    """What differs under each later parent, keyed by the parent; none when nothing does."""
    at = path.child("under")
    return {"under": _keyed(((u.parent, _differs(u)) for u in loop.under), at)} if loop.under else {}


def _guide_loop(loop: GuideLoop, path: _Path) -> dict[str, Json]:
    here = path.child(loop.name)
    return {
        "usage": loop.usage.value,
        **_max(loop.max),
        **_under(loop, here),
        **_occurrences(loop.occurrences, here),
    }


def _narrowed(segment: SegmentNarrowing, path: _Path) -> dict[str, Json]:
    return {"elements": _narrowings(segment.elements, path.child(segment.segment, "elements"))}


def _guide(spec: Guide, path: _Path) -> dict[str, Json]:
    """The version when the guide has one; the loops in the order the spec holds them, the
    transaction loop first when the guide says something of its occurrences; then the segments it
    narrows."""
    at = path.child("loops")
    loops = [(TRANSACTION, _occurrences(spec.transaction, at.child(TRANSACTION)))] if spec.transaction else []
    narrowed = path.child("segments")
    segments = _keyed(((s.segment, _narrowed(s, narrowed)) for s in spec.segments), narrowed)
    written = _keyed([*loops, *((loop.name, _guide_loop(loop, at)) for loop in spec.loops)], at)
    selector = spec.version
    version: dict[str, Json] = {} if selector is None else {"version": {"segment": selector.segment, "element": selector.element}}
    return {**version, "loops": written, **({"segments": segments} if segments else {})}


def _spec(spec: Dictionary | TransactionSet | Guide, path: _Path) -> dict[str, Json]:
    match spec:
        case Dictionary():
            return _dictionary(spec, path)
        case TransactionSet():
            return _transaction_set(spec, path)
        case Guide():
            return _guide(spec, path)


def _header(header: Header) -> dict[str, Json]:
    return {
        "format": header.format,
        "id": str(header.id),
        "layers": list(header.layers),
        "bases": [str(base) for base in header.bases],
    }


def package_value(header: Header, spec: Dictionary | TransactionSet | Guide) -> dict[str, Json]:
    """The package's JSON value, `{"package": ..., "spec": ...}`; raises `PackageError` for a key
    met twice in one object of the spec."""
    return {"package": _header(header), "spec": _spec(spec, _Path(header.id, ("spec",)))}


def emit(header: Header, spec: Dictionary | TransactionSet | Guide) -> str:
    """The package text, ending in one newline. A dictionary's segments are written by id and
    their elements by position, a transaction set's and a guide's loops and occurrences in map
    order, so the same package gives the same bytes."""
    return render(package_value(header, spec), layout_of(str(header.id)))
