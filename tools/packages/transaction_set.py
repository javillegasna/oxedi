"""The transaction-set package of a map: its loops, each with its parents, the segment it opens on
and its occurrences. A loop opens on its first used place, narrowed by the first element of that
place that lists codes when it lists exactly one; a place listing several cannot narrow it, which
matters when a sibling loop opens on the same segment. Siblings whose triggers one segment can
meet both are reported."""

from collections.abc import Sequence
from itertools import combinations

from .findings import Finding, FindingKind
from .loops import NamedPlace, WrittenLoop, loops
from .maps.model import SegmentPlace, TransactionMap, Usage
from .maps.refs import ref
from .model import (
    AUTHOR,
    LISTS_FORMAT,
    Header,
    Loop,
    Occurrence,
    PackageError,
    PackageId,
    TransactionSet,
    TransactionSetPackage,
    Trigger,
)

FORMAT = 1


def _occurrences(places: Sequence[NamedPlace]) -> tuple[Occurrence, ...]:
    return tuple(Occurrence(named.name, named.place.segment, named.pos) for named in places)


def _identity(place: SegmentPlace) -> tuple[int, tuple[str, ...]] | None:
    """The 1-based position and the codes of the first used element that lists codes, if any."""
    listed = ((e.position, e.codes) for e in place.elements if e.codes and e.usage is not Usage.NOT_USED)
    return next(listed, None)


def _opener(loop: WrittenLoop) -> SegmentPlace:
    if not loop.places:
        raise PackageError(
            f"loop {'/'.join(loop.path)}", "it holds no used segment to open on", "give the loop its first segment"
        )
    return loop.places[0].place


def _openers(written: Sequence[WrittenLoop]) -> dict[tuple[str, str], list[str]]:
    """The loops that open on each segment, by parent and segment."""
    by_segment: dict[tuple[str, str], list[str]] = {}
    for loop in written:
        for parent in loop.parents:
            by_segment.setdefault((parent, _opener(loop).segment), []).append(loop.node.xid)
    return by_segment


def _siblings(loop: WrittenLoop, openers: dict[tuple[str, str], list[str]]) -> list[str]:
    """The xids of the loops opening on the same segment under any parent of `loop`, itself included."""
    segment = _opener(loop).segment
    return list(dict.fromkeys(xid for parent in loop.parents for xid in openers[(parent, segment)]))


def _loop(loop: WrittenLoop, siblings: Sequence[str], findings: list[Finding]) -> Loop:
    opener = _opener(loop)
    occurrences = _occurrences(loop.places)
    identity = _identity(opener)
    if identity is None:
        return Loop(loop.node.xid, loop.parents, Trigger(opener.segment, ()), occurrences)
    position, codes = identity
    where = ((position, codes[0]),) if len(codes) == 1 else ()
    others = [xid for xid in siblings if xid != loop.node.xid]
    if len(codes) > 1 and others:
        findings.append(
            Finding(
                FindingKind.TRIGGER_ON_SEVERAL_CODES,
                loop.path,
                f"{ref(opener.segment, position)} lists {', '.join(codes)} and {', '.join(others)} "
                f"open on {opener.segment} under {', '.join(loop.parents)} too; written without a condition",
            )
        )
    return Loop(loop.node.xid, loop.parents, Trigger(opener.segment, where), occurrences)


def _excludes(first: Trigger, second: Trigger) -> bool:
    """Whether no segment meets both triggers: they ask different codes at one position."""
    asked = dict(second.where)
    return any(position in asked and asked[position] != code for position, code in first.where)


def _condition(trigger: Trigger) -> str:
    asked = [f"{ref(trigger.segment, position)} {code}" for position, code in trigger.where]
    return " and ".join(asked) or f"any {trigger.segment}"


def _overlapping(written: Sequence[Loop], several: frozenset[str]) -> list[tuple[Loop, Loop]]:
    """The pairs of siblings opening on one segment that one segment can open both of, each once
    however many parents they share. A loop whose trigger lists several codes is left out: its
    own finding names its siblings."""
    siblings: dict[tuple[str, str], list[Loop]] = {}
    for loop in written:
        if loop.name not in several:
            for parent in loop.parent:
                siblings.setdefault((parent, loop.trigger.segment), []).append(loop)
    pairs = (pair for group in siblings.values() for pair in combinations(group, 2))
    meeting = {(first.name, second.name): (first, second) for first, second in pairs if not _excludes(first.trigger, second.trigger)}
    return list(meeting.values())


def _lists_several(loop: WrittenLoop) -> bool:
    identity = _identity(_opener(loop))
    return identity is not None and len(identity[1]) > 1


def _overlap_findings(walked: Sequence[WrittenLoop], written: Sequence[Loop]) -> list[Finding]:
    several = frozenset(loop.node.xid for loop in walked if _lists_several(loop))
    paths = {loop.node.xid: loop.path for loop in walked}
    return [
        Finding(
            FindingKind.TRIGGERS_OVERLAP,
            paths[second.name],
            f"{first.name} opens on {_condition(first.trigger)} and {second.name} on {_condition(second.trigger)} "
            f"under {', '.join(parent for parent in second.parent if parent in first.parent)}; "
            f"one {second.trigger.segment} can open either",
        )
        for first, second in _overlapping(written, several)
    ]


def transaction_set(model: TransactionMap) -> tuple[TransactionSetPackage, tuple[Finding, ...]]:
    """The package of `model`; raises `PackageError` for a loop with no used segment to open on."""
    walked = loops(model)
    findings = list(walked.findings)
    openers = _openers(walked.loops)
    written = tuple(_loop(loop, _siblings(loop, openers), findings) for loop in walked.loops)
    header = Header(
        LISTS_FORMAT if any(len(loop.parent) > 1 for loop in written) else FORMAT,
        PackageId(AUTHOR, "transaction-set", model.release, model.transaction_set, None),
        ("transaction-set",),
        (PackageId(AUTHOR, "dictionary", model.release, None, None),),
    )
    package = TransactionSetPackage(header, TransactionSet(_occurrences(walked.transaction), written))
    return package, (*findings, *_overlap_findings(walked.loops, written))
