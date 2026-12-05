"""The guide package of a map: how often each loop and occurrence of the transaction set may be
present and whether it must be. It names the loops and occurrences through the same walk as the
transaction-set package, so both packages name them alike."""

from collections.abc import Sequence

from .findings import Finding
from .loops import NamedPlace, WrittenLoop, loops
from .maps.model import TransactionMap, Usage
from .model import (
    AUTHOR,
    Guide,
    GuideLoop,
    GuideOccurrence,
    GuidePackage,
    GuideUsage,
    Header,
    PackageId,
)

FORMAT = 2
# The walk keeps only the loops and places a map uses, so every usage it gives is one of these.
_USAGES = {Usage.REQUIRED: GuideUsage.REQUIRED, Usage.SITUATIONAL: GuideUsage.SITUATIONAL}


def _occurrence(named: NamedPlace) -> GuideOccurrence:
    return GuideOccurrence(named.name, _USAGES[named.place.usage], named.place.max_use)


def _occurrences(places: Sequence[NamedPlace]) -> tuple[GuideOccurrence, ...]:
    return tuple(_occurrence(named) for named in places)


def _loop(loop: WrittenLoop) -> GuideLoop:
    return GuideLoop(loop.node.xid, _USAGES[loop.node.usage], loop.node.repeat, _occurrences(loop.places))


def _header(model: TransactionMap) -> Header:
    """The guide's id is the part of the map's version after its release (`X221A1`)."""
    guide = model.guide[len(model.release) :]
    return Header(
        FORMAT,
        PackageId(AUTHOR, "guide", model.release, model.transaction_set, guide),
        ("guide",),
        (PackageId(AUTHOR, "transaction-set", model.release, model.transaction_set, None),),
    )


def guide(model: TransactionMap) -> tuple[GuidePackage, tuple[Finding, ...]]:
    """The guide of `model`."""
    walked = loops(model)
    spec = Guide(_occurrences(walked.transaction), tuple(_loop(loop) for loop in walked.loops))
    return GuidePackage(_header(model), spec), ()
