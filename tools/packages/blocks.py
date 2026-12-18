"""The blocks package a transaction set is based on: only its id is read, from the package header,
and refused with the file when it is not a blocks package or not of the maps' release."""

import json
import pathlib
from collections.abc import Iterable

from .model import PackageError, PackageId, layer_of

_GIVE = "give an oxedi blocks package, id oxedi/blocks/<release>"


def _fail(path: pathlib.Path, problem: str, remedy: str = _GIVE) -> PackageError:
    return PackageError(f"blocks {path}", problem, remedy)


def _identifier(path: pathlib.Path) -> str:
    """The `package.id` of the file at `path`."""
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise _fail(path, f"it cannot be read ({error.strerror})") from error
    except ValueError as error:
        raise _fail(path, f"it is not JSON ({error})") from error
    package = data.get("package") if isinstance(data, dict) else None
    identifier = package.get("id") if isinstance(package, dict) else None
    if not isinstance(identifier, str):
        raise _fail(path, 'it holds no "package/id" text')
    return identifier


def read_blocks(path: pathlib.Path, releases: Iterable[str]) -> PackageId:
    """The id of the blocks package at `path`; raises `PackageError` when its layer is not
    `blocks` or its release is not each of `releases`."""
    identifier = _identifier(path)
    parts = identifier.split("/")
    if len(parts) != 3 or parts[1] != "blocks":
        raise _fail(path, f'its id "{identifier}" is of layer "{layer_of(identifier)}", not "blocks"')
    author, _, release = parts
    for wanted in releases:
        if release != wanted:
            raise _fail(
                path,
                f'its id "{identifier}" is release {release} and the map is release {wanted}',
                "give the blocks package of the map's release",
            )
    return PackageId(author, "blocks", release, None, None)
