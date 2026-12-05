//! The error returned when a spec fails to load.

use super::balance_error::BalanceError;
use super::build::VersionError;
use super::build_loops::ControlError;
use super::hierarchy::HierarchyError;
use super::kit::KitError;
use super::occurrence_error::OccurrenceError;
use super::package::{HeaderError, PackageId, StackError};
use super::segments::ElementDefError;
use super::summary_error::SummaryDefError;
use super::syntax::SyntaxRuleError;
use super::table_error::TableDefError;
use crate::spec::{Selector, Trigger};

/// Why a spec could not be loaded. Each variant names where in the spec the fault is.
#[derive(Debug)]
pub enum SpecError {
    /// The text is not valid JSON.
    Json(serde_json::Error),
    /// Applying a patch produced an error.
    Patch {
        /// The error the patched spec (or the patch text) produced.
        source: Box<SpecError>,
    },
    /// A loop names a parent that does not exist.
    UnknownParent {
        /// The loop with the bad reference.
        loop_name: String,
        /// The missing parent.
        parent: String,
    },
    /// Following `parent` links never reaches a top-level loop.
    Cycle {
        /// The loops on the cycle in walk order, starting at the one that repeats.
        members: Vec<String>,
    },
    /// The `loops` map is empty.
    NoLoops {
        /// The spec's `name`.
        spec_name: String,
    },
    /// A segment id is the empty string.
    EmptySegmentId {
        /// The loop holding it; `None` for a key of the `segments` section.
        loop_name: Option<String>,
        /// Where it sits, as written: `trigger.segment`,
        /// `occurrences.<name>.segment`, `end`, or `segments.""` for the section.
        key: String,
    },
    /// A list a loop writes is empty or holds a value twice.
    BadList {
        /// The loop.
        loop_name: String,
        /// Where the list sits, as written: `trigger.where.<position>` or `parent`.
        key: String,
        /// What is wrong with the list.
        problem: ListProblem,
    },
    /// A loop's `end` is the segment that opens it.
    EndIsTrigger {
        /// The loop.
        loop_name: String,
        /// The segment id both keys name.
        segment: String,
    },
    /// A value the spec's model does not read, anywhere in the spec (the first
    /// in key order is reported): a key it does not take, a missing key, a value
    /// of the wrong JSON type or `null` where a value belongs, a word outside its
    /// vocabulary (a usage, a sign), an element type, a key that is not a
    /// position, a summary that holds no operation or more than one.
    Format {
        /// Where the value sits, from the root: keys joined by `.`, a key holding
        /// `.`, `/`, `#` or whitespace quoted (e.g. `loops.2100.occurrences.clp.usage`);
        /// `.` for the root.
        path: String,
        /// What the model refused, with the offending value.
        source: serde_json::Error,
    },
    /// An element definition is invalid.
    BadElementDef {
        /// The segment id as written.
        segment: String,
        /// The element's key as written; a component is `<element>.composite.<component>`.
        position: String,
        /// What is wrong with it.
        reason: ElementDefError,
    },
    /// A syntax rule of a segment is invalid.
    BadSyntaxRule {
        /// The segment id as written.
        segment: String,
        /// The rule as written.
        rule: String,
        /// What is wrong with it.
        reason: SyntaxRuleError,
    },
    /// A segment's hierarchy is invalid.
    BadHierarchy {
        /// The segment id as written.
        segment: String,
        /// What is wrong with it.
        reason: HierarchyError,
    },
    /// A table definition is invalid.
    BadTable {
        /// The table name as written.
        table: String,
        /// The column name as written, when the fault is inside a column.
        column: Option<String>,
        /// What is wrong with it.
        reason: TableDefError,
    },
    /// A package header is invalid.
    BadHeader {
        /// What is wrong with it.
        reason: HeaderError,
    },
    /// A kit manifest is invalid.
    BadKit {
        /// What is wrong with it.
        reason: KitError,
    },
    /// The cumulative value after a package does not read as the model.
    Package {
        /// The package whose spec made the value unreadable, boxed to keep the error small.
        id: Box<PackageId>,
        /// Why the value does not read.
        source: Box<SpecError>,
    },
    /// A stack of packages is invalid.
    Stack {
        /// What is wrong with it.
        reason: Box<StackError>,
    },
    /// The spec's `version` is invalid.
    BadVersion {
        /// What is wrong with it.
        reason: VersionError,
    },
    /// A loop's `control` is invalid.
    BadControl {
        /// The loop.
        loop_name: String,
        /// What is wrong with it.
        reason: ControlError,
    },
    /// An occurrence of a loop is invalid.
    BadOccurrence {
        /// The loop.
        loop_name: String,
        /// The occurrence name as written.
        occurrence: String,
        /// What is wrong with it.
        reason: Box<OccurrenceError>,
    },
    /// A balancing rule is invalid.
    BadBalance {
        /// The rule name as written.
        rule: String,
        /// What is wrong with it.
        reason: Box<BalanceError>,
    },
    /// A loop declares occurrences, and none of them is the one its trigger
    /// opens on.
    UnmatchedTrigger {
        /// The loop.
        loop_name: String,
        /// The trigger, e.g. `"N1" where {1: "PR"}`.
        trigger: Selector,
        /// Whether some occurrence holds the trigger's segment, with a
        /// qualifier the trigger's conditions do not select.
        segment_held: bool,
    },
    /// The qualifier of the occurrence a loop's trigger opens on accepts a
    /// code the trigger's conditions do not select: a segment with that code
    /// would match the occurrence without opening the loop.
    TriggerQualifierWider {
        /// The loop.
        loop_name: String,
        /// The trigger's occurrence.
        occurrence: String,
        /// The trigger, e.g. `"N1" where {1: "PR"}`. Boxed so the error stays
        /// small to return.
        trigger: Box<Selector>,
        /// The first code the trigger does not select.
        code: String,
    },
    /// The qualifier of the occurrence a loop's trigger opens on leaves out a
    /// code the trigger selects: a segment with that code would open the loop
    /// and match none of its occurrences.
    TriggerQualifierNarrower {
        /// The loop.
        loop_name: String,
        /// The trigger's occurrence.
        occurrence: String,
        /// The trigger, e.g. `"NM1" where {1: ["DN", "P3"]}`. Boxed so the
        /// error stays small to return.
        trigger: Box<Selector>,
        /// The first code the qualifier does not accept.
        code: String,
    },
    /// Another occurrence of a loop has a position at or before the
    /// occurrence its trigger opens on, which must come first.
    TriggerNotFirst {
        /// The loop.
        loop_name: String,
        /// The trigger's occurrence.
        occurrence: String,
        /// Its position.
        pos: usize,
        /// The occurrence placed at or before it.
        other: String,
        /// That occurrence's position.
        other_pos: usize,
    },
    /// Copying each loop under each copy of each of its parents would take
    /// the compiled spec past `limit` loops.
    TooManyCopies {
        /// The first loop, each counted after its parents, whose copies take
        /// the total past the limit.
        loop_name: String,
        /// The most loops a compiled spec holds.
        limit: usize,
    },
    /// Copying each loop under each copy of each of its parents would take
    /// the compiled spec past `limit` in weight: a copy weighs one, plus one
    /// for each occurrence, element entry and code its trigger and
    /// occurrences list.
    CopiesTooLarge {
        /// The first loop, each counted after its parents, whose copies take
        /// the weight past the limit.
        loop_name: String,
        /// The most a compiled spec's loops weigh.
        limit: usize,
    },
    /// A loop's `under` sets a usage or maximum the loop's parents cannot
    /// take.
    BadUnder {
        /// The loop.
        loop_name: String,
        /// What is wrong with it.
        problem: UnderProblem,
    },
    /// A loop's `max` is 0.
    ZeroLoopMax {
        /// The loop.
        loop_name: String,
    },
    /// Two loops with the same parent have identical triggers.
    AmbiguousTrigger {
        /// First loop, in spec order.
        first: String,
        /// Second loop, in spec order.
        second: String,
        /// Their common parent; `None` for top-level loops.
        parent: Option<String>,
        /// The shared trigger, boxed to keep the error small.
        trigger: Box<Trigger>,
    },
    /// Two loops with the same parent trigger on the same segment id and, at
    /// a position both test, select code sets that share a code but differ:
    /// a segment with that code would open either.
    OverlappingCodes {
        /// Their common parent; `None` for top-level loops.
        parent: Option<String>,
        /// First loop, in spec order.
        a: String,
        /// Second loop, in spec order.
        b: String,
        /// The trigger segment id both open on, boxed with `code` to keep the
        /// error small.
        segment: Box<str>,
        /// 1-based position of the element whose code sets overlap.
        element: usize,
        /// The first code, by bytes, both select there.
        code: Box<str>,
    },
    /// Two loops with the same parent trigger on the same segment id, no
    /// position tested by both requires different values, and neither set of
    /// conditions contains the other: one segment can satisfy both and
    /// neither trigger is more specific.
    OverlappingTriggers {
        /// Their common parent; `None` for top-level loops.
        parent: Option<String>,
        /// First loop, in spec order.
        a: String,
        /// Second loop, in spec order.
        b: String,
        /// The first loop's trigger, boxed to keep the error small.
        trigger_a: Box<Trigger>,
        /// The second loop's trigger.
        trigger_b: Box<Trigger>,
    },
    /// A summary is invalid.
    BadSummary {
        /// The summary name as written.
        summary: String,
        /// What is wrong with it.
        reason: Box<SummaryDefError>,
    },
    /// `default_table` names a table the spec does not define.
    UnknownDefaultTable {
        /// The table as written.
        table: String,
        /// The tables the spec defines, in name order.
        known: Vec<String>,
    },
}

/// What is wrong with a list a spec writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListProblem {
    /// The list holds nothing.
    Empty,
    /// The list holds `value` more than once.
    Repeated {
        /// The value written twice.
        value: String,
    },
}

/// What is wrong with a loop's `under`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnderProblem {
    /// A key that is not one of the loop's parents.
    NotAParent {
        /// The key as written.
        key: String,
        /// The loop's parents, as its `parent` lists them.
        parents: Vec<String>,
    },
    /// `under` on a loop with one parent or none.
    OneParent {
        /// The loop's parent; `None` for a top loop.
        parent: Option<String>,
    },
    /// A `max` of 0 under one parent.
    ZeroMax {
        /// The parent.
        parent: String,
    },
}

impl std::error::Error for SpecError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // Every variant that holds an inner error prints it in full, so the
        // chain stops here instead of printing it a second time.
        match self {
            SpecError::Json(_)
            | SpecError::Patch { .. }
            | SpecError::UnknownParent { .. }
            | SpecError::Cycle { .. }
            | SpecError::NoLoops { .. }
            | SpecError::EmptySegmentId { .. }
            | SpecError::BadList { .. }
            | SpecError::EndIsTrigger { .. }
            | SpecError::Format { .. }
            | SpecError::BadElementDef { .. }
            | SpecError::BadSyntaxRule { .. }
            | SpecError::BadHierarchy { .. }
            | SpecError::BadTable { .. }
            | SpecError::BadHeader { .. }
            | SpecError::BadKit { .. }
            | SpecError::Package { .. }
            | SpecError::Stack { .. }
            | SpecError::BadVersion { .. }
            | SpecError::BadControl { .. }
            | SpecError::BadOccurrence { .. }
            | SpecError::BadBalance { .. }
            | SpecError::UnmatchedTrigger { .. }
            | SpecError::TriggerQualifierWider { .. }
            | SpecError::TriggerQualifierNarrower { .. }
            | SpecError::TriggerNotFirst { .. }
            | SpecError::TooManyCopies { .. }
            | SpecError::CopiesTooLarge { .. }
            | SpecError::BadUnder { .. }
            | SpecError::ZeroLoopMax { .. }
            | SpecError::AmbiguousTrigger { .. }
            | SpecError::OverlappingCodes { .. }
            | SpecError::OverlappingTriggers { .. }
            | SpecError::BadSummary { .. }
            | SpecError::UnknownDefaultTable { .. } => None,
        }
    }
}
