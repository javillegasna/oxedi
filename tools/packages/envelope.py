"""The envelope package as an input of the guide: what it states of each envelope segment's
elements, as narrowings, so the guide writes only what goes beyond it. A guide's segment entry
that the envelope already says is then not repeated.

Only a full envelope package is read: one with `bases` is a delta, which does not say the whole of
a segment. The file is read strictly: what is not as an envelope package writes it is refused with
the file, the key path and what it holds instead, never read as stating nothing."""

import json
import pathlib
import re
from collections.abc import Mapping
from dataclasses import dataclass

from .model import GuideUsage, Json, Narrowing, PackageError, layer_of
from .render import kind_of

Envelope = Mapping[str, tuple[Narrowing, ...]]

_GIVE = "give an oxedi envelope package"
_POSITION = re.compile(r"[1-9][0-9]*")
_USAGES = {usage.value: usage for usage in GuideUsage}


def _path(at: tuple[str, ...]) -> str:
    """A key path as the refusals quote it; the file itself is `it`."""
    return '"' + "/".join(at) + '"' if at else "it"


@dataclass(frozen=True, slots=True)
class _File:
    """The envelope file being read, named as it was given."""

    path: pathlib.Path

    def fail(self, problem: str, remedy: str = _GIVE) -> PackageError:
        return PackageError(f"envelope {self.path}", problem, remedy)

    def field(self, holder: dict[str, Json], key: str, at: tuple[str, ...]) -> Json:
        if key not in holder:
            raise self.fail(f"it holds no {_path((*at, key))}")
        return holder[key]

    def object(self, value: Json, at: tuple[str, ...]) -> dict[str, Json]:
        if isinstance(value, dict):
            return value
        raise self.fail(f"{_path(at)} is {kind_of(value)}, not an object")

    def member(self, holder: dict[str, Json], key: str, at: tuple[str, ...]) -> dict[str, Json]:
        """The object `holder` holds at `key`."""
        return self.object(self.field(holder, key, at), (*at, key))

    def texts(self, value: Json, at: tuple[str, ...]) -> tuple[str, ...]:
        if isinstance(value, list) and all(isinstance(item, str) for item in value):
            return tuple(str(item) for item in value)
        raise self.fail(f"{_path(at)} is {kind_of(value)}, not a list of texts")

    def position(self, key: str, at: tuple[str, ...]) -> int:
        if _POSITION.fullmatch(key):
            return int(key)
        raise self.fail(f"{_path((*at, key))} is not keyed by a 1-based position written in digits with no leading zero")

    def usage(self, fields: dict[str, Json], at: tuple[str, ...]) -> GuideUsage:
        """The element's usage; one that does not say it is situational."""
        value = fields.get("usage", GuideUsage.SITUATIONAL.value)
        if isinstance(value, str) and value in _USAGES:
            return _USAGES[value]
        words = ", ".join(json.dumps(word) for word in _USAGES)
        raise self.fail(f"{_path((*at, 'usage'))} is {json.dumps(value)}, not one of {words}")


def _narrowing(file: _File, position: str, element: Json, at: tuple[str, ...]) -> Narrowing:
    """An element of the package as what it narrows: required when its usage says so, its codes
    and, for a composite, its components."""
    here = (*at, position)
    fields = file.object(element, here)
    parts = file.object(fields.get("composite", {}), (*here, "composite"))
    return Narrowing(
        file.position(position, at),
        file.usage(fields, here) is GuideUsage.REQUIRED,
        file.texts(fields.get("codes", []), (*here, "codes")),
        tuple(_narrowing(file, part, parts[part], (*here, "composite")) for part in parts),
    )


def _check_package(file: _File, data: dict[str, Json]) -> None:
    """The file is a full envelope package: its layers, its id and no bases."""
    package = file.member(data, "package", ())
    layers = file.field(package, "layers", ("package",))
    if layers != ["envelope"]:
        raise file.fail(f"its layers are {json.dumps(layers)}, so it is not an envelope package", f'{_GIVE}, layers ["envelope"]')
    identifier = file.field(package, "id", ("package",))
    if not isinstance(identifier, str) or layer_of(identifier) != "envelope":
        raise file.fail(f"its id {json.dumps(identifier)} is not an envelope package's", f"{_GIVE}, id oxedi/envelope/<release>")
    bases = file.field(package, "bases", ("package",))
    if not isinstance(bases, list):
        raise file.fail(f'"package/bases" is {kind_of(bases)}, not a list')
    if bases:
        listed = ", ".join(str(base) for base in bases)
        raise file.fail(f"it has bases ({listed})", "give a full envelope package, one with no bases")


def _load(file: _File) -> dict[str, Json]:
    try:
        text = file.path.read_text(encoding="utf-8")
    except OSError as error:
        raise file.fail(f"it cannot be read ({error.strerror})") from error
    except UnicodeDecodeError as error:
        raise file.fail(f"it is not UTF-8 text ({error.reason} at byte {error.start})") from error
    try:
        data: Json = json.loads(text)
    except ValueError as error:
        raise file.fail(f"it is not JSON ({error})") from error
    return file.object(data, ())


def read_envelope(path: pathlib.Path) -> Envelope:
    """Each segment of the envelope package at `path` with its elements as narrowings; raises
    `PackageError` for a file that is not a full envelope package."""
    file = _File(path)
    data = _load(file)
    _check_package(file, data)
    at = ("spec", "segments")
    segments = file.member(file.member(data, "spec", ()), "segments", ("spec",))
    read: dict[str, tuple[Narrowing, ...]] = {}
    for segment, body in segments.items():
        here = (*at, segment, "elements")
        elements = file.member(file.object(body, (*at, segment)), "elements", (*at, segment))
        read[segment] = tuple(_narrowing(file, position, elements[position], here) for position in elements)
    return read
