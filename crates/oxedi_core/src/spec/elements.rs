//! Element and segment definitions, the elements of a hierarchical level, and
//! the names of the automatic columns.

use std::collections::BTreeMap;

use super::syntax::SyntaxRule;
use crate::value::{ElementType, LengthRange};

/// One element of a segment, or one component of a composite element.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElementDef {
    /// Name used for the element downstream, e.g. `claim_submitter_id`.
    pub name: String,
    /// Data type.
    pub kind: ElementType,
    /// `true` when the element must be present and non-empty.
    pub required: bool,
    /// Lengths the element allows, as the spec sets them; a bound the spec
    /// leaves out is not checked.
    pub length: LengthRange,
    /// Components by 1-based position; empty for a simple element.
    pub composite: BTreeMap<usize, ElementDef>,
    /// The values the element may hold, sorted by their bytes; empty when
    /// any value of its type is accepted.
    pub codes: Vec<String>,
    /// Most repetitions one segment's element may hold, at least 1; 1 for an
    /// element that does not repeat, and for every component.
    pub max_repetitions: usize,
}

impl ElementDef {
    /// `true` when the element has a code list and `value` is not in it.
    pub(crate) fn rejects_code(&self, value: &[u8]) -> bool {
        rejects_code(&self.codes, value)
    }
}

/// `true` when `value` is one of `codes`, a list sorted by bytes.
#[inline]
pub(crate) fn holds_code(codes: &[String], value: &[u8]) -> bool {
    codes
        .binary_search_by(|code| code.as_bytes().cmp(value))
        .is_ok()
}

/// `true` when `codes` (sorted by bytes) is a code list and `value` is not
/// in it; an empty list rejects nothing.
pub(crate) fn rejects_code(codes: &[String], value: &[u8]) -> bool {
    !codes.is_empty() && !holds_code(codes, value)
}

/// The elements of one segment id.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SegmentDef {
    /// Elements by 1-based position. Positions with no entry are opaque.
    pub elements: BTreeMap<usize, ElementDef>,
    /// Rules on which of the elements are present, in the order the spec
    /// writes them; each names positions the segment defines.
    pub syntax: Vec<SyntaxRule>,
}

/// The elements of a hierarchical level's segment: one holds the level's id,
/// another the id of the level it sits under, and one may say whether levels
/// sit under it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hierarchy {
    /// 1-based element position of the level's id.
    pub id: usize,
    /// 1-based element position of the parent level's id.
    pub parent: usize,
    /// 1-based element position of the child code, `1` when the level has a
    /// level under it and `0` when not; `None` when the segment has none.
    pub child_code: Option<usize>,
}

/// Name of the automatic column that numbers a table's rows: the ordinal of
/// the row's anchor loop instance, 1-based per loop name across the file and
/// its copies; a table anchored on a segment, which has no instance of its
/// own, counts its rows from 1 across the file.
pub const ROW_COLUMN: &str = "row";

/// Name of the automatic column of a table anchored on loops of several
/// names, after `row`: the name of the row's anchor loop. Ordinals count
/// each loop name apart, so `row` and this name together tell the rows of
/// such a table apart.
pub const LOOP_COLUMN: &str = "loop";

/// Name of the automatic column that holds the index of a row's anchor
/// segment: the segment that opened the anchor loop instance, or the
/// anchored segment itself.
pub const SEGMENT_COLUMN: &str = "segment";

/// The names of the automatic columns, which no declared column or
/// reference may take.
pub(crate) const AUTOMATIC_COLUMNS: [&str; 3] = [ROW_COLUMN, LOOP_COLUMN, SEGMENT_COLUMN];
