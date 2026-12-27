//! The syntax rules a written segment cannot keep: a rule that the elements
//! its columns and codes write break, whatever the rows hold.

use crate::spec::{OccurrenceDef, PositionSet, Repeat, SyntaxKind, SyntaxRule};

use super::plan::{ElementPlan, SegmentPlan, SegmentSource, ValueSource};
use super::written::WrittenTables;

/// The rules of the occurrence's segment that the positions `segment` writes
/// break, each with its positions that nothing writes. An exclusion is never
/// one: a column may be null in a row, so a row can keep it; one whose
/// positions are all written by codes breaks in every row, and reading the
/// written file back reports it there.
pub(super) fn unkept_rules<'a>(
    tables: WrittenTables<'a>,
    segment: &SegmentPlan,
    occurrence: &OccurrenceDef,
) -> Vec<(&'a SyntaxRule, Vec<usize>)> {
    let Some(def) = tables.spec.segment(&occurrence.segment) else {
        return Vec::new();
    };
    let repeat = match segment.source {
        SegmentSource::Repeat { table } => tables.get(table).and_then(|t| t.repeat),
        SegmentSource::Envelope | SegmentSource::Row { .. } => None,
    };
    // Only the rules' positions are asked about, so a group element is
    // tested against those, not against every group its repeat could hold.
    let written = def
        .syntax
        .iter()
        .flat_map(|rule| rule.positions.iter().copied())
        .filter(|&position| {
            segment
                .elements
                .iter()
                .any(|element| writes_at(element, repeat, position))
        })
        .fold(PositionSet::default(), |set, position| {
            set.with(position).unwrap_or(set)
        });
    def.syntax
        .iter()
        .filter(|rule| rule.kind != SyntaxKind::Exclusion && rule.test().broken_by(written))
        .map(|rule| {
            let unwritten = rule
                .positions
                .iter()
                .copied()
                .filter(|&position| !written.holds(position))
                .collect();
            (rule, unwritten)
        })
        .collect()
}

/// Whether `element` writes 1-based `position`: a group element writes its
/// offset in every group of the table's repeat, any other its own position.
fn writes_at(element: &ElementPlan, repeat: Option<Repeat>, position: usize) -> bool {
    match element.value {
        ValueSource::Group { offset, .. } => {
            repeat.is_some_and(|repeat| repeat.holds(offset, position))
        }
        ValueSource::Column { .. } | ValueSource::Code(_) => element.element == position,
    }
}
