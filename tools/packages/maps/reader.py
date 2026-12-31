"""Reads a pyx12 v1 map (`map.xsd`) into a `TransactionMap`: one function per node kind, each
reading its children through `_children`, which refuses a tag the model does not hold."""

import pathlib
import re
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
from .refs import ref

_LOOP_TAGS = frozenset({"name", "usage", "pos", "repeat", "segment", "loop"})
_SEGMENT_TAGS = frozenset(
    {"name", "usage", "pos", "max_use", "syntax", "element", "composite"}
)
_ELEMENT_TAGS = frozenset(
    {"data_ele", "name", "usage", "seq", "repeat", "valid_codes", "regex"}
)
_COMPOSITE_TAGS = frozenset({"data_ele", "name", "usage", "seq", "repeat", "element", "refdes"})
E = TypeVar("E", bound=Enum)
_TRANSACTION_TAGS = frozenset({"name", "loop"})
_SCHEMA_LOCATION = "{http://www.w3.org/2001/XMLSchema-instance}noNamespaceSchemaLocation"
# The attributes map.xsd lets a node carry: xid and type are read by the node's own function,
# the others are a value the schema lets be written as an attribute or as a child.
_ATTRIBUTES = {
    "transaction": frozenset({"xid", _SCHEMA_LOCATION}),
    "loop": frozenset({"xid", "type", "pos", "usage", "repeat"}),
    "segment": frozenset({"xid", "usage", "pos", "max_use"}),
    "composite": frozenset({"xid", "data_ele", "usage", "seq"}),
    "element": frozenset({"xid", "data_ele", "name", "usage", "seq"}),
    "valid_codes": frozenset({"external"}),
    # The tags of dataele.xml and codes.xml, read through the same gate.
    "data_elements": frozenset(),
    "data_ele": frozenset({"ele_num", "data_type", "min_len", "max_len", "name"}),
    "codesets": frozenset(),
    "codeset": frozenset(),
    "version": frozenset(),
}
_RULE = re.compile(r"[EPCLR](?:[0-9]{2}){2,20}")
# A <pos> by its width: pyx12's 4010 maps write three digits and its 5010 maps four, so a
# three-digit position is scaled into the four-digit space ("080" is 800, as "0800").
_POSITION_SCALE = {3: 10, 4: 1}


@dataclass(frozen=True, slots=True)
class Where:
    file: str
    path: tuple[str, ...]

    def into(self, name: str) -> "Where":
        return Where(self.file, (*self.path, name))

    def fail(self, problem: str, remedy: str) -> MapError:
        return MapError(self.file, self.path, problem, remedy)


def read_map(path: pathlib.Path) -> TransactionMap:
    """Read the map at `path`; raises `MapError` for anything the model cannot hold."""
    file = path.name
    root = parse_xml(path)
    where = Where(file, (root.tag,))
    if root.tag != "transaction":
        raise where.fail(f"the root is <{root.tag}>, not <transaction>", "give a pyx12 v1 map")
    where = Where(file, (_need_xid(root, where),))
    groups = children(root, _TRANSACTION_TAGS, where)
    text_of(groups, "name", where)
    loops = groups.get("loop", [])
    if len(loops) != 1:
        raise where.fail(f"{len(loops)} top loops", "a map holds exactly one top <loop>")
    top = _loop(loops[0], where)
    guide = _only_code(top, "GS", 8, where)
    return TransactionMap(_only_code(top, "ST", 1, where), guide[:6], guide, file, where.path[0], top)


def parse_xml(path: pathlib.Path) -> ET.Element:
    try:
        return ET.parse(path).getroot()
    except ET.ParseError as error:
        line, column = error.position
        raise MapError(
            path.name, ("xml",), f"the file is not valid XML: {error}",
            f"fix the XML at line {line}, column {column}",
        ) from error
    except OSError as error:
        raise MapError(path.name, ("xml",), f"the file cannot be read: {error}", "check that it exists and can be read") from error


def children(node: ET.Element, known: frozenset[str], where: Where) -> dict[str, list[ET.Element]]:
    """The children by tag, refusing an unknown tag or attribute. A value the schema lets be an
    attribute joins its group as a child with that text; written both ways it must agree."""
    groups = _group(node, known, where)
    _refuse_unread_attributes(node, where)
    for name, value in node.attrib.items():
        if name in known:
            _merge_attribute(groups, name, value, where)
    return groups


def _group(node: ET.Element, known: frozenset[str], where: Where) -> dict[str, list[ET.Element]]:
    groups: dict[str, list[ET.Element]] = {}
    for child in node:
        if child.tag not in known:
            raise where.into(child.tag).fail(
                f"<{child.tag}> is not a child of <{node.tag}> in the model",
                f"remove it, or teach the model: it knows {', '.join(sorted(known))}",
            )
        groups.setdefault(child.tag, []).append(child)
    return groups


def _refuse_unread_attributes(node: ET.Element, where: Where) -> None:
    allowed = _ATTRIBUTES.get(node.tag, frozenset())
    for name in node.attrib:
        if name not in allowed:
            raise where.fail(
                f'attribute "{name}" of <{node.tag}> is not read by the model',
                f"remove it, or teach the model: it reads {', '.join(sorted(allowed)) or 'none'}",
            )


def _merge_attribute(groups: dict[str, list[ET.Element]], name: str, value: str, where: Where) -> None:
    written = groups.setdefault(name, [])
    if not written:
        attribute = ET.Element(name)
        attribute.text = value
        written.append(attribute)
        return
    child_text = (written[0].text or "").strip()
    if child_text != value.strip():
        raise where.into(name).fail(
            f'{name} is "{value}" as an attribute and "{child_text}" as a child',
            f"write {name} once, or the same both ways",
        )


def _need_xid(node: ET.Element, where: Where) -> str:
    xid = (node.get("xid") or "").strip()
    if not xid:
        raise where.fail(f"<{node.tag}> has no xid", "write the xid attribute")
    return xid


def single(groups: dict[str, list[ET.Element]], tag: str, where: Where) -> ET.Element:
    found = groups.get(tag, [])
    if len(found) != 1:
        raise where.fail(f"{len(found)} <{tag}> children, wanted 1", f"write one <{tag}>")
    return found[0]


def text_of(groups: dict[str, list[ET.Element]], tag: str, where: Where) -> str:
    return (single(groups, tag, where).text or "").strip()


def number_of(text: str, tag: str, where: Where) -> int:
    if not text.isascii() or not text.isdecimal():
        raise where.into(tag).fail(f'<{tag}> is "{text}", not a number', f"write digits in <{tag}>")
    return int(text)


def _position(groups: dict[str, list[ET.Element]], where: Where) -> int:
    text = text_of(groups, "pos", where)
    if len(text) not in _POSITION_SCALE:
        raise where.fail(f'<pos> is "{text}", not three or four digits', "write the position as pyx12 does: 080 or 0800")
    return number_of(text, "pos", where) * _POSITION_SCALE[len(text)]


def _enum(cls: type[E], text: str, tag: str, where: Where, remedy: str) -> E:
    try:
        return cls(text)
    except ValueError:
        raise where.into(tag).fail(f'{tag} is "{text}"', remedy) from None


def _repeat(text: str, where: Where) -> Repeat:
    if text == ">1":
        return Unbounded()
    return Bounded(number_of(text, "repeat", where))


def _loop(node: ET.Element, parent: Where) -> LoopNode:
    xid = _need_xid(node, parent)
    where = parent.into(xid)
    groups = children(node, _LOOP_TAGS, where)
    return LoopNode(
        xid=xid,
        name=text_of(groups, "name", where),
        kind=_enum(LoopKind, node.get("type", "plain"), "type", where, "write explicit or wrapper, or no type"),
        usage=_enum(Usage, text_of(groups, "usage", where), "usage", where, "write R, S or N"),
        position=_position(groups, where),
        repeat=_repeat(text_of(groups, "repeat", where), where),
        segments=tuple(_segment(s, where) for s in groups.get("segment", [])),
        loops=tuple(_loop(n, where) for n in groups.get("loop", [])),
    )


def _segment(node: ET.Element, parent: Where) -> SegmentPlace:
    xid = _need_xid(node, parent)
    where = parent.into(xid)
    groups = children(node, _SEGMENT_TAGS, where)
    elements = [*groups.get("element", []), *groups.get("composite", [])]
    return SegmentPlace(
        segment=xid,
        name=text_of(groups, "name", where),
        usage=_enum(Usage, text_of(groups, "usage", where), "usage", where, "write R, S or N"),
        position=_position(groups, where),
        max_use=_repeat(text_of(groups, "max_use", where), where),
        elements=_ordered([_place(e, where.into(_name(e, xid, where))) for e in elements], where),
        syntax=tuple(_rule((s.text or "").strip(), where) for s in groups.get("syntax", [])),
    )


def _rule(rule: str, where: Where) -> str:
    """A syntax rule as X12 writes it: a letter of E, P, C, L or R and two or more 2-digit positions."""
    if not _RULE.fullmatch(rule):
        raise where.into("syntax").fail(
            f'the syntax rule "{rule}" is not a letter of E, P, C, L or R and two or more 2-digit positions',
            "write the rule as X12 does, for example P0304",
        )
    return rule


def split_rule(rule: str) -> tuple[str, tuple[int, ...]]:
    """The kind letter and the positions of a rule `_rule` accepted."""
    return rule[0], tuple(int(rule[i : i + 2]) for i in range(1, len(rule), 2))


def _ordered(places: list[ElementPlace], where: Where) -> tuple[ElementPlace, ...]:
    """The places by position; two places on one position are an error."""
    ordered = sorted(places, key=lambda place: place.position)
    for before, after in zip(ordered, ordered[1:]):
        if before.position == after.position:
            raise where.fail(f"seq {after.position} is written twice", "give each element its own seq")
    return tuple(ordered)


def _name(node: ET.Element, segment: str, where: Where) -> str:
    """An element's or a composite's xid. pyx12's 4010 maps write a composite without one, so
    such a composite is named by its reference, from its seq."""
    if node.tag != "composite" or node.get("xid") is not None:
        return _need_xid(node, where)
    seq = node.get("seq") or node.findtext("seq") or ""
    return ref(segment, number_of(seq.strip(), "seq", where))


def _check_refdes(groups: dict[str, list[ET.Element]], where: Where) -> None:
    """A composite's <refdes> restates its reference, the name it is read by here; one that says
    anything else is refused, so the two never disagree unseen."""
    for node in groups.get("refdes", []):
        text = (node.text or "").strip()
        if text != where.path[-1]:
            raise where.into("refdes").fail(
                f'<refdes> is "{text}", not {where.path[-1]}, the name the composite is read by',
                "write the composite's own reference in <refdes>, or remove it",
            )


def _place(node: ET.Element, where: Where) -> ElementPlace:
    """An element or a composite at `where`: a composite is told by its tag and holds its
    components, none when a map does not use it."""
    composite = node.tag == "composite"
    groups = children(node, _COMPOSITE_TAGS if composite else _ELEMENT_TAGS, where)
    _check_refdes(groups, where)
    codes, external = _codes(groups, where)
    return ElementPlace(
        position=number_of(text_of(groups, "seq", where), "seq", where),
        data_element=text_of(groups, "data_ele", where),
        name=text_of(groups, "name", where),
        usage=_enum(Usage, text_of(groups, "usage", where), "usage", where, "write R, S or N"),
        codes=codes,
        external_codes=external,
        repeat=_repeat(text_of(groups, "repeat", where), where) if "repeat" in groups else Bounded(1),
        regex=tuple((r.text or "").strip() for r in groups.get("regex", [])),
        composite=composite,
        parts=_ordered([_place(e, where.into(_need_xid(e, where))) for e in groups.get("element", [])], where),
    )


def _codes(groups: dict[str, list[ET.Element]], where: Where) -> tuple[tuple[str, ...], str | None]:
    if "valid_codes" not in groups:
        return (), None
    block = single(groups, "valid_codes", where)
    codes = children(block, frozenset({"code"}), where.into("valid_codes"))
    return tuple((c.text or "").strip() for c in codes.get("code", [])), block.get("external")


def _segments(loop: LoopNode) -> Iterator[SegmentPlace]:
    yield from loop.segments
    for child in loop.loops:
        yield from _segments(child)


def _only_code(top: LoopNode, segment: str, seq: int, where: Where) -> str:
    """The one valid code of element `seq` of the first `segment`: the map names its own ids."""
    codes = [e.codes for s in _segments(top) if s.segment == segment for e in s.elements if e.position == seq]
    if codes and len(codes[0]) == 1:
        return codes[0][0]
    raise where.fail(
        f"{ref(segment, seq)} does not hold exactly one valid code",
        f"give {ref(segment, seq)} of the map one <code>: it names the transaction",
    )
