//! Elements that may repeat: each repetition checked as the element would be,
//! and the list of them a column holds.

use std::sync::Arc;

use crate::column::{Cell, CellError, ColumnData, NestedType};
use crate::delimiters::Delimiters;
use crate::diagnostic::Rule;
use crate::element::Element;
use crate::segment::Segment;
use crate::spec::{PositionSet, Watcher};
use crate::value::{ColumnType, Parsed};

use super::Projector;
use super::plan::{ElementCheck, LeafCheck, Repeats};
use super::row::Slot;

/// The repetitions of one element of the current segment, one per row, or
/// why no column can hold them.
#[derive(Debug, Clone)]
pub(super) struct Repeated {
    element: usize,
    items: Result<Arc<ColumnData>, CellError>,
}

/// The repetitions a column that reads `element` holds; `None` when the
/// segment has none.
pub(super) fn repetitions_of(
    lists: &[Repeated],
    element: usize,
) -> Option<&Result<Arc<ColumnData>, CellError>> {
    let kept = lists.iter().find(|kept| kept.element == element);
    kept.map(|kept| &kept.items)
}

impl Projector<'_> {
    /// Checks every element of a segment in which one may repeat, and
    /// returns the positions of those present.
    #[inline(never)]
    pub(super) fn check_repeating(
        &mut self,
        checks: &[ElementCheck<'_>],
        segment: &Segment<'_>,
        joined: &mut Vec<u8>,
    ) -> PositionSet {
        let mut found = PositionSet::default();
        for check in checks {
            let present = match &check.repeats {
                Some(repeats) => self.check_repeated(check, repeats, segment, joined),
                None => {
                    let element = segment.element(check.position);
                    self.check_repetition(check, segment, element, joined)
                }
            };
            if present {
                found = found.with(check.position).unwrap_or(found);
            }
        }
        found
    }

    /// Puts the repetitions of `element` in the column `watcher` fills, which
    /// has taken the segment at `segment` already.
    #[cold]
    pub(super) fn fill_list(&mut self, watcher: &Watcher, element: usize, segment: usize) {
        let state = &mut self.tables[watcher.table];
        let Some((slot, lists)) = state.list_destination(watcher) else {
            return;
        };
        let filled = list(&self.lists, element, lists);
        *slot = *filled.as_ref().unwrap_or(&Slot::Null);
        if let Err(error) = filled {
            self.report_list(watcher.table, watcher.column, &error, segment);
        }
    }

    /// Checks each repetition of an element that has a value, and the number
    /// of them; keeps them all as a list when a column reads it. Returns
    /// whether any has a value: an element whose repetitions are all empty is
    /// checked once, as an empty element.
    fn check_repeated(
        &mut self,
        check: &ElementCheck<'_>,
        repeats: &Repeats,
        segment: &Segment<'_>,
        joined: &mut Vec<u8>,
    ) -> bool {
        let found = segment.repetitions(check.position, &self.delimiters);
        let mut present = false;
        for element in found.iter().filter(|element| element.has_content()) {
            present |= self.check_repetition(check, segment, Some(element), joined);
        }
        if !present {
            self.check_repetition(check, segment, None, joined);
        }
        self.check_count(check, repeats.max, segment, &found, joined);
        let kept = repeats.kept_as.as_ref().filter(|_| !found.is_empty());
        if let Some(kind) = kept {
            let items = list_of(kind, &check.leaves, &found, &self.delimiters, joined);
            self.lists.push(Repeated {
                element: check.position,
                items: items.map(Arc::new),
            });
        }
        present
    }

    /// Reports more repetitions than `max`, at the first one past it.
    fn check_count(
        &mut self,
        check: &ElementCheck<'_>,
        max: usize,
        segment: &Segment<'_>,
        found: &[Element<'_>],
        joined: &mut Vec<u8>,
    ) {
        let Some(extra) = found.get(max) else {
            return;
        };
        let rule = Rule::RepetitionsOverMax {
            segment_id: segment.id.to_vec(),
            element: check.position,
            name: check.def.name.clone(),
            max,
            found: found.len(),
        };
        let datum = extra.text(self.delimiters.component, joined);
        self.report(rule, segment.index, check.position, None, datum);
    }
}

/// The repetitions `found` as one column of `kind`: a value each, or a record
/// with a field per declared component, those of `leaves`.
fn list_of(
    kind: &NestedType,
    leaves: &[LeafCheck<'_>],
    found: &[Element<'_>],
    delimiters: &Delimiters,
    joined: &mut Vec<u8>,
) -> Result<ColumnData, CellError> {
    let mut items = ColumnData::new(kind.clone());
    for element in found {
        match leaves {
            [leaf] if leaf.component.is_none() => {
                let text = element.text(delimiters.component, joined);
                items.push(cell(leaf.kind, Some(text)))?;
            }
            _ => {
                let fields: Vec<Cell<'_>> = (leaves.iter())
                    .map(|leaf| cell(leaf.kind, element.leaf(leaf.component)))
                    .collect();
                items.push_fields(&fields)?;
            }
        }
    }
    Ok(items)
}

/// `text` as a value of `kind`, as a column of its own reads it: a text the
/// repetition does not have is null and an empty one is empty; any other type
/// is null when it does not parse.
fn cell(kind: ColumnType, text: Option<&[u8]>) -> Cell<'_> {
    let Some(text) = text else {
        return Cell::Null;
    };
    if kind == ColumnType::Binary {
        return Cell::Binary(text);
    }
    match kind.parse(text) {
        Some(Parsed::Int(value)) => Cell::Int64(value),
        Some(Parsed::Decimal(value)) => Cell::Decimal128(value),
        Some(Parsed::Date(days)) => Cell::Date32(days),
        Some(Parsed::Time(seconds)) => Cell::Time32(seconds),
        Some(Parsed::Text) | None => Cell::Null,
    }
}

/// The slot of a column that reads `element`, which may repeat: the list of
/// its repetitions, shared into `lists`, null when the segment has none, or
/// why no column can hold them.
#[inline(never)]
pub(super) fn list(
    repeated: &[Repeated],
    element: usize,
    lists: &mut Vec<Arc<ColumnData>>,
) -> Result<Slot, CellError> {
    match repetitions_of(repeated, element) {
        None => Ok(Slot::Null),
        Some(Err(error)) => Err(error.clone()),
        Some(Ok(items)) => {
            lists.push(Arc::clone(items));
            Ok(Slot::List(lists.len() - 1))
        }
    }
}
