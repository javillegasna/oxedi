"""A supplement: what no pyx12 map holds, given to the tool as a file and merged into generated
packages. The file is a JSON list of entries `{"package": id, "reason": text, "patch": {...}}`;
each patch is an RFC 7386 merge patch of its package's `spec`, merged in the order the file
gives them. A patch leaf that leaves the value as it was is refused, so a supplement that stops
applying, because the maps came to hold what it writes, is noticed."""

import json
import pathlib
from collections.abc import Callable, Iterator
from dataclasses import dataclass
from typing import cast

from .model import PackageError

Json = None | bool | int | float | str | list["Json"] | dict[str, "Json"]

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
        raise _fail(file, "it is not a list of entries", give)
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
    """RFC 7386: an object patch merges key by key, a null removes a key, any other value replaces."""
    if not isinstance(patch, dict):
        return patch
    merged = dict(target) if isinstance(target, dict) else {}
    for key, value in patch.items():
        if value is None:
            merged.pop(key, None)
        else:
            merged[key] = merge_patch(merged.get(key), value)
    return merged


def _same(one: Json, other: Json) -> bool:
    """JSON equality: `true` is not `1`, and an object's key order does not count."""
    return json.dumps(one, sort_keys=True) == json.dumps(other, sort_keys=True)


def _idle(target: Json, patch: dict[str, Json], path: tuple[str, ...]) -> Iterator[tuple[str, str]]:
    """Each leaf of `patch` (a value that is not an object, a null, or an empty object) whose
    merge leaves `target` as it was: its key path and why."""
    held = target if isinstance(target, dict) else {}
    for key, value in patch.items():
        at = (*path, key)
        if value == {}:
            yield "/".join(at), "it is an empty object"
        elif isinstance(value, dict):
            yield from _idle(held.get(key), value, at)
        elif _same(merge_patch(held, {key: value}), held):
            holds = f"already holds {json.dumps(held[key], ensure_ascii=False)}" if key in held else f'holds no "{key}"'
            yield "/".join(at), f"the package {holds}"


def apply(value: dict[str, Json], supplement: Supplement, where: str) -> dict[str, Json]:
    """The package `value` with the supplement's patch merged into its `spec`; raises
    `PackageError` at `where` for the first patch leaf that changes nothing."""
    spec = value.get("spec")
    for path, why in _idle(spec, supplement.patch, ()):
        raise PackageError(
            where,
            f'entry {supplement.entry} for {supplement.package}: "{path}" changes nothing, {why}',
            "remove it from the patch, or the entry when nothing is left",
        )
    return {**value, "spec": merge_patch(spec, supplement.patch)}
