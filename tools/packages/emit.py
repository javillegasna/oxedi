"""Writes a package in the layout of the built-in packages. A dictionary and a transaction set
are built as a JSON value and written by the renderer in their layout. A guide: one loop per
block, its usage and max first, then one occurrence per line; then one segment per block, what it
narrows of an element on one line, a composite's components one per line under it."""

import json
from collections.abc import Iterator, Sequence

from .maps.model import Bounded, Repeat
from .model import (
    TRANSACTION,
    Composite,
    Dictionary,
    Guide,
    GuideLoop,
    GuideOccurrence,
    Header,
    Narrowing,
    Occurrence,
    PackageId,
    Qualifier,
    Segment,
    SegmentNarrowing,
    Simple,
    TransactionSet,
    Trigger,
)
from .render import DICTIONARY, TRANSACTION_SET, Layout, render
from .supplement import Json

_QUOTE = json.dumps


def _key(value: str | int) -> str:
    """An object key from the model: a position or an id, quoted as JSON."""
    return _QUOTE(str(value))


def _list(items: Sequence[str]) -> str:
    return "[" + ", ".join(_QUOTE(item) for item in items) + "]"


def _ids(ids: Sequence[PackageId]) -> str:
    return _list([str(i) for i in ids])


def _join(blocks: Sequence[Sequence[str]]) -> Iterator[str]:
    """The blocks' lines, a comma after every block's last line but the final one's."""
    for index, block in enumerate(blocks):
        comma = "," if index < len(blocks) - 1 else ""
        yield from block[:-1]
        yield block[-1] + comma


def _simple(element: Simple) -> dict[str, Json]:
    return {"name": element.name, "type": element.type, "min": element.min, "max": element.max}


def _element(element: Simple | Composite) -> dict[str, Json]:
    if isinstance(element, Simple):
        return _simple(element)
    return {"name": element.name, "type": "AN", "composite": {str(part.position): _simple(part) for part in element.parts}}


def _segment(segment: Segment) -> dict[str, Json]:
    syntax: dict[str, Json] = {"syntax": list(segment.syntax)} if segment.syntax else {}
    return {"elements": {str(element.position): _element(element) for element in segment.elements}, **syntax}


def dictionary_value(spec: Dictionary) -> dict[str, Json]:
    """The dictionary's `spec`, its segments by id."""
    return {"segments": {segment.id: _segment(segment) for segment in sorted(spec.segments, key=lambda s: s.id)}}


def _trigger(trigger: Trigger) -> dict[str, Json]:
    where: dict[str, Json] = {"where": {str(position): value for position, value in trigger.where}} if trigger.where else {}
    return {"segment": trigger.segment, **where}


def _placed(occurrences: Sequence[Occurrence]) -> dict[str, Json]:
    return {"occurrences": {o.name: {"segment": o.segment, "pos": o.pos} for o in occurrences}}


def transaction_set_value(spec: TransactionSet) -> dict[str, Json]:
    """The transaction set's `spec`: its loops in the order the spec holds them, the transaction
    loop first when it adds occurrences."""
    loops: dict[str, Json] = {TRANSACTION: _placed(spec.transaction)} if spec.transaction else {}
    for loop in spec.loops:
        loops[loop.name] = {"parent": loop.parent, "trigger": _trigger(loop.trigger), **_placed(loop.occurrences)}
    return {"loops": loops}


def _loop_block(name: str, head: Sequence[str], occurrences: Sequence[str]) -> list[str]:
    """A loop: its head lines, then one line per occurrence, each the occurrence's fields."""
    lines = [[f"        {line}"] for line in occurrences]
    return [f"    {_QUOTE(name)}: {{", *head, '      "occurrences": {', *_join(lines), "      }", "    }"]


def _max(repeat: Repeat) -> list[str]:
    """The `max` field of a bounded repeat; an unbounded one writes none."""
    return [f'"max": {repeat.count}'] if isinstance(repeat, Bounded) else []


def _guide_head(loop: GuideLoop) -> list[str]:
    return [f'      "usage": {_QUOTE(loop.usage.value)},', *[f"      {field}," for field in _max(loop.max)]]


def _facets(narrowing: Narrowing) -> list[str]:
    usage = ['"usage": "required"'] if narrowing.required else []
    return usage + ([f'"codes": {_list(narrowing.codes)}'] if narrowing.codes else [])


def _entries(narrowings: Sequence[Narrowing]) -> str:
    """Narrowings on one line, each under its position."""
    return ", ".join(f"{_key(n.position)}: {_inline(n)}" for n in narrowings)


def _inline(narrowing: Narrowing) -> str:
    """A narrowing on one line, a composite's components inside it."""
    composite = [f'"composite": {{{_entries(narrowing.parts)}}}'] if narrowing.parts else []
    return "{" + ", ".join(_facets(narrowing) + composite) + "}"


def _qualifier(qualifier: Qualifier | None) -> list[str]:
    if qualifier is None:
        return []
    component = f'"component": {qualifier.component}, ' if qualifier.component is not None else ""
    return [f'"qualifier": {{"element": {qualifier.element}, {component}"codes": {_list(qualifier.codes)}}}']


def _flat(narrowings: Sequence[Narrowing]) -> Iterator[tuple[str, Narrowing]]:
    """An occurrence's narrowings keyed as the core reads them: an element under its position when
    it narrows itself, then each component under `<element>-<component>`."""
    for narrowing in narrowings:
        if narrowing.required or narrowing.codes:
            yield str(narrowing.position), narrowing
        yield from ((f"{narrowing.position}-{part.position}", part) for part in narrowing.parts)


def _said(occurrence: GuideOccurrence) -> str:
    """An occurrence on one line: usage, max, qualifier, then what it narrows, each entry only its
    usage and codes."""
    entries = ", ".join(f"{_key(key)}: {{{', '.join(_facets(n))}}}" for key, n in _flat(occurrence.elements))
    narrowed = [f'"elements": {{{entries}}}'] if occurrence.elements else []
    fields = [f'"usage": {_QUOTE(occurrence.usage.value)}', *_max(occurrence.max), *_qualifier(occurrence.qualifier)]
    return f"{_QUOTE(occurrence.name)}: {{{', '.join(fields + narrowed)}}}"


def _narrowing_lines(narrowing: Narrowing) -> list[str]:
    """A segment's narrowing of one element: on one line, or a composite's components one per line."""
    head = f"      {_key(narrowing.position)}: "
    if not narrowing.parts:
        return [head + _inline(narrowing)]
    parts = [[f"        {_key(part.position)}: {_inline(part)}"] for part in narrowing.parts]
    return [head + "{" + ", ".join([*_facets(narrowing), '"composite": {']), *_join(parts), "      }}"]


def _narrowed_segment(segment: SegmentNarrowing) -> list[str]:
    elements = _join([_narrowing_lines(narrowing) for narrowing in segment.elements])
    return [f'    {_QUOTE(segment.segment)}: {{ "elements": {{', *elements, "    } }"]


def _guide_lines(spec: Guide) -> Iterator[str]:
    """The loops in the order the spec holds them, the transaction loop first when the guide says
    something of its occurrences; then the segments it narrows."""
    blocks = [_loop_block(TRANSACTION, [], [_said(o) for o in spec.transaction])] if spec.transaction else []
    blocks += [_loop_block(loop.name, _guide_head(loop), [_said(o) for o in loop.occurrences]) for loop in spec.loops]
    sections = [['  "loops": {', *_join(blocks), "  }"]]
    if spec.segments:
        segments = _join([_narrowed_segment(segment) for segment in spec.segments])
        sections.append(['  "segments": {', *segments, "  }"])
    yield from _join(sections)


def _header(header: Header) -> dict[str, Json]:
    return {
        "format": header.format,
        "id": str(header.id),
        "layers": list(header.layers),
        "bases": [str(base) for base in header.bases],
    }


def _value(spec: Dictionary | TransactionSet) -> tuple[dict[str, Json], Layout]:
    if isinstance(spec, Dictionary):
        return dictionary_value(spec), DICTIONARY
    return transaction_set_value(spec), TRANSACTION_SET


def _guide_text(header: Header, spec: Guide) -> str:
    lines = [
        "{",
        '  "package": {',
        f'    "format": {header.format},',
        f'    "id": {_QUOTE(str(header.id))},',
        f'    "layers": {_list(header.layers)},',
        f'    "bases": {_ids(header.bases)}',
        "  },",
        '  "spec": {',
        *_guide_lines(spec),
        "}",
        "}",
    ]
    return "\n".join(lines) + "\n"


def emit(header: Header, spec: Dictionary | TransactionSet | Guide) -> str:
    """The package text, ending in one newline. A dictionary's segments are written by id and
    their elements by position, a transaction set's and a guide's loops and occurrences in map
    order, so the same package gives the same bytes."""
    if isinstance(spec, Guide):
        return _guide_text(header, spec)
    value, layout = _value(spec)
    return render({"package": _header(header), "spec": value}, layout)
