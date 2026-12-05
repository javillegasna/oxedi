"""Writes a package in the layout of the built-in packages. A dictionary: one segment per block,
one element per line, a composite's components one per line under it. A transaction set: one
loop per block, its parent and trigger first, then one occurrence per line."""

import json
from collections.abc import Iterator, Sequence

from .model import (
    TRANSACTION,
    Composite,
    Dictionary,
    Header,
    Loop,
    Occurrence,
    PackageId,
    Segment,
    Simple,
    TransactionSet,
    Trigger,
)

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


def _dictionary_lines(spec: Dictionary) -> Iterator[str]:
    yield '  "segments": {'
    yield from _join([list(_segment_lines(segment)) for segment in sorted(spec.segments, key=lambda s: s.id)])
    yield "  }"


def _trigger(trigger: Trigger) -> str:
    conditions = ", ".join(f"{_key(position)}: {_QUOTE(value)}" for position, value in trigger.where)
    where = f', "where": {{{conditions}}}' if trigger.where else ""
    return f'      "trigger": {{ "segment": {_QUOTE(trigger.segment)}{where} }},'


def _loop_block(name: str, head: Sequence[str], occurrences: Sequence[Occurrence]) -> list[str]:
    lines = [[f'        {_QUOTE(o.name)}: {{"segment": {_QUOTE(o.segment)}, "pos": {o.pos}}}'] for o in occurrences]
    return [f"    {_QUOTE(name)}: {{", *head, '      "occurrences": {', *_join(lines), "      }", "    }"]


def _loop_head(loop: Loop) -> list[str]:
    return [f'      "parent": {_QUOTE(loop.parent)},', _trigger(loop.trigger)]


def _transaction_set_lines(spec: TransactionSet) -> Iterator[str]:
    """The loops in the order the spec holds them, the transaction loop first when it adds
    occurrences."""
    blocks = [_loop_block(TRANSACTION, [], spec.transaction)] if spec.transaction else []
    blocks += [_loop_block(loop.name, _loop_head(loop), loop.occurrences) for loop in spec.loops]
    yield '  "loops": {'
    yield from _join(blocks)
    yield "  }"


def emit(header: Header, spec: Dictionary | TransactionSet) -> str:
    """The package text, ending in one newline. A dictionary's segments are written by id and
    their elements by position, a transaction set's loops and occurrences in map order, so the
    same package gives the same bytes."""
    body = _dictionary_lines(spec) if isinstance(spec, Dictionary) else _transaction_set_lines(spec)
    lines = [
        "{",
        '  "package": {',
        f'    "format": {header.format},',
        f'    "id": {_QUOTE(str(header.id))},',
        f'    "layers": {_list(header.layers)},',
        f'    "bases": {_ids(header.bases)}',
        "  },",
        '  "spec": {',
        *body,
        "}",
        "}",
    ]
    return "\n".join(lines) + "\n"
