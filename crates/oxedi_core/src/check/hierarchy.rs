//! Hierarchical levels: a loop whose trigger segment declares a hierarchy
//! carries its own id and the id of the level it sits under. Each level is
//! checked once, as it opens: its id must be its 1-based rank among the
//! levels of its scope (the nearest open loop that is not a level), and its
//! parent pointer must name the level the file's order nests it under, or be
//! absent on a top level.
//!
//! The work happens only when a level opens; a spec that declares no
//! hierarchy keeps an empty table and pays one failed lookup per opening.

use crate::diagnostic::{ParentFault, ParentLevel, Rule};
use crate::engine::Instance;
use crate::segment::Segment;
use crate::spec::{Hierarchy, LoopDef, LoopId, Spec};
use crate::value::parse_unsigned;

use super::control::parse_count;
use super::{Open, StructureChecker};

/// Per loop id, the hierarchy its trigger segment declares. Every copy of a
/// loop has its own id and the same trigger, so copies need no expansion.
/// Empty when the spec declares no hierarchy.
#[derive(Debug, Clone)]
pub(super) struct Levels(Vec<Option<Hierarchy>>);

impl Levels {
    pub(super) fn new(spec: &Spec) -> Levels {
        if spec.hierarchies().next().is_none() {
            return Levels(Vec::new());
        }
        let of_trigger = |def: &LoopDef| spec.hierarchy(&def.trigger.segment);
        Levels(spec.loops().iter().map(of_trigger).collect())
    }

    /// The hierarchy of loop `id`; `None` when it is not a level.
    pub(super) fn of(&self, id: LoopId) -> Option<Hierarchy> {
        self.0.get(id.index()).copied().flatten()
    }

    #[cfg(test)]
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

/// What an open instance means to the hierarchy check.
#[derive(Debug, Clone, Copy)]
pub(super) enum Rank {
    /// An instance that is not a level: the scope the levels under it count
    /// in. `levels` counts the levels opened by their own trigger in it.
    Scope { loop_id: LoopId, levels: usize },
    /// A level: its id read as a number (`None` when it opened implicitly, or
    /// its id is empty, absent or not a number), its trigger's 0-based index
    /// (`None` when implicit) and its 1-based ordinal in the stream.
    Level {
        loop_id: LoopId,
        id: Option<u64>,
        opened_at: Option<usize>,
        ordinal: usize,
    },
}

/// Where a level that opened by its own trigger stands in its scope.
struct Counted {
    /// The level's 1-based rank among the levels of its scope instance.
    rank: usize,
    /// The scope's loop.
    scope: LoopId,
    /// The index of the scope's trigger; `None` when it opened implicitly.
    scope_opened_at: Option<usize>,
}

/// Counts one more level in the scope of the instance about to open: the
/// nearest open instance that is not a level. Only levels lie above it, so
/// the walk is as deep as the spec's levels nest. `None` with no scope.
fn count_level(open: &mut [Open]) -> Option<Counted> {
    open.iter_mut().rev().find_map(|open| match &mut open.rank {
        Rank::Scope { loop_id, levels } => {
            *levels = levels.saturating_add(1);
            Some(Counted {
                rank: *levels,
                scope: *loop_id,
                scope_opened_at: open.opened_at,
            })
        }
        Rank::Level { .. } => None,
    })
}

/// How `pointer` disagrees with `enclosing`, the instance the new level opens
/// under, for a level of rank `rank`. `None` when it agrees, or when the
/// enclosing level has no id to compare with.
fn parent_fault(
    spec: &Spec,
    enclosing: Option<Rank>,
    pointer: &[u8],
    rank: usize,
) -> Option<ParentFault> {
    let (loop_id, id, opened_at, ordinal) = match enclosing {
        None | Some(Rank::Scope { .. }) => return Some(ParentFault::OnTopLevel),
        Some(Rank::Level {
            loop_id,
            id: Some(id),
            opened_at: Some(opened_at),
            ordinal,
        }) => (loop_id, id, opened_at, ordinal),
        // A level opened implicitly or whose id is not a number has nothing
        // to compare with: its opening or its own id check reports it.
        Some(Rank::Level { .. }) => return None,
    };
    if parse_unsigned(pointer) == Some(id) {
        return None;
    }
    let under = ParentLevel {
        loop_name: spec.loop_name(loop_id).to_string(),
        ordinal,
        opened_at,
    };
    Some(match parse_count(pointer) {
        Some(earlier) if (1..rank).contains(&earlier) => ParentFault::NotEnclosing { under },
        _ => ParentFault::NoEarlierLevel { under },
    })
}

impl StructureChecker<'_> {
    /// What `instance`, which opens now, is to the hierarchy check, after
    /// checking a level that opened by its own trigger: its id against its
    /// rank, and its parent pointer against the instance it opens under.
    /// Called before the instance is pushed. An implicit level is not counted
    /// and reads nothing; with no scope nothing is checked.
    pub(super) fn hierarchy_opened(
        &mut self,
        instance: Instance,
        implicit: bool,
        trigger: usize,
        segment: &Segment<'_>,
    ) -> Rank {
        let Some(hierarchy) = self.levels.of(instance.loop_id) else {
            return Rank::Scope {
                loop_id: instance.loop_id,
                levels: 0,
            };
        };
        if implicit {
            return Rank::Level {
                loop_id: instance.loop_id,
                id: None,
                opened_at: None,
                ordinal: instance.ordinal_in_stream,
            };
        }
        let mut joined = Vec::new();
        let written = segment.text(hierarchy.id, self.separator, &mut joined);
        let written = written.unwrap_or_default();
        if let Some(counted) = count_level(&mut self.open) {
            self.check_id(hierarchy, &counted, written, segment);
            self.check_parent(hierarchy, counted.rank, segment);
        }
        Rank::Level {
            loop_id: instance.loop_id,
            id: parse_unsigned(written),
            opened_at: Some(trigger),
            ordinal: instance.ordinal_in_stream,
        }
    }

    /// Reports an id that is not the level's rank. An empty or absent id is
    /// left to the element's usage.
    fn check_id(
        &mut self,
        hierarchy: Hierarchy,
        counted: &Counted,
        written: &[u8],
        segment: &Segment<'_>,
    ) {
        if written.is_empty() || parse_count(written) == Some(counted.rank) {
            return;
        }
        let rule = Rule::HierarchyIdOutOfSequence {
            segment_id: segment.id.to_vec(),
            element: hierarchy.id,
            expected: counted.rank,
            scope: self.spec.loop_name(counted.scope).to_string(),
            scope_opened_at: counted.scope_opened_at,
        };
        self.report(
            rule,
            Some(segment.index),
            Some(hierarchy.id),
            written.to_vec(),
        );
    }

    /// Reports a parent pointer that disagrees with the instance the level
    /// opens under. An empty or absent pointer is left to the element's
    /// usage.
    fn check_parent(&mut self, hierarchy: Hierarchy, rank: usize, segment: &Segment<'_>) {
        let mut joined = Vec::new();
        let pointer = segment.text(hierarchy.parent, self.separator, &mut joined);
        let Some(pointer) = pointer.filter(|pointer| !pointer.is_empty()) else {
            return;
        };
        let enclosing = self.open.last().map(|open| open.rank);
        let Some(fault) = parent_fault(self.spec, enclosing, pointer, rank) else {
            return;
        };
        let rule = Rule::HierarchyParentMismatch {
            segment_id: segment.id.to_vec(),
            element: hierarchy.parent,
            fault,
        };
        self.report(
            rule,
            Some(segment.index),
            Some(hierarchy.parent),
            pointer.to_vec(),
        );
    }
}
