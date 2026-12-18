"""The blocks package a transaction set is based on: its id, read from the package header, and the
segments each of its blocks has a form for. The file is refused when it is not a blocks package or
not of the maps' release, or when one segment is a form of two blocks."""

import json
import pathlib
from collections.abc import Iterable, Mapping
from dataclasses import dataclass

from .model import Json, PackageError, PackageId, layer_of

_GIVE = "give an oxedi blocks package, id oxedi/blocks/<release>"


def _fail(path: pathlib.Path, problem: str, remedy: str = _GIVE) -> PackageError:
    return PackageError(f"blocks {path}", problem, remedy)


@dataclass(frozen=True, slots=True)
class Blocks:
    """A blocks package: its id and the block each segment is a form of."""

    id: PackageId
    forms: Mapping[str, str]


def _load(path: pathlib.Path) -> Json:
    """The JSON value of the file at `path`."""
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise _fail(path, f"it cannot be read ({error.strerror})") from error
    except ValueError as error:
        raise _fail(path, f"it is not JSON ({error})") from error


def _header(data: Json, path: pathlib.Path) -> dict[str, Json]:
    """The `package` header of the value `data` read from `path`."""
    package = data.get("package") if isinstance(data, dict) else None
    if not isinstance(package, dict):
        raise _fail(path, 'it holds no "package" object')
    return package


def _id(header: dict[str, Json], path: pathlib.Path, releases: Iterable[str]) -> PackageId:
    """The id in `header`; raises `PackageError` when it is not `<author>/blocks/<release>`, the
    layers are not `["blocks"]` or the release is not each of `releases`."""
    identifier = header.get("id")
    if not isinstance(identifier, str):
        raise _fail(path, 'it holds no "package/id" text')
    if layer_of(identifier) != "blocks":
        raise _fail(path, f'its id "{identifier}" is of layer "{layer_of(identifier)}", not "blocks"')
    layers = header.get("layers")
    if layers != ["blocks"]:
        problem = f"its layers are {json.dumps(layers)}, so it is not a blocks package"
        raise _fail(path, problem, 'give an oxedi blocks package, layers ["blocks"]')
    parts = identifier.split("/")
    if len(parts) != 3:
        raise _fail(path, f'its id "{identifier}" is not <author>/blocks/<release>')
    author, _, release = parts
    for wanted in releases:
        if release != wanted:
            raise _fail(
                path,
                f'its id "{identifier}" is release {release} and the map is release {wanted}',
                "give the blocks package of the map's release",
            )
    try:
        return PackageId(author, "blocks", release, None, None)
    except PackageError as error:
        raise _fail(path, f'its id "{identifier}" is not valid: {error.problem}', error.remedy) from error


def _forms(data: Json, path: pathlib.Path) -> dict[str, str]:
    """The block each segment is a form of, from `spec/blocks/<name>/forms`; raises `PackageError`
    for a spec without them or a segment two blocks have a form for."""
    spec = data.get("spec") if isinstance(data, dict) else None
    blocks = spec.get("blocks") if isinstance(spec, dict) else None
    if not isinstance(blocks, dict):
        raise _fail(path, 'it holds no "spec/blocks" object', 'give the spec a "blocks" object, one entry per block')
    owners: dict[str, str] = {}
    for name, block in blocks.items():
        forms = block.get("forms") if isinstance(block, dict) else None
        if not isinstance(forms, dict):
            raise _fail(path, f'its block "{name}" holds no "forms" object', f'give the block "{name}" a "forms" object')
        for segment in forms:
            first = owners.setdefault(segment, name)
            if first != name:
                raise _fail(
                    path,
                    f"the segment {segment} is a form of the blocks {first} and {name}",
                    "give each segment the form of one block",
                )
    return owners


def read_blocks(path: pathlib.Path, releases: Iterable[str]) -> Blocks:
    """The blocks package at `path`; raises `PackageError` when its id is not
    `<author>/blocks/<release>`, its layers are not `["blocks"]`, its release is not each of
    `releases`, or a segment is a form of two blocks."""
    data = _load(path)
    return Blocks(_id(_header(data, path), path, releases), _forms(data, path))
