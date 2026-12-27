"""The findings a generator reports about what a map states and a package could not carry over
as stated."""

from dataclasses import dataclass
from enum import Enum


class FindingKind(Enum):
    DROPPED_RULE = "dropped syntax rule"
    UNSTATED_RULE = "syntax rule not stated at every place"
    CONFLICTING_DATA_ELEMENTS = "conflicting data elements"
    CONFLICTING_NAMES = "conflicting names"
    CONFLICTING_REPETITIONS = "conflicting repetitions"
    COMPOSITE_WITHOUT_COMPONENTS = "composite without components"
    SEGMENT_WITHOUT_ELEMENTS = "segment without elements"
    LOOP_UNDER_TWO_PARENTS = "loop under two parents"
    TRIGGERS_OVERLAP = "triggers one segment meets both"
    UNKNOWN_CODE_SET = "unknown code set"
    NARROWS_AN_UNDEFINED_ELEMENT = "narrows an undefined element"
    QUALIFIER_OVERLAPS = "qualifier overlaps"
    CODES_ON_A_NUMBER = "codes on a number"
    HIERARCHY_AT_SEVERAL_POSITIONS = "hierarchical number at several positions"


@dataclass(frozen=True, slots=True)
class Finding:
    """What a generator did not carry over as the maps state it. `where` is the segment, then the
    element or rule, for a dictionary finding, and the map path of the loop for a loop's."""

    kind: FindingKind
    where: tuple[str, ...]
    detail: str
