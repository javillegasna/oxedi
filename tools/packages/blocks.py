"""The blocks package a transaction set is based on: only its id is read, from the package header,
and refused with the file when it is not a blocks package or not of the maps' release."""

import json
import pathlib
from collections.abc import Iterable

from .model import Json, PackageError, PackageId, layer_of

_GIVE = "give an oxedi blocks package, id oxedi/blocks/<release>"


def _fail(path: pathlib.Path, problem: str, remedy: str = _GIVE) -> PackageError:
    return PackageError(f"blocks {path}", problem, remedy)


def _header(path: pathlib.Path) -> dict[str, Json]:
    """The `package` header of the file at `path`."""
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise _fail(path, f"it cannot be read ({error.strerror})") from error
    except ValueError as error:
        raise _fail(path, f"it is not JSON ({error})") from error
    package = data.get("package") if isinstance(data, dict) else None
    if not isinstance(package, dict):
        raise _fail(path, 'it holds no "package" object')
    return package


def read_blocks(path: pathlib.Path, releases: Iterable[str]) -> PackageId:
    """The id of the blocks package at `path`; raises `PackageError` when its id is not
    `<author>/blocks/<release>`, its layers are not `["blocks"]` or its release is not each of
    `releases`."""
    header = _header(path)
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
