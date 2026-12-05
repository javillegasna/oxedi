"""Writes a dictionary package in the layout of the built-in packages: one segment per block,
one element per line, a composite's components one per line under it."""

import json
from collections.abc import Iterator, Sequence

from .model import Composite, Dictionary, Header, PackageId, Segment, Simple

_QUOTE = json.dumps


def _key(value: str | int) -> str:
    """An object key from the model: a position or an id, quoted as JSON."""
    return _QUOTE(str(value))


def _list(items: Sequence[str]) -> str:
    return "[" + ", ".join(_QUOTE(item) for item in items) + "]"


def _ids(ids: Sequence[PackageId]) -> str:
    return _list([str(i) for i in ids])


def _simple(element: Simple) -> str:
    return (
        f'{{"name": {_QUOTE(element.name)}, "type": {_QUOTE(element.type)}, '
        f'"min": {element.min}, "max": {element.max}}}'
    )


def _element_lines(element: Simple | Composite) -> Iterator[str]:
    head = f"      {_key(element.position)}: "
    if isinstance(element, Simple):
        yield head + _simple(element)
        return
    yield head + f'{{"name": {_QUOTE(element.name)}, "type": "AN", "composite": {{'
    yield from _join([[f"        {_key(part.position)}: {_simple(part)}"] for part in element.parts])
    yield "      }}"


def _join(blocks: Sequence[Sequence[str]]) -> Iterator[str]:
    """The blocks' lines, a comma after every block's last line but the final one's."""
    for index, block in enumerate(blocks):
        comma = "," if index < len(blocks) - 1 else ""
        yield from block[:-1]
        yield block[-1] + comma


def _segment_lines(segment: Segment) -> Iterator[str]:
    yield f'    {_key(segment.id)}: {{ "elements": {{'
    elements = sorted(segment.elements, key=lambda e: e.position)
    yield from _join([list(_element_lines(e)) for e in elements])
    syntax = f', "syntax": {_list(segment.syntax)}' if segment.syntax else ""
    yield f"    }}{syntax} }}"


def emit(header: Header, spec: Dictionary) -> str:
    """The package text, ending in one newline; segments by id and elements by position, so the
    same package gives the same bytes."""
    lines = [
        "{",
        '  "package": {',
        f'    "format": {header.format},',
        f'    "id": {_QUOTE(str(header.id))},',
        f'    "layers": {_list(header.layers)},',
        f'    "bases": {_ids(header.bases)}',
        "  },",
        '  "spec": {',
        '  "segments": {',
    ]
    segments = sorted(spec.segments, key=lambda s: s.id)
    lines += _join([list(_segment_lines(segment)) for segment in segments])
    lines += ["  }", "}", "}"]
    return "\n".join(lines) + "\n"
