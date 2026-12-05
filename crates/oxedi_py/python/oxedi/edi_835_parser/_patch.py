"""The compat spec: the built-in stack with the edi-835-parser patch package on top."""

from __future__ import annotations

import functools
import importlib.resources

from .. import Spec

PACKAGE: str = (
    importlib.resources.files(__package__)
    .joinpath("edi_835_parser.json")
    .read_text(encoding="utf-8")
)
"""The edi-835-parser patch package over the shipped stack."""


@functools.cache
def spec() -> Spec:
    """The shipped stack with the edi-835-parser tables in place of the native ones."""
    return Spec.from_packages(PACKAGE, Spec.builtin_packages())


# The compat tables, which every loop level splits per transaction; the
# automatic `edges` table every spec lists is not one of them. The literal
# mirrors the core's `EDGES_TABLE`, which the Python API does not expose.
TABLES = [name for name in spec().tables() if name != "edges"]
