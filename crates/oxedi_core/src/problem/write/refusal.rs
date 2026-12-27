//! The text of why a spec cannot be written, and what to change about it.

use std::borrow::Cow;
use std::fmt;

use crate::problem::text::{Counted, render_names};
use crate::write::{LoopWriter, PlanError, Refusal};

use super::syntax::{Unkept, WhichWrites};
use super::wording::{Matches, Numbered, Source, WrittenBy, WrittenLoop};

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Refusal::RequiredLoopWithoutSource {
                loop_name,
                parent,
                trigger,
            } => write!(
                f,
                "loop {loop_name:?} (trigger {trigger}) is required in every {parent:?}, but no \
                 table is anchored on it and no column reads it"
            ),
            Refusal::RequiredOccurrenceWithoutSource {
                loop_name,
                occurrence,
                selector,
            } => write!(
                f,
                "occurrence {occurrence:?} ({selector}) is required in every loop \
                 {loop_name:?}, but no column writes it"
            ),
            Refusal::RequiredElementWithoutSource {
                table,
                loop_name,
                occurrence,
                place,
                name,
            } => write!(
                f,
                "required element {place} ({name}) of occurrence {occurrence:?} in loop \
                 {loop_name:?}{} has no column and no single code to write",
                WrittenBy(table.as_deref())
            ),
            Refusal::AmbiguousSource {
                table,
                column,
                loop_name,
                source,
                candidates,
            } => write!(
                f,
                "{} reads {source} in loop {loop_name:?}, which {}",
                Source(table, column.as_deref()),
                Matches(candidates)
            ),
            Refusal::PickNotContiguous {
                table,
                column,
                loop_name,
                occurrence,
                picks,
            } => write!(
                f,
                "table {table:?} column {column:?} picks occurrence {occurrence:?} of loop \
                 {loop_name:?} out of series (picks {}); the picks of one occurrence must run \
                 from 1 with none missing, or be a lone \"last\"",
                picks.join(", ")
            ),
            Refusal::WrittenByAnotherTable {
                table,
                column,
                loop_name,
                writer,
            } => write!(
                f,
                "table {table:?} column {column:?} reads loop {loop_name:?}, whose instances \
                 {writer} writes"
            ),
            Refusal::DuplicateSource {
                table,
                column,
                other,
                loop_name,
                occurrence,
                place,
            } => write!(
                f,
                "table {table:?} column {column:?} writes {place} of occurrence {occurrence:?} \
                 in loop {loop_name:?}, which column {other:?} already writes"
            ),
            Refusal::EnvelopeColumn {
                table,
                column,
                loop_name,
                occurrence,
            } => write!(
                f,
                "table {table:?} column {column:?} reads the envelope occurrence {occurrence:?} \
                 of loop {loop_name:?}, which the envelope and the writer's counts give"
            ),
            Refusal::EnvelopeWithoutOccurrence { loop_name, trigger } => write!(
                f,
                "the envelope loop {loop_name:?} declares no occurrence for its trigger {trigger}, \
                 so its header cannot be placed"
            ),
            Refusal::AnchoredByAnotherTable {
                table,
                loop_name,
                other,
            } => write!(
                f,
                "table {table:?} is anchored on loop {loop_name:?}, whose rows table {other:?} \
                 already gives; a loop takes its rows from one table"
            ),
            Refusal::SeveralAnchorLoops { table, loops } => write!(
                f,
                "table {table:?} is anchored on {} loops ({}); a written row opens one loop \
                 instance and nothing in the row says which",
                loops.len(),
                render_names(loops)
            ),
            Refusal::LoopUnderSeveralParents {
                table,
                column,
                loop_name,
                inside,
                parents,
            } => write!(
                f,
                "{}, which sits under several parents ({}); a declared table does not write \
                 a loop under several parents yet, the automatic tables of the spec do",
                WrittenLoop {
                    table,
                    column: column.as_deref(),
                    loop_name,
                    inside: inside.as_deref(),
                },
                render_names(parents)
            ),
            Refusal::RepeatWithoutInstances {
                table,
                loop_name,
                segment,
            } => write!(
                f,
                "table {table:?} writes one {:?} per row in loop {loop_name:?}, but no \
                 table is anchored on that loop and no column reads it, so the segments have no \
                 instance to go in",
                String::from_utf8_lossy(segment)
            ),
            Refusal::CodeOutsideList {
                table,
                column,
                loop_name,
                occurrence,
                place,
                value,
                codes,
            } => write!(
                f,
                "{} writes occurrence {occurrence:?} in loop {loop_name:?} with the fixed code \
                 {value:?} in {place}, which its code list ({}) does not allow",
                Source(table, column.as_deref()),
                render_names(codes)
            ),
            Refusal::SyntaxRuleWithoutSource {
                table,
                loop_name,
                occurrence,
                segment,
                kind,
                positions,
                without_source,
            } => {
                let unkept = Unkept {
                    segment,
                    kind: *kind,
                    positions,
                    without_source,
                };
                write!(
                    f,
                    "syntax rule {} of {} cannot hold in occurrence {occurrence:?} of loop \
                     {loop_name:?}, {}: {unkept}",
                    unkept.name(),
                    String::from_utf8_lossy(segment),
                    WhichWrites(table.as_deref())
                )
            }
        }
    }
}

impl Refusal {
    /// What to change in the spec so the refusal goes away, as an imperative
    /// clause.
    pub fn remedy(&self) -> Cow<'static, str> {
        let text = match self {
            Refusal::RequiredLoopWithoutSource { .. } => {
                "anchor a table on the loop or add a column that reads it, or make the loop \
                 situational in the guide"
            }
            Refusal::RequiredOccurrenceWithoutSource { .. } => {
                "add a column that writes the occurrence, or make it situational in the guide"
            }
            Refusal::RequiredElementWithoutSource { .. } => {
                "add a column that writes the element, give it a single code, or make it \
                 situational in the guide"
            }
            Refusal::AmbiguousSource { column: None, .. } => {
                "anchor the table on a segment that occurs once in the loop"
            }
            Refusal::AmbiguousSource {
                column: Some(_), ..
            } => {
                "name an occurrence the loop has with \"occurrence\", or give the column a \
                 \"where\" that matches exactly one"
            }
            Refusal::PickNotContiguous { .. } => {
                "renumber the picks of the occurrence's columns from 1 with none missing, or \
                 keep a lone \"last\""
            }
            Refusal::WrittenByAnotherTable { .. } => {
                "remove the column, or move it to the table that writes the loop, when a table does"
            }
            Refusal::DuplicateSource { .. } => "remove one of the two columns",
            Refusal::EnvelopeColumn { .. } => {
                "remove the column; the writer takes the envelope's values from the caller's \
                 envelope"
            }
            Refusal::EnvelopeWithoutOccurrence { .. } => {
                "declare the occurrence the loop's trigger opens on"
            }
            Refusal::AnchoredByAnotherTable { .. } => {
                "anchor one of the two tables on a segment of the loop, or remove one of them"
            }
            Refusal::SeveralAnchorLoops { .. } => "anchor the table on one loop",
            Refusal::LoopUnderSeveralParents { column: None, .. } => {
                "anchor the table on a loop that neither sits under several parents nor inside \
                 one that does, or write the automatic tables of the spec"
            }
            Refusal::LoopUnderSeveralParents {
                column: Some(_), ..
            } => {
                "anchor the table on a loop under which the column reads one copy, such as a \
                 parent in the loop's list that no other parent in it sits under; or remove the \
                 column; or write the automatic tables of the spec"
            }
            Refusal::RepeatWithoutInstances { .. } => {
                "anchor a table on the loop or add a column that reads it"
            }
            Refusal::CodeOutsideList { .. } => {
                "change the fixed code to one the list allows, or add it to the code list in \
                 the guide"
            }
            Refusal::SyntaxRuleWithoutSource {
                segment,
                kind,
                positions,
                without_source,
                ..
            } => {
                let unkept = Unkept {
                    segment,
                    kind: *kind,
                    positions,
                    without_source,
                };
                return Cow::Owned(unkept.remedy());
            }
        };
        Cow::Borrowed(text)
    }
}

impl fmt::Display for PlanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "spec {:?} cannot be written ({}){}",
            self.spec,
            Counted(self.refusals.len(), "reason", "reasons"),
            Numbered(&self.refusals)
        )
    }
}

/// What writes the instances of a loop: `the envelope` or `table "name"`.
impl fmt::Display for LoopWriter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoopWriter::Envelope => f.write_str("the envelope"),
            LoopWriter::Table(name) => write!(f, "table {name:?}"),
        }
    }
}
