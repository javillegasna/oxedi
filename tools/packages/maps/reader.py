"""Reads a pyx12 v1 map (`map.xsd`) into a `TransactionMap`: one function per node kind, each
reading its children through `_children`, which refuses a tag the model does not hold."""

import pathlib
import xml.etree.ElementTree as ET
from collections.abc import Iterator
from dataclasses import dataclass
from enum import Enum
from typing import TypeVar

from .errors import MapError
from .model import (
    Bounded,
    ElementPlace,
    LoopKind,
    LoopNode,
    Repeat,
    SegmentPlace,
    TransactionMap,
    Unbounded,
    Usage,
)

_LOOP_TAGS = frozenset({"name", "usage", "pos", "repeat", "segment", "loop"})
_SEGMENT_TAGS = frozenset(
    {"name", "usage", "pos", "max_use", "syntax", "element", "composite"}
)
_ELEMENT_TAGS = frozenset(
    {"data_ele", "name", "usage", "seq", "repeat", "valid_codes", "regex"}
)
_COMPOSITE_TAGS = frozenset({"data_ele", "name", "usage", "seq", "repeat", "element"})
E = TypeVar("E", bound=Enum)
_TRANSACTION_TAGS = frozenset({"name", "loop"})


@dataclass(frozen=True, slots=True)
class _Where:
    file: str
    path: tuple[str, ...]

    def into(self, name: str) -> "_Where":
        return _Where(self.file, (*self.path, name))

    def fail(self, problem: str, remedy: str) -> MapError:
        return MapError(self.file, self.path, problem, remedy)


def read_map(path: pathlib.Path) -> TransactionMap:
    """Read the map at `path`; raises `MapError` for anything the model cannot hold."""
    file = path.name
    try:
        root = ET.parse(path).getroot()
    except (ET.ParseError, OSError) as error:
        raise MapError(file, (), f"the file cannot be read as XML: {error}", "check the file") from error
    where = _Where(file, (root.get("xid", ""),))
    if root.tag != "transaction":
        raise where.fail(f'the root is <{root.tag}>, not <transaction>', "give a pyx12 v1 map")
    groups = _children(root, _TRANSACTION_TAGS, where)
    loops = groups.get("loop", [])
    if len(loops) != 1:
        raise where.fail(f"{len(loops)} top loops", "a map holds exactly one top <loop>")
    top = _loop(loops[0], where)
    guide = _only_code(top, "GS", 8, where)
    return TransactionMap(_only_code(top, "ST", 1, where), guide[:6], guide, file, top)


def _children(node: ET.Element, known: frozenset[str], where: _Where) -> dict[str, list[ET.Element]]:
    groups: dict[str, list[ET.Element]] = {}
    for child in node:
        if child.tag not in known:
            raise where.into(child.tag).fail(
                f"<{child.tag}> is not a child of <{node.tag}> in the model",
                f"remove it, or teach the model: it knows {', '.join(sorted(known))}",
            )
        groups.setdefault(child.tag, []).append(child)
    return groups


def _need_xid(node: ET.Element, where: _Where) -> str:
    xid = (node.get("xid") or "").strip()
    if not xid:
        raise where.fail(f"<{node.tag}> has no xid", "write the xid attribute")
    return xid


def _single(groups: dict[str, list[ET.Element]], tag: str, where: _Where) -> ET.Element:
    found = groups.get(tag, [])
    if len(found) != 1:
        raise where.fail(f"{len(found)} <{tag}> children, wanted 1", f"write one <{tag}>")
    return found[0]


def _text(groups: dict[str, list[ET.Element]], tag: str, where: _Where) -> str:
    return (_single(groups, tag, where).text or "").strip()


def _number(text: str, tag: str, where: _Where) -> int:
    if not text.isascii() or not text.isdecimal():
        raise where.into(tag).fail(f'<{tag}> is "{text}", not a number', f"write digits in <{tag}>")
    return int(text)


def _enum(cls: type[E], text: str, tag: str, where: _Where, remedy: str) -> E:
    try:
        return cls(text)
    except ValueError:
        raise where.into(tag).fail(f'{tag} is "{text}"', remedy) from None


def _repeat(text: str, where: _Where) -> Repeat:
    if text == ">1":
        return Unbounded()
    return Bounded(_number(text, "repeat", where))


def _loop(node: ET.Element, parent: _Where) -> LoopNode:
    xid = _need_xid(node, parent)
    where = parent.into(xid)
    groups = _children(node, _LOOP_TAGS, where)
    return LoopNode(
        xid=xid,
        name=_text(groups, "name", where),
        kind=_enum(LoopKind, node.get("type", "plain"), "type", where, "write explicit or wrapper, or no type"),
        usage=_enum(Usage, _text(groups, "usage", where), "usage", where, "write R, S or N"),
        position=_number(_text(groups, "pos", where), "pos", where),
        repeat=_repeat(_text(groups, "repeat", where), where),
        segments=tuple(_segment(s, where) for s in groups.get("segment", [])),
        loops=tuple(_loop(n, where) for n in groups.get("loop", [])),
    )


def _segment(node: ET.Element, parent: _Where) -> SegmentPlace:
    xid = _need_xid(node, parent)
    where = parent.into(xid)
    groups = _children(node, _SEGMENT_TAGS, where)
    elements = [*groups.get("element", []), *groups.get("composite", [])]
    return SegmentPlace(
        segment=xid,
        name=_text(groups, "name", where),
        usage=_enum(Usage, _text(groups, "usage", where), "usage", where, "write R, S or N"),
        position=_number(_text(groups, "pos", where), "pos", where),
        max_use=_repeat(_text(groups, "max_use", where), where),
        elements=tuple(sorted((_place(e, where) for e in elements), key=lambda place: place.position)),
        syntax=tuple((s.text or "").strip() for s in groups.get("syntax", [])),
    )


def _place(node: ET.Element, parent: _Where) -> ElementPlace:
    """An element or a composite: a composite is told by its tag and holds its components."""
    where = parent.into(_need_xid(node, parent))
    composite = node.tag == "composite"
    groups = _children(node, _COMPOSITE_TAGS if composite else _ELEMENT_TAGS, where)
    codes, external = _codes(groups, where)
    return ElementPlace(
        position=_number(_text(groups, "seq", where), "seq", where),
        data_element=_text(groups, "data_ele", where),
        name=_text(groups, "name", where),
        usage=_enum(Usage, _text(groups, "usage", where), "usage", where, "write R, S or N"),
        codes=codes,
        external_codes=external,
        repeat=_repeat(_text(groups, "repeat", where), where) if "repeat" in groups else Bounded(1),
        regex=tuple((r.text or "").strip() for r in groups.get("regex", [])),
        parts=tuple(_place(e, where) for e in groups.get("element", []) if composite),
    )


def _codes(groups: dict[str, list[ET.Element]], where: _Where) -> tuple[tuple[str, ...], str | None]:
    if "valid_codes" not in groups:
        return (), None
    block = _single(groups, "valid_codes", where)
    return tuple((c.text or "").strip() for c in block), block.get("external")


def _segments(loop: LoopNode) -> Iterator[SegmentPlace]:
    yield from loop.segments
    for child in loop.loops:
        yield from _segments(child)


def _only_code(top: LoopNode, segment: str, seq: int, where: _Where) -> str:
    """The one valid code of element `seq` of the first `segment`: the map names its own ids."""
    codes = [e.codes for s in _segments(top) if s.segment == segment for e in s.elements if e.position == seq]
    if codes and len(codes[0]) == 1:
        return codes[0][0]
    raise where.fail(
        f"{segment}{seq:02d} does not hold exactly one valid code",
        f"give {segment}{seq:02d} of the map one <code>: it names the transaction",
    )
