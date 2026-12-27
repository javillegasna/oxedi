"""The transaction-set package of a map: its loops, each with its parents, the segment it opens on
and its occurrences. A loop opens on its first used place, narrowed by the first element of that
place that lists codes: by its code when it lists one; by the list when it lists several, a
sibling opens on the same segment under one of its parents and none lists a code of it at that
position; else by nothing. A trigger only tells siblings apart: with no sibling, the guide's codes
on the element report a wrong code while the loop still opens and the structure holds, where a
list would leave that segment opening nothing. A list a sibling's code overlaps is refused by the
core. Siblings whose triggers one segment can meet both are reported."""

from collections.abc import Iterator, Mapping, Sequence
from itertools import combinations

from .blocks import Blocks
from .findings import Finding, FindingKind
from .loops import NamedPlace, WrittenLoop, loops
from .maps.model import SegmentPlace, TransactionMap, Usage
from .maps.refs import ref
from .model import (
    AUTHOR,
    BLOCKS_FORMAT,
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
# The loops that open on each segment, by parent and segment.
_Groups = Mapping[tuple[str, str], Sequence[WrittenLoop]]


def _occurrences(places: Sequence[NamedPlace], forms: Mapping[str, str]) -> tuple[Occurrence, ...]:
    """The places as occurrences, each marked with the block its segment is a form of, if any."""
    return tuple(Occurrence(named.name, named.place.segment, named.pos, forms.get(named.place.segment)) for named in places)


def _opener(loop: WrittenLoop) -> SegmentPlace:
    if not loop.places:
        raise PackageError(
            f"loop {'/'.join(loop.path)}", "it holds no used segment to open on", "give the loop its first segment"
        )
    return loop.places[0].place


def _asked(loop: WrittenLoop) -> tuple[int, tuple[str, ...]] | None:
    """The 1-based position and the sorted codes of the first used element of the loop's opener
    that lists codes, if any."""
    listed = (
        (e.position, tuple(sorted(set(e.codes)))) for e in _opener(loop).elements if e.codes and e.usage is not Usage.NOT_USED
    )
    return next(listed, None)


def _groups(written: Sequence[WrittenLoop]) -> _Groups:
    """The loops that open on each segment, by each parent and segment."""
    groups: dict[tuple[str, str], list[WrittenLoop]] = {}
    for loop in written:
        for parent in loop.parents:
            groups.setdefault((parent, _opener(loop).segment), []).append(loop)
    return groups


def _siblings(loop: WrittenLoop, groups: _Groups) -> Iterator[WrittenLoop]:
    """The other loops opening on the same segment under any parent of `loop`."""
    segment = _opener(loop).segment
    return (other for parent in loop.parents for other in groups[(parent, segment)] if other is not loop)


def _codes_at(loop: WrittenLoop, position: int) -> tuple[str, ...]:
    asked = _asked(loop)
    return asked[1] if asked is not None and asked[0] == position else ()


def _tells_apart(loop: WrittenLoop, position: int, codes: Sequence[str], groups: _Groups) -> bool:
    """Whether a list of `codes` at `position` sets `loop` apart from siblings, none of which
    lists one of them there."""
    others = list(_siblings(loop, groups))
    taken = {code for other in others for code in _codes_at(other, position)}
    return bool(others) and taken.isdisjoint(codes)


def _trigger(loop: WrittenLoop, groups: _Groups) -> Trigger:
    """The loop's opener narrowed by what it asks: a code, or a list that tells it apart from
    its siblings."""
    segment = _opener(loop).segment
    asked = _asked(loop)
    if asked is None or (len(asked[1]) > 1 and not _tells_apart(loop, *asked, groups)):
        return Trigger(segment, ())
    return Trigger(segment, (asked,))


def _loop(loop: WrittenLoop, groups: _Groups, forms: Mapping[str, str]) -> Loop:
    return Loop(loop.node.xid, loop.parents, _trigger(loop, groups), _occurrences(loop.places, forms))


def _excludes(first: Trigger, second: Trigger) -> bool:
    """Whether no segment meets both triggers: they ask disjoint codes at one position."""
    asked = dict(second.where)
    return any(position in asked and set(asked[position]).isdisjoint(codes) for position, codes in first.where)


def _condition(trigger: Trigger) -> str:
    asked = [f"{ref(trigger.segment, position)} {' or '.join(codes)}" for position, codes in trigger.where]
    return " and ".join(asked) or f"any {trigger.segment}"


def _overlapping(written: Sequence[Loop]) -> list[tuple[Loop, Loop]]:
    """The pairs of siblings opening on one segment that one segment can open both of, each once
    however many parents they share."""
    siblings: dict[tuple[str, str], list[Loop]] = {}
    for loop in written:
        for parent in loop.parent:
            siblings.setdefault((parent, loop.trigger.segment), []).append(loop)
    pairs = (pair for group in siblings.values() for pair in combinations(group, 2))
    meeting = {(first.name, second.name): (first, second) for first, second in pairs if not _excludes(first.trigger, second.trigger)}
    return list(meeting.values())


def _unconditioned(walked: Sequence[WrittenLoop], written: Sequence[Loop]) -> dict[str, str]:
    """For each loop that lists several codes and is written without a condition, what it lists."""
    lists = {}
    for source, loop in zip(walked, written):
        asked = _asked(source)
        if asked is not None and len(asked[1]) > 1 and not loop.trigger.where:
            lists[loop.name] = f"{ref(loop.trigger.segment, asked[0])} lists {', '.join(asked[1])}"
    return lists


def _overlap(first: Loop, second: Loop, unconditioned: Mapping[str, str]) -> str:
    """Why one segment can open both siblings; a list written without a condition says what it lists."""
    shared = ", ".join(parent for parent in second.parent if parent in first.parent)
    said = (
        f"{first.name} opens on {_condition(first.trigger)} and {second.name} on {_condition(second.trigger)} "
        f"under {shared}; one {second.trigger.segment} can open either"
    )
    why = [f"{unconditioned[loop.name]} in {loop.name}, so it is written without a condition" for loop in (first, second) if loop.name in unconditioned]
    return "; ".join([said, *why])


def _overlap_findings(walked: Sequence[WrittenLoop], written: Sequence[Loop]) -> list[Finding]:
    paths = {loop.node.xid: loop.path for loop in walked}
    unconditioned = _unconditioned(walked, written)
    return [
        Finding(FindingKind.TRIGGERS_OVERLAP, paths[second.name], _overlap(first, second, unconditioned))
        for first, second in _overlapping(written)
    ]


def _needs_lists(loop: Loop) -> bool:
    """Whether the loop is written with a parent list or a code list, which the core reads from
    format 5 on."""
    return len(loop.parent) > 1 or any(len(codes) > 1 for _, codes in loop.trigger.where)


def transaction_set(
    model: TransactionMap, blocks: Blocks | None = None, dictionary_author: str = AUTHOR
) -> tuple[TransactionSetPackage, tuple[Finding, ...]]:
    """The package of `model`, based on `blocks` when given and on the dictionary
    `dictionary_author` gives for the release otherwise, each occurrence marked with the block its segment is a form of; raises
    `PackageError` for a loop with no used segment to open on."""
    walked = loops(model)
    groups = _groups(walked.loops)
    forms = {} if blocks is None else blocks.forms
    written = tuple(_loop(loop, groups, forms) for loop in walked.loops)
    format_ = LISTS_FORMAT if any(_needs_lists(loop) for loop in written) else FORMAT
    base = PackageId(dictionary_author, "dictionary", model.release, None, None) if blocks is None else blocks.id
    header = Header(
        format_ if blocks is None else max(format_, BLOCKS_FORMAT),
        PackageId(AUTHOR, "transaction-set", model.release, model.transaction_set, None),
        ("transaction-set",),
        (base,),
    )
    package = TransactionSetPackage(header, TransactionSet(_occurrences(walked.transaction, forms), written))
    return package, (*walked.findings, *_overlap_findings(walked.loops, written))
