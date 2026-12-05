"""A supplement: what no pyx12 map holds, given to the tool as a file and merged into one
generated package. The file is `{"package": id, "reason": text, "patch": {...}}`; the patch is an
RFC 7386 merge patch of the package's `spec`."""

import json
import pathlib
from collections.abc import Callable
from dataclasses import dataclass
from typing import cast

from .model import PackageError

Json = None | bool | int | float | str | list["Json"] | dict[str, "Json"]

_KEYS = frozenset({"package", "reason", "patch"})

# What each key must hold: the test, the problem when it fails and what to do.
_REQUIRED: tuple[tuple[str, Callable[[Json], bool], str, str], ...] = (
    ("package", lambda value: isinstance(value, str), '"package" is not a text', "name the id of a generated package"),
    (
        "reason",
        lambda value: isinstance(value, str) and bool(value.strip()),
        "it gives no reason",
        'say in "reason" why no map holds what the patch writes',
    ),
    ("patch", lambda value: isinstance(value, dict), '"patch" is not an object', "give the merge patch as an object"),
)


@dataclass(frozen=True, slots=True)
class Supplement:
    package: str
    reason: str
    patch: dict[str, Json]


def _fail(file: str, problem: str, remedy: str) -> PackageError:
    return PackageError(f"supplement {file}", problem, remedy)


def _load(path: pathlib.Path) -> dict[str, Json]:
    """The JSON object at `path` with exactly the three keys."""
    try:
        data: Json = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, ValueError) as error:
        raise _fail(path.name, f"it cannot be read as JSON ({error})", "give a JSON file") from error
    if not isinstance(data, dict) or set(data) != _KEYS:
        raise _fail(path.name, 'its keys are not "package", "reason" and "patch"', "write exactly those three keys")
    return data


def read_supplement(path: pathlib.Path) -> Supplement:
    """The supplement at `path`; raises `PackageError` for text that is not JSON, a key it does
    not know or lacks, a value of the wrong kind or an empty reason."""
    data = _load(path)
    for key, holds, problem, remedy in _REQUIRED:
        if not holds(data[key]):
            raise _fail(path.name, problem, remedy)
    return Supplement(cast(str, data["package"]), cast(str, data["reason"]), cast(dict[str, Json], data["patch"]))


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


def apply(text: str, supplement: Supplement) -> str:
    """The package `text` with the supplement's patch merged into its `spec`, written as JSON
    with two-space indent."""
    package: dict[str, Json] = json.loads(text)
    package["spec"] = merge_patch(package["spec"], supplement.patch)
    return json.dumps(package, indent=2, ensure_ascii=False) + "\n"
