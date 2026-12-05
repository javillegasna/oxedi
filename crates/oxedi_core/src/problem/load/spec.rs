//! The text of a spec that did not load: the error that wraps every other.

use std::fmt;

use super::text::{Under, write_ambiguous, write_cycle, write_under};
use crate::spec::Selector;
use crate::spec_load::{ListProblem, SpecError};

impl fmt::Display for SpecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SpecError::Json(e) => write!(f, "invalid spec JSON: {e}"),
            SpecError::Patch { source } => write!(f, "applying patch: {source}"),
            SpecError::UnknownParent { loop_name, parent } => {
                write!(f, "loop {loop_name:?} names unknown parent {parent:?}")
            }
            SpecError::Cycle { members } => write_cycle(f, members),
            SpecError::NoLoops { spec_name } => {
                write!(f, "spec {spec_name:?} declares no loops")
            }
            SpecError::EmptySegmentId {
                loop_name: Some(loop_name),
                key,
            } => write!(f, "loop {loop_name:?} has an empty segment id at {key}"),
            SpecError::EmptySegmentId {
                loop_name: None,
                key,
            } => write!(f, "the spec has an empty segment id at {key}"),
            SpecError::BadList {
                loop_name,
                key,
                problem: ListProblem::Empty,
            } => write!(
                f,
                "loop {loop_name:?} has an empty list at {key}: write one {} as a text, or two \
                 or more as a list",
                listed(key)
            ),
            SpecError::BadList {
                loop_name,
                key,
                problem: ListProblem::Repeated { value },
            } => write!(
                f,
                "loop {loop_name:?} lists {value:?} twice at {key}: write each {} once",
                listed(key)
            ),
            SpecError::EndIsTrigger { loop_name, segment } => write!(
                f,
                "loop {loop_name:?} has \"end\" {segment:?}, the same segment as its \
                 \"trigger\": the loop would close on the segment that opens it"
            ),
            SpecError::Format { path, source } => write!(f, "spec: at {path}: {source}"),
            SpecError::BadElementDef {
                segment,
                position,
                reason,
            } => write!(f, "segment {segment:?} element {position:?}: {reason}"),
            SpecError::BadSyntaxRule {
                segment,
                rule,
                reason,
            } => write!(f, "segment {segment:?} syntax rule {rule:?}: {reason}"),
            SpecError::BadHierarchy { segment, reason } => {
                write!(f, "segment {segment:?} hierarchy: {reason}")
            }
            SpecError::BadTable {
                table,
                column: None,
                reason,
            } => write!(f, "table {table:?}: {reason}"),
            SpecError::BadTable {
                table,
                column: Some(column),
                reason,
            } => write!(f, "table {table:?} column {column:?}: {reason}"),
            SpecError::BadHeader { reason } => {
                write!(f, "the package header is invalid: {reason}")
            }
            SpecError::BadKit { reason } => write!(f, "the kit is invalid: {reason}"),
            SpecError::Package { id, source } => write!(f, "package \"{id}\": {source}"),
            SpecError::Stack { reason } => write!(f, "{reason}"),
            SpecError::BadVersion { reason } => {
                write!(f, "the spec's \"version\" is invalid: {reason}")
            }
            SpecError::BadControl { loop_name, reason } => {
                write!(f, "loop {loop_name:?} has an invalid \"control\": {reason}")
            }
            SpecError::BadOccurrence {
                loop_name,
                occurrence,
                reason,
            } => write!(f, "loop {loop_name:?} occurrence {occurrence:?}: {reason}"),
            SpecError::BadBalance { rule, reason } => {
                write!(f, "balancing rule {rule:?}: {reason}")
            }
            SpecError::UnmatchedTrigger {
                loop_name,
                trigger,
                segment_held: true,
            } => write!(
                f,
                "loop {loop_name:?} opens on {trigger}, but none of its occurrences holds that \
                 segment with a qualifier the trigger's conditions select"
            ),
            SpecError::UnmatchedTrigger {
                loop_name,
                trigger,
                segment_held: false,
            } => write!(
                f,
                "loop {loop_name:?} opens on {trigger}, but none of its occurrences holds that \
                 segment: declare the occurrence the loop opens on"
            ),
            SpecError::TriggerQualifierWider {
                loop_name,
                occurrence,
                trigger,
                code,
            } => write!(
                f,
                "loop {loop_name:?} opens on {trigger}, and its occurrence {occurrence:?} also \
                 accepts code {code:?}: a segment with that code would match the occurrence \
                 without opening the loop"
            ),
            SpecError::TriggerQualifierNarrower {
                loop_name,
                occurrence,
                trigger,
                code,
            } => write!(
                f,
                "loop {loop_name:?} opens on {trigger}, but its occurrence {occurrence:?} does \
                 not accept code {code:?}: a segment with that code would open the loop and \
                 match none of its occurrences; add the code to the occurrence's qualifier"
            ),
            SpecError::TriggerNotFirst {
                loop_name,
                occurrence,
                pos,
                other,
                other_pos,
            } => write!(
                f,
                "loop {loop_name:?}: occurrence {other:?} has \"pos\" {other_pos}, at or before \
                 {pos} of {occurrence:?}, the occurrence the loop opens on, which must come first"
            ),
            SpecError::TooManyCopies { loop_name, limit } => write!(
                f,
                "loop {loop_name:?} would take the spec past {limit} loops, counting one copy of \
                 each loop under each copy of each parent: give it, or the loops above it, fewer \
                 parents"
            ),
            SpecError::CopiesTooLarge { loop_name, limit } => write!(
                f,
                "loop {loop_name:?} would take the spec past a weight of {limit}, counting each \
                 copy of a loop under each copy of each parent as one, plus one for each \
                 occurrence, element entry and code its trigger and occurrences list: give it, \
                 or the loops above it, fewer parents, or the copied loops fewer occurrences, \
                 entries and codes"
            ),
            SpecError::BadUnder { loop_name, problem } => write_under(f, loop_name, problem),
            SpecError::ZeroLoopMax { loop_name } => write!(
                f,
                "loop {loop_name:?} has \"max\" 0; a loop that may appear appears at least once"
            ),
            SpecError::AmbiguousTrigger {
                first,
                second,
                parent,
                trigger,
            } => write_ambiguous(f, [first, second], parent.as_deref(), trigger),
            SpecError::OverlappingCodes {
                parent,
                a,
                b,
                segment,
                element,
                code,
            } => write!(
                f,
                "loops {a:?} and {b:?} under {} both open on {segment:?} where element \
                 {element} is {code:?}: a code opens one sibling only, so give each code to one \
                 of them",
                Under(parent.as_deref())
            ),
            SpecError::OverlappingTriggers {
                parent,
                a,
                b,
                trigger_a,
                trigger_b,
            } => write!(
                f,
                "loops {a:?} and {b:?} under {} can open on the same segment: {a:?} on \
                 {}, {b:?} on {}, no position they both test requires \
                 different values, and neither trigger is more specific than the other",
                Under(parent.as_deref()),
                Selector::trigger(trigger_a),
                Selector::trigger(trigger_b),
            ),
            SpecError::BadSummary { summary, reason } => write!(f, "summary {summary:?}: {reason}"),
            SpecError::UnknownDefaultTable { table, known } => write!(
                f,
                "default_table names the table {table:?}, which the spec does not define; \
                 its tables are: {}",
                known.join(", ")
            ),
        }
    }
}

/// What a loop's list at `key` holds: the loops of its `parent`, or the codes
/// of a trigger's `where` position.
fn listed(key: &str) -> &'static str {
    if key == "parent" { "parent" } else { "code" }
}
