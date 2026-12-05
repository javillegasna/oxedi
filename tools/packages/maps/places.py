"""The one walk over the segment places of a map, and the one grouping of them."""

from collections.abc import Callable, Iterable, Iterator
from itertools import chain, filterfalse
from operator import attrgetter
from typing import TypeVar

from .model import LoopKind, LoopNode, TransactionMap
from .syntax import Located


K = TypeVar("K")
T = TypeVar("T")


def group_by(items: Iterable[T], key: Callable[[T], K]) -> dict[K, list[T]]:
    """The items of each key, the keys in the order they first appear."""
    found: dict[K, list[T]] = {}
    for item in items:
        found.setdefault(key(item), []).append(item)
    return found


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


def own_places(maps: Iterable[TransactionMap]) -> Iterator[Located]:
    """The places of every map, map after map, that are not the envelope's."""
    return filterfalse(attrgetter("envelope"), chain.from_iterable(map(places, maps)))
