//! Why a spec cannot be written: the refusals a write plan raises.

use crate::message::ElementRef;
use crate::spec::{Selector, SyntaxKind};

/// What writes the instances of a loop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoopWriter {
    /// The caller's envelope.
    Envelope,
    /// A table, by name.
    Table(String),
}

/// One reason a spec's tables cannot be turned back into a file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// A loop that every instance of its written parent requires has no
    /// table and no column that would give it instances.
    RequiredLoopWithoutSource {
        /// The required loop.
        loop_name: String,
        /// Its parent loop.
        parent: String,
        /// The loop's trigger as the spec writes it.
        trigger: Selector,
    },
    /// An occurrence that every instance of a written loop requires has no
    /// column that writes it.
    RequiredOccurrenceWithoutSource {
        /// The loop.
        loop_name: String,
        /// The occurrence.
        occurrence: String,
        /// What selects it, e.g. `"PER" where PER01 is "BL"`.
        selector: Selector,
    },
    /// A required element (or component) of an occurrence that a table
    /// writes has no column, and no single code the spec allows for it.
    RequiredElementWithoutSource {
        /// The table that writes the occurrence; `None` when no table does
        /// (the loop is written only because a loop inside it is).
        table: Option<String>,
        /// The loop.
        loop_name: String,
        /// The occurrence.
        occurrence: String,
        /// The element or component, e.g. `NM102` or `SVC01-1`.
        place: ElementRef,
        /// The element's name in the spec.
        name: String,
    },
    /// A column's segment and `where` (or a table's anchor segment) match no
    /// occurrence of the loop, or more than one, so the segment it writes
    /// cannot be placed.
    AmbiguousSource {
        /// The table.
        table: String,
        /// The column; `None` for the table's anchor segment.
        column: Option<String>,
        /// The loop the column reads.
        loop_name: String,
        /// The segment and conditions, e.g. `"DTM" where {1: "232"}`.
        source: Selector,
        /// The occurrences that match; empty when none does.
        candidates: Vec<String>,
    },
    /// The columns that read one occurrence pick its repeats out of order:
    /// the picks must be `first` or 1 up to some n with none missing, or a
    /// lone `last`.
    PickNotContiguous {
        /// The table.
        table: String,
        /// The first column whose pick breaks the series.
        column: String,
        /// The loop.
        loop_name: String,
        /// The occurrence.
        occurrence: String,
        /// Every pick the occurrence's columns use, as the spec writes them.
        picks: Vec<String>,
    },
    /// A column reads a loop whose instances another table (or the
    /// envelope) already writes, so its value has no place of its own.
    WrittenByAnotherTable {
        /// The table.
        table: String,
        /// The column.
        column: String,
        /// The loop the column reads.
        loop_name: String,
        /// What writes the loop.
        writer: LoopWriter,
    },
    /// Two columns write the same element of the same segment.
    DuplicateSource {
        /// The table.
        table: String,
        /// The second column.
        column: String,
        /// The column that already writes the element.
        other: String,
        /// The loop.
        loop_name: String,
        /// The occurrence.
        occurrence: String,
        /// The element or component, e.g. `CLP01`.
        place: ElementRef,
    },
    /// A column reads an envelope segment, whose values the caller's
    /// envelope and the writer's counts give.
    EnvelopeColumn {
        /// The table.
        table: String,
        /// The column.
        column: String,
        /// The envelope loop.
        loop_name: String,
        /// The envelope occurrence.
        occurrence: String,
    },
    /// An envelope loop declares no occurrence its trigger opens on, so its
    /// header segment has no place in the file.
    EnvelopeWithoutOccurrence {
        /// The envelope loop.
        loop_name: String,
        /// The loop's trigger as the spec writes it.
        trigger: Selector,
    },
    /// A table without a segment is anchored on a loop whose rows another
    /// table already gives.
    AnchoredByAnotherTable {
        /// The table.
        table: String,
        /// The loop it is anchored on.
        loop_name: String,
        /// The table that already gives the loop its rows.
        other: String,
    },
    /// A table without a segment is anchored on several loops: a row opens
    /// one instance of one of them, and nothing in the row says which.
    SeveralAnchorLoops {
        /// The table.
        table: String,
        /// Its anchor loops, as the spec lists them.
        loops: Vec<String>,
    },
    /// A table is anchored on a loop that sits under several parents, or
    /// inside one that does, or a column reads several copies of such a loop:
    /// a declared table does not write it yet, because nothing in a row says
    /// under which parent it goes. The automatic tables do.
    LoopUnderSeveralParents {
        /// The table.
        table: String,
        /// The column that reads several copies of the loop; `None` when the
        /// table is anchored on it.
        column: Option<String>,
        /// The loop the table or column writes.
        loop_name: String,
        /// The loop around it whose parent list puts it under several
        /// parents; `None` when the loop itself has the list.
        inside: Option<String>,
        /// The parents of the loop with the list, in the order of its copies.
        parents: Vec<String>,
    },
    /// A table anchored on a segment sits in a loop that nothing gives
    /// instances to, so its segments have no instance to go in.
    RepeatWithoutInstances {
        /// The table.
        table: String,
        /// The loop it is anchored on.
        loop_name: String,
        /// The anchor segment, e.g. `CAS`.
        segment: Vec<u8>,
    },
    /// A code the spec fixes for a written segment (a `where` value or the
    /// occurrence's single qualifier code) is outside the code list of the
    /// occurrence or of the element.
    CodeOutsideList {
        /// The table.
        table: String,
        /// The column whose segment carries the code; `None` for the
        /// table's anchor segment.
        column: Option<String>,
        /// The loop.
        loop_name: String,
        /// The occurrence.
        occurrence: String,
        /// The element or component, e.g. `PER01`.
        place: ElementRef,
        /// The fixed code.
        value: String,
        /// The code list that does not allow it.
        codes: Vec<String>,
    },
    /// A syntax rule of a written segment that the elements its columns and
    /// codes write break, so no row can keep it.
    SyntaxRuleWithoutSource {
        /// The table that writes the occurrence; `None` when no table does.
        table: Option<String>,
        /// The loop.
        loop_name: String,
        /// The occurrence.
        occurrence: String,
        /// The segment id, e.g. `PER`.
        segment: Vec<u8>,
        /// The kind of the rule.
        kind: SyntaxKind,
        /// The rule's 1-based element positions, as the spec writes them.
        positions: Vec<usize>,
        /// The rule's 1-based positions that no column or code writes.
        without_source: Vec<usize>,
    },
}

/// A spec whose tables cannot be written, with every refusal found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanError {
    /// The spec's name.
    pub spec: String,
    /// Every reason, in the order the plan found them.
    pub refusals: Vec<Refusal>,
}

impl std::error::Error for PlanError {}
