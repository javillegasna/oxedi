"""The one walk over the segment places of a map, and the one spelling of an element reference."""

from collections.abc import Iterator

from .model import LoopKind, LoopNode, TransactionMap
from .syntax import Located


def pos(position: int) -> str:
    """A 1-based element or component position as a map spells it: two digits."""
    return f"{position:02d}"


def ref(segment: str, *path: int) -> str:
    """The reference of an element or component: `N102`, and `SV107-01` for a component. The
    path is the element's position, then its component's."""
    return segment + "-".join(pos(position) for position in path)


def _walk(loop: LoopNode, file: str, trail: tuple[str, ...]) -> Iterator[Located]:
    here = (*trail, loop.xid)
    explicit = loop.kind is LoopKind.EXPLICIT
    yield from (Located(file, here, place, explicit) for place in loop.segments)
    for child in loop.loops:
        yield from _walk(child, file, here)


def places(model: TransactionMap) -> Iterator[Located]:
    """Every segment place of the map in map order, with its map file and the xids of its loops.
    A place of an explicit loop (ISA, GS, ST and their trailers) is marked `envelope`."""
    return _walk(model.root, model.source, ())
