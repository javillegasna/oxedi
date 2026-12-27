"""Writes a package's JSON value in the layout of the built-in packages. A layout names, for a key
path, the form its value is written in and the order of its keys; a path no pattern names is
written on one line. Keys that are all element positions are written in numeric order, others in
the layout's order and then in the order the value holds them."""

from __future__ import annotations

import json
import re
from collections.abc import Mapping
from dataclasses import dataclass

from .model import Json, PackageError, layer_of

# A key path; `"*"` matches any one key.
Pattern = tuple[str, ...]

_POSITION = re.compile(r"\d+(-\d+)?")
_KINDS: tuple[tuple[type | tuple[type, ...], str], ...] = (
    (dict, "an object"),
    (list, "a list"),
    (str, "a text"),
    (bool, "a boolean"),
    (int, "an integer"),
    (float, "a fraction"),
)


def _dump(value: Json) -> str:
    return json.dumps(value, ensure_ascii=False)


def _pad(indent: int) -> str:
    return " " * indent


@dataclass(frozen=True, slots=True)
class _At:
    """Where a value is written: its key path, the indent of the line its key starts and the layout."""

    path: tuple[str, ...]
    indent: int
    layout: Layout

    def child(self, key: str, indent: int) -> _At:
        return _At((*self.path, key), indent, self.layout)


def kind_of(value: Json) -> str:
    """The JSON kind of `value` as a phrase: `an object`, `a text`, `an integer`, ..."""
    return next((name for kind, name in _KINDS if isinstance(value, kind)), "null")


def _refused(value: Json, at: _At, form: Form, wanted: str) -> PackageError:
    kind = kind_of(value)
    where = "layout /" + "/".join(at.path)
    return PackageError(where, f"{form} writes {wanted} and the value is {kind}", f"give the path a form that writes {kind}")


def _object(value: Json, at: _At, form: Form) -> dict[str, Json]:
    if isinstance(value, dict):
        return value
    raise _refused(value, at, form, "an object")


def _comma(blocks: list[list[str]]) -> list[str]:
    """The blocks' lines, a comma after every block's last line but the final one's."""
    lines = [line for block in blocks[:-1] for line in (*block[:-1], block[-1] + ",")]
    return lines + (blocks[-1] if blocks else [])


def _members(members: dict[str, Json], at: _At, indent: int) -> list[str]:
    """One member per block at `indent`, each in the form its path names."""
    blocks = []
    for key, value in members.items():
        child = at.child(key, indent)
        first, *rest = child.layout.form(child.path).lines(value, child)
        blocks.append([f"{_pad(indent)}{_dump(key)}: {first}", *rest])
    return _comma(blocks)


def _pairs(members: dict[str, Json], skip: tuple[str, ...] = ()) -> list[str]:
    """The members not in `skip`, each `"key": value` on one line."""
    return [f"{_dump(key)}: {_dump(value)}" for key, value in members.items() if key not in skip]


def _opened(members: dict[str, Json], key: str, at: _At, form: Form) -> list[str]:
    """The members of `members[key]`, one per line, two spaces in from `at`'s key."""
    inner = at.child(key, at.indent)
    return _members(_object(members[key], inner, form), inner, at.indent + 2)


def _holding(value: Json, key: str, at: _At, form: Form) -> dict[str, Json] | None:
    """`value` when it is an object holding `key`; absent for an object without it or a null (a
    package's removal of what its base holds), which are written on one line. Any other value is
    refused."""
    if value is None:
        return None
    members = _object(value, at, form)
    return members if key in members else None


@dataclass(frozen=True, slots=True)
class Line:
    """The value on one line."""

    def lines(self, value: Json, at: _At) -> list[str]:
        return [_dump(value)]


@dataclass(frozen=True, slots=True)
class Block:
    """One member per line, two spaces in from the key."""

    def lines(self, value: Json, at: _At) -> list[str]:
        return ["{", *_members(_object(value, at, self), at, at.indent + 2), _pad(at.indent) + "}"]


@dataclass(frozen=True, slots=True)
class Flush:
    """One member per line at the key's own indent, the closing brace two spaces left of it."""

    def lines(self, value: Json, at: _At) -> list[str]:
        return ["{", *_members(_object(value, at, self), at, at.indent), _pad(at.indent - 2) + "}"]


@dataclass(frozen=True, slots=True)
class Spaced:
    """One line, a space inside the outer braces."""

    def lines(self, value: Json, at: _At) -> list[str]:
        return ["{ " + ", ".join(_pairs(_object(value, at, self))) + " }"]


@dataclass(frozen=True, slots=True)
class Headed:
    """`key` opens the object, its members one per line; the other members follow its closing
    brace on that line. An object without `key`, or a null, is on one line."""

    key: str

    def lines(self, value: Json, at: _At) -> list[str]:
        members = _holding(value, self.key, at, self)
        if members is None:
            return [_dump(value)]
        rest = "".join(f", {pair}" for pair in _pairs(members, (self.key,)))
        return [f"{{ {_dump(self.key)}: {{", *_opened(members, self.key, at, self), f"{_pad(at.indent)}}}{rest} }}"]


@dataclass(frozen=True, slots=True)
class Tailed:
    """The other members on the first line, then `key` with its members one per line. Without
    `key`, or a null, it is on one line."""

    key: str

    def lines(self, value: Json, at: _At) -> list[str]:
        members = _holding(value, self.key, at, self)
        if members is None:
            return [_dump(value)]
        head = "".join(f"{pair}, " for pair in _pairs(members, (self.key,)))
        return [f"{{{head}{_dump(self.key)}: {{", *_opened(members, self.key, at, self), _pad(at.indent) + "}}"]


@dataclass(frozen=True, slots=True)
class Rows:
    """A list, one item per line, two spaces in from the key."""

    def lines(self, value: Json, at: _At) -> list[str]:
        if not isinstance(value, list):
            raise _refused(value, at, self, "a list")
        rows = [[_pad(at.indent + 2) + _dump(item)] for item in value]
        return ["[", *_comma(rows), _pad(at.indent) + "]"]


Form = Line | Block | Flush | Spaced | Headed | Tailed | Rows


def matches(pattern: Pattern, path: tuple[str, ...]) -> bool:
    """Whether `path` is the pattern's path, `"*"` matching any one key."""
    return len(pattern) == len(path) and all(part in ("*", key) for part, key in zip(pattern, path))


@dataclass(frozen=True, slots=True)
class Layout:
    """Per key path, the form its value is written in and the keys written first; the first
    pattern that matches a path decides."""

    forms: tuple[tuple[Pattern, Form], ...]
    orders: tuple[tuple[Pattern, tuple[str, ...]], ...]

    def form(self, path: tuple[str, ...]) -> Form:
        return next((form for pattern, form in self.forms if matches(pattern, path)), Line())

    def order(self, path: tuple[str, ...]) -> tuple[str, ...]:
        return next((order for pattern, order in self.orders if matches(pattern, path)), ())


def _position(key: str) -> tuple[int, ...]:
    """`"4-1"` as `(4, 1)`, so a component follows its element and `"11"` follows `"5"`."""
    return tuple(int(part) for part in key.split("-"))


def _keys(keys: list[str], order: tuple[str, ...]) -> list[str]:
    """Positions in numeric order; other keys listed in `order` first, the rest after them as
    given (the sort is stable)."""
    if all(_POSITION.fullmatch(key) for key in keys):
        return sorted(keys, key=_position)
    rank = {key: index for index, key in enumerate(order)}
    return sorted(keys, key=lambda key: rank.get(key, len(rank)))


def _ordered(value: Json, path: tuple[str, ...], layout: Layout) -> Json:
    """`value` with every object's keys in the order they are written."""
    if isinstance(value, list):
        return [_ordered(item, (*path, str(index)), layout) for index, item in enumerate(value)]
    if not isinstance(value, dict):
        return value
    return {key: _ordered(value[key], (*path, key), layout) for key in _keys(list(value), layout.order(path))}


def render(value: Json, layout: Layout) -> str:
    """`value` as text in `layout`, ending in one newline; raises `PackageError` naming the path
    whose form does not fit its value."""
    at = _At((), 0, layout)
    return "\n".join(layout.form(()).lines(_ordered(value, (), layout), at)) + "\n"


_PACKAGE_FORMS: tuple[tuple[Pattern, Form], ...] = ((), Block()), (("package",), Block()), (("spec",), Flush())
_PACKAGE_ORDERS: tuple[tuple[Pattern, tuple[str, ...]], ...] = (
    ((), ("package", "spec")),
    (("package",), ("format", "id", "layers", "bases")),
)
_ELEMENT = ("name", "type", "usage", "min", "max", "scale", "codes", "max_repetitions", "composite")

DICTIONARY = Layout(
    (
        *_PACKAGE_FORMS,
        (("spec", "segments"), Block()),
        (("spec", "segments", "*"), Headed("elements")),
        (("spec", "segments", "*", "elements", "*"), Tailed("composite")),
    ),
    (
        *_PACKAGE_ORDERS,
        (("spec", "segments", "*"), ("elements", "syntax", "hierarchy")),
        (("spec", "segments", "*", "elements", "*"), _ELEMENT),
        (("spec", "segments", "*", "elements", "*", "composite", "*"), _ELEMENT),
    ),
)

TRANSACTION_SET = Layout(
    (
        *_PACKAGE_FORMS,
        (("spec", "loops"), Block()),
        (("spec", "loops", "*"), Block()),
        (("spec", "loops", "*", "occurrences"), Block()),
        (("spec", "loops", "*", "trigger"), Spaced()),
    ),
    (
        *_PACKAGE_ORDERS,
        (("spec", "loops", "*"), ("parent", "trigger", "usage", "max", "occurrences")),
        (("spec", "loops", "*", "trigger"), ("segment", "where")),
        (("spec", "loops", "*", "occurrences", "*"), ("segment", "pos", "block")),
    ),
)

_NARROWING = ("usage", "codes", "composite")

GUIDE = Layout(
    (
        *_PACKAGE_FORMS,
        (("spec", "loops"), Block()),
        (("spec", "loops", "*"), Block()),
        (("spec", "loops", "*", "occurrences"), Block()),
        (("spec", "segments"), Block()),
        (("spec", "segments", "*"), Headed("elements")),
        (("spec", "segments", "*", "elements", "*"), Tailed("composite")),
        (("spec", "balancing"), Block()),
        (("spec", "balancing", "*"), Block()),
        (("spec", "balancing", "*", "target"), Rows()),
        (("spec", "balancing", "*", "sum"), Rows()),
    ),
    (
        *_PACKAGE_ORDERS,
        (("spec",), ("version", "loops", "segments", "balancing")),
        (("spec", "loops", "*"), ("usage", "max", "under", "occurrences")),
        (("spec", "loops", "*", "occurrences", "*"), ("segment", "pos", "usage", "max", "qualifier", "elements")),
        (("spec", "loops", "*", "occurrences", "*", "elements", "*"), _NARROWING),
        (("spec", "segments", "*"), ("elements",)),
        (("spec", "segments", "*", "elements", "*"), _NARROWING),
        (("spec", "segments", "*", "elements", "*", "composite", "*"), _NARROWING),
        (("spec", "version"), ("segment", "element")),
        (("spec", "balancing", "*"), ("per", "target", "sum")),
        (("spec", "balancing", "*", "*", "*"), ("loop", "occurrence", "elements", "sign")),
    ),
)

# The layout of each package layer, the second part of a package id.
LAYOUTS: Mapping[str, Layout] = {"dictionary": DICTIONARY, "transaction-set": TRANSACTION_SET, "guide": GUIDE}


def layout_of(package_id: str) -> Layout:
    """The layout of the package `package_id` names, by its layer; raises `PackageError` for a
    layer no layout writes."""
    layer = layer_of(package_id)
    layout = LAYOUTS.get(layer)
    if layout is None:
        known = ", ".join(LAYOUTS)
        raise PackageError(f"package {package_id}", f'its layer "{layer}" has no layout', f"give it one of the layers {known}")
    return layout
