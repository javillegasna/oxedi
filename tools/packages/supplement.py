"""A supplement: what no pyx12 map holds, given to the tool as a file and merged into generated
packages. The file is a JSON list of entries `{"package": id, "reason": text, "patch": {...}}`;
each patch is an RFC 7386 merge patch of its package's `spec`, merged in the order the file
gives them. A patch leaf that leaves the value as it was is refused, so a supplement that stops
applying, because the maps came to hold what it writes, is noticed; so is one that changes the
kind of what it replaces, holds what a package cannot (a null inside a list, a number that is not
finite) or adds a member a map keys without the keys it needs."""

import json
import math
import pathlib
from collections.abc import Callable, Iterator, Mapping
from dataclasses import dataclass
from typing import cast

from .model import Json, PackageError, layer_of
from .render import Pattern, kind_of, matches

_KEYS = frozenset({"package", "reason", "patch"})
_ENTRY = '{"package", "reason", "patch"}'

# What each key of an entry must hold: the test, the problem when it fails and what to do.
_REQUIRED: tuple[tuple[str, Callable[[Json], bool], str, str], ...] = (
    ("package", lambda value: isinstance(value, str), 'holds a "package" that is not a text', "name the id of a generated package"),
    (
        "reason",
        lambda value: isinstance(value, str) and bool(value.strip()),
        "gives no reason",
        'say in "reason" why no map holds what the patch writes',
    ),
    (
        "patch",
        lambda value: isinstance(value, dict) and bool(value),
        'holds a "patch" that is not an object with a key',
        "give the merge patch as an object with at least one key",
    ),
)


@dataclass(frozen=True, slots=True)
class Supplement:
    """One entry of a supplement file; `entry` is its 1-based place in the file."""

    entry: int
    package: str
    reason: str
    patch: dict[str, Json]


def _fail(file: str, problem: str, remedy: str) -> PackageError:
    return PackageError(f"supplement {file}", problem, remedy)


def _load(path: pathlib.Path) -> list[Json]:
    """The entries of the JSON list at `path`, at least one; the file is named as it was given."""
    file, give = str(path), f"give a JSON list of {_ENTRY}"
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        raise _fail(file, f"it cannot be read ({error.strerror})", give) from error
    except UnicodeDecodeError as error:
        raise _fail(file, f"it is not UTF-8 text ({error.reason} at byte {error.start})", give) from error
    try:
        data: Json = json.loads(text)
    except ValueError as error:
        raise _fail(file, f"it is not JSON ({error})", give) from error
    if not isinstance(data, list):
        raise _fail(file, f"it is {kind_of(data)}, not a list of entries", give)
    if not data:
        raise _fail(file, "it holds no entry", f"give at least one {_ENTRY}")
    return data


def _entry(file: str, entry: int, data: Json) -> Supplement:
    if not isinstance(data, dict) or set(data) != _KEYS:
        raise _fail(file, f'the keys of entry {entry} are not "package", "reason" and "patch"', "write exactly those three keys")
    for key, holds, problem, remedy in _REQUIRED:
        if not holds(data[key]):
            raise _fail(file, f"entry {entry} {problem}", remedy)
    return Supplement(entry, cast(str, data["package"]), cast(str, data["reason"]), cast(dict[str, Json], data["patch"]))


def read_supplements(path: pathlib.Path) -> tuple[Supplement, ...]:
    """The entries of the supplement at `path`, in file order; raises `PackageError` for text that
    is not a JSON list, an empty list, and an entry with a key it does not know or lacks, a value
    of the wrong kind or an empty reason."""
    return tuple(_entry(str(path), entry, data) for entry, data in enumerate(_load(path), 1))


def merge_patch(target: Json, patch: Json) -> Json:
    """RFC 7386: an object patch merges key by key, a null removes a key, any other value replaces.
    A member a removal leaves empty goes too: an empty object in a package states nothing, so the
    package is written as if the removed fact had never been there."""
    if not isinstance(patch, dict):
        return patch
    merged = dict(target) if isinstance(target, dict) else {}
    for key, value in patch.items():
        child = None if value is None else merge_patch(merged.get(key), value)
        if child is None or child == {}:
            merged.pop(key, None)
        else:
            merged[key] = child
    return merged


def _same(one: Json, other: Json) -> bool:
    """JSON equality: `true` is not `1`, and an object's key order does not count."""
    return json.dumps(one, sort_keys=True) == json.dumps(other, sort_keys=True)


@dataclass(frozen=True, slots=True)
class Whole:
    """What a new member needs: every key of one of `keys`; with none, it needs nothing."""

    keys: tuple[frozenset[str], ...] = ()

    def lacks(self, value: Json) -> bool:
        given = value.keys() if isinstance(value, dict) else frozenset()
        return bool(self.keys) and not any(keys <= given for keys in self.keys)

    def __str__(self) -> str:
        return " or ".join("(" + ", ".join(f'"{key}"' for key in sorted(keys)) + ")" for keys in self.keys)


@dataclass(frozen=True, slots=True)
class Members:
    """The members a map keys (segments, elements, loops, occurrences, ...) by their path in the
    `spec`, each with what a new one needs."""

    wholes: tuple[tuple[Pattern, Whole], ...] = ()

    def whole(self, path: tuple[str, ...]) -> Whole:
        return next((whole for pattern, whole in self.wholes if matches(pattern, path)), Whole())


_ELEMENT = frozenset({"name", "type", "min", "max"})
_NARROWS = Whole((frozenset({"usage"}), frozenset({"codes"}), frozenset({"composite"})))
_OBJECTS = Whole((frozenset({"elements"}),))
_WHOLE: Mapping[str, Members] = {
    "dictionary": Members(
        (
            (("segments", "*"), _OBJECTS),
            (("segments", "*", "elements", "*"), Whole((_ELEMENT, frozenset({"name", "type", "composite"})))),
            (("segments", "*", "elements", "*", "composite", "*"), Whole((_ELEMENT,))),
        )
    ),
    "transaction-set": Members(
        (
            (("loops", "*"), Whole((frozenset({"parent", "trigger", "occurrences"}),))),
            (("loops", "*", "occurrences", "*"), Whole((frozenset({"segment", "pos"}),))),
        )
    ),
    "guide": Members(
        (
            (("loops", "*"), Whole((frozenset({"usage", "occurrences"}),))),
            (("loops", "*", "occurrences", "*"), Whole((frozenset({"usage"}),))),
            (("loops", "*", "occurrences", "*", "elements", "*"), Whole(_NARROWS.keys[:2])),
            (("segments", "*"), _OBJECTS),
            (("segments", "*", "elements", "*"), _NARROWS),
            (("segments", "*", "elements", "*", "composite", "*"), _NARROWS),
        )
    ),
}
_REMOVE = "remove it from the patch, or the entry when nothing is left"


@dataclass(frozen=True, slots=True)
class _Leaf:
    """One key of a patch object, with the object of the package it merges into."""

    held: dict[str, Json]
    key: str
    value: Json
    path: tuple[str, ...]
    members: Members


# A refusal of a leaf: the problem and what to do.
Fault = tuple[str, str]


def _strays(value: Json) -> Iterator[Fault]:
    """What `value` holds that a package cannot: a number that is not finite, and inside a list a
    null, which removes nothing there."""
    if isinstance(value, float) and not math.isfinite(value):
        yield "holds a number that is not finite", "give a finite number"
    items = value if isinstance(value, list) else list(value.values()) if isinstance(value, dict) else []
    for item in items:
        if item is None:
            yield "holds a null inside a list", "leave the null out: a null only removes a member of an object"
        yield from _strays(item)


def _stray(leaf: _Leaf) -> Fault | None:
    return None if isinstance(leaf.value, dict) else next(_strays(leaf.value), None)


def _changes_nothing(leaf: _Leaf) -> Fault | None:
    if leaf.value == {}:
        return "changes nothing, it is an empty object", _REMOVE
    if isinstance(leaf.value, dict) or not _same(merge_patch(leaf.held, {leaf.key: leaf.value}), leaf.held):
        return None
    key = leaf.key
    held = f"already holds {json.dumps(leaf.held[key], ensure_ascii=False)}" if key in leaf.held else f'holds no "{key}"'
    return f"changes nothing, the package {held}", _REMOVE


def _changes_kind(leaf: _Leaf) -> Fault | None:
    if leaf.key not in leaf.held or leaf.value is None:
        return None
    was, given = kind_of(leaf.held[leaf.key]), kind_of(leaf.value)
    return None if was == given else (f"gives {given} where the package holds {was}", f"give {was}, as the package holds there")


def _partial(leaf: _Leaf) -> Fault | None:
    """A new member of what a map keys that lacks a key it needs: a patch over a member the maps
    renamed or moved would otherwise write a stub."""
    whole = leaf.members.whole(leaf.path)
    if leaf.key in leaf.held or leaf.value is None or not whole.lacks(leaf.value):
        return None
    return f"adds a member that is not whole, which needs {whole}", "give the whole member, or patch the one the package holds"


_CHECKS: tuple[Callable[[_Leaf], Fault | None], ...] = (_stray, _changes_nothing, _changes_kind, _partial)


def _faults(target: Json, patch: dict[str, Json], path: tuple[str, ...], members: Members) -> Iterator[tuple[str, str, str]]:
    """Each leaf of `patch` the package cannot take as it is merged into `target`: its key path,
    the problem and what to do."""
    held = target if isinstance(target, dict) else {}
    for key, value in patch.items():
        leaf = _Leaf(held, key, value, (*path, key), members)
        yield from (("/".join(leaf.path), *fault) for fault in (check(leaf) for check in _CHECKS) if fault is not None)
        if isinstance(value, dict):
            yield from _faults(held.get(key), value, leaf.path, members)


def apply(value: dict[str, Json], supplement: Supplement, where: str) -> dict[str, Json]:
    """The package `value` with the supplement's patch merged into its `spec`; raises
    `PackageError` at `where` for the first patch leaf that changes nothing, changes the kind of
    what it replaces, holds a stray null or a number that is not finite, or adds a member that is
    not whole."""
    spec = value.get("spec")
    members = _WHOLE.get(layer_of(supplement.package), Members())
    for path, problem, remedy in _faults(spec, supplement.patch, (), members):
        raise PackageError(where, f'entry {supplement.entry} for {supplement.package}: "{path}" {problem}', remedy)
    return {**value, "spec": merge_patch(spec, supplement.patch)}
