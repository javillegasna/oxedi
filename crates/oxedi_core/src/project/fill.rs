//! Row filling: columns read from captured segments, the rows appended to the
//! tables, the diagnostic helpers and the text read of an element.

use crate::column::{Cell, CellError, Coded, RowError, Table};
use crate::diagnostic::{Diagnostic, Rule};
use crate::element::Element;
use crate::segment::Segment;
use crate::spec::{LoopId, OccurrenceId, ReadTarget, Target, Watcher};
use crate::value::{ColumnType, Parsed};

use super::Projector;
use super::check::Checked;
use super::lists::list;
use super::row::{Row, Slot};

impl<'s> Projector<'s> {
    /// Fills the columns that read this segment: in the open rows, or in
    /// the values carried for rows still to open. `watchers` are the spec's
    /// list for the segment's id and loop, so only the occurrence the
    /// segment matched, its conditions and the pick are left to check.
    pub(super) fn fill(
        &mut self,
        watchers: &[Watcher],
        segment: &Segment<'_>,
        joined: &mut Vec<u8>,
    ) {
        for watcher in watchers {
            let Some(mut destination) = self
                .tables
                .get_mut(watcher.table)
                .and_then(|state| state.destination(watcher))
            else {
                continue;
            };
            if !reads(watcher, self.matched, segment) || !destination.takes(watcher.pick) {
                continue;
            }
            *destination.slot = match watcher.target {
                ReadTarget::Element { element, component } => {
                    let at = ReadAt {
                        element,
                        component,
                        kind: watcher.kind,
                    };
                    read(
                        &self.checked,
                        segment,
                        at,
                        self.delimiters.component,
                        joined,
                        destination.bytes,
                    )
                }
                ReadTarget::List { element } => {
                    self.fill_list(watcher, element, segment.index);
                    continue;
                }
                ReadTarget::Index => i64::try_from(segment.index).map_or(Slot::Null, Slot::Int),
            };
        }
    }

    /// Appends the rows of the tables anchored on this segment; a table that
    /// names an occurrence takes only a segment that matched it.
    pub(super) fn segment_rows(&mut self, id: LoopId, segment: &Segment<'_>, joined: &mut Vec<u8>) {
        let reads = self.reads;
        for &(index, occurrence) in reads.each().flat_map(|reads| reads.segment_tables(id)) {
            let def = &self.defs[index];
            let other = occurrence.is_some_and(|occurrence| self.matched != Some(occurrence));
            if !self.tables[index].kept || def.segment.as_deref() != Some(segment.id) || other {
                continue;
            }
            let Some(repeat) = def.repeat else {
                self.segment_row(index, segment, None, joined);
                continue;
            };
            let mut start = Some(repeat.from);
            while let Some(position) = start.filter(|&at| at <= segment.elements.len()) {
                if segment.element(position).is_some_and(Element::has_content) {
                    self.segment_row(index, segment, Some(position), joined);
                }
                start = position.checked_add(repeat.step);
            }
        }
    }

    /// Appends one row of a table anchored on a segment; `group` is the
    /// position of the first element of the row's group.
    fn segment_row(
        &mut self,
        index: usize,
        segment: &Segment<'_>,
        group: Option<usize>,
        joined: &mut Vec<u8>,
    ) {
        let def = &self.defs[index];
        let mut row = std::mem::take(&mut self.tables[index].row);
        row.parents.clear();
        row.parents
            .extend(def.ancestors.iter().map(|&above| self.open_row(above)));
        row.cells.clear();
        row.bytes.clear();
        row.lists.clear();
        for (column, place) in def.places.iter().enumerate() {
            let kind = place.kind;
            let at = match place.target {
                Target::Element { element, component } => Some((element, component)),
                Target::Group { offset, component } => group
                    .and_then(|start| start.checked_add(offset))
                    .map(|element| (element, component)),
                Target::List { element } => {
                    let slot = list(&self.lists, element, &mut row.lists);
                    row.cells.push(slot.unwrap_or_else(|error| {
                        self.report_list(index, column, &error, segment.index);
                        Slot::Null
                    }));
                    continue;
                }
                Target::Index => {
                    row.cells
                        .push(i64::try_from(segment.index).map_or(Slot::Null, Slot::Int));
                    continue;
                }
            };
            let slot = match at {
                Some((element, component)) => read(
                    &self.checked,
                    segment,
                    ReadAt {
                        element,
                        component,
                        kind,
                    },
                    self.delimiters.component,
                    joined,
                    &mut row.bytes,
                ),
                None => Slot::Null,
            };
            row.cells.push(slot);
        }
        row.segment = segment.index;
        if !self.tables[index].masked.is_empty() {
            self.mask_row(index, &mut row);
        }
        let state = &mut self.tables[index];
        state.taken = state.taken.saturating_add(1);
        row.ordinal = state.taken;
        let push = state.push(&row);
        let dropped = append(&mut state.table, &row, push, &mut self.cells);
        state.row = row;
        self.report_dropped(dropped, index, segment.index);
    }

    /// Reports each text value an append could not store, and the row it
    /// could not store at all.
    pub(super) fn report_dropped(&mut self, dropped: Vec<Dropped>, table: usize, segment: usize) {
        for dropped in dropped {
            let (column, bytes, value) = match dropped {
                Dropped::Value(column, bytes, value) => (column, bytes, value),
                Dropped::Row(error) => {
                    self.report_row_dropped(error, segment);
                    continue;
                }
            };
            let rule = Rule::ValueDropped {
                table: self.defs[table].name.clone(),
                column,
                bytes,
            };
            self.push_diagnostic(rule, segment, None, None, &value);
        }
    }

    /// Reports the list of declared column `column` of table `table` that
    /// `error` says no column can hold, stored as null.
    #[cold]
    pub(super) fn report_list(
        &mut self,
        table: usize,
        column: usize,
        error: &CellError,
        segment: usize,
    ) {
        let def = &self.defs[table];
        let (table, column) = (def.name.clone(), def.columns[column].0.clone());
        let rule = match error {
            CellError::BinaryOverflow { bytes } => Rule::ValueDropped {
                table,
                column,
                bytes: *bytes,
            },
            _ => Rule::RowDropped {
                table,
                column: Some(column),
            },
        };
        self.push_diagnostic(rule, segment, None, None, &[]);
    }

    /// Reports the row `error` refused, which its table did not store; the
    /// diagnostic sits on segment `segment` (0-based index).
    pub(super) fn report_row_dropped(&mut self, error: RowError, segment: usize) {
        let (table, column) = match error {
            RowError::Cell { table, column, .. } => (table, Some(column)),
            RowError::Arity { table, .. } | RowError::NoColumnAt { table, .. } => (table, None),
        };
        self.push_diagnostic(Rule::RowDropped { table, column }, segment, None, None, &[]);
    }

    pub(super) fn report(
        &mut self,
        rule: Rule,
        segment: usize,
        element: usize,
        component: Option<usize>,
        datum: &[u8],
    ) {
        self.push_diagnostic(rule, segment, Some(element), component, datum);
    }

    fn push_diagnostic(
        &mut self,
        rule: Rule,
        segment: usize,
        element: Option<usize>,
        component: Option<usize>,
        datum: &[u8],
    ) {
        self.diagnostics.push(Diagnostic::new(
            rule,
            Some(segment),
            element,
            component,
            Vec::new(),
            datum.to_vec(),
        ));
    }
}

/// Whether `segment`, which took `matched` in its loop, is one `watcher`'s
/// column reads.
fn reads(watcher: &Watcher, matched: Option<OccurrenceId>, segment: &Segment<'_>) -> bool {
    watcher.place.admits(matched) && segment.holds(&watcher.conditions)
}

/// The text of an element, or of one of its components; empty when it does
/// not have it. An element read whole that the file split into components is
/// written back into `joined` with `separator` between them; component 1 of a
/// simple element is the element itself.
#[inline]
pub(super) fn leaf_text<'a>(
    element: Option<&'a Element<'_>>,
    component: Option<usize>,
    separator: u8,
    joined: &'a mut Vec<u8>,
) -> &'a [u8] {
    let text = element.and_then(|element| match component {
        None => Some(element.text(separator, joined)),
        Some(_) => element.leaf(component),
    });
    text.unwrap_or_default()
}

/// `true` when the segment has the element, or the component, a column
/// reads, even if it is empty. Component 1 of a simple element is the
/// element itself; no other component of it is present.
fn is_present(segment: &Segment<'_>, at: ReadAt) -> bool {
    match at.component {
        None => segment.element(at.element).is_some(),
        Some(_) => segment.leaf(at.element, at.component).is_some(),
    }
}

/// Where a column reads inside a segment, and as what.
#[derive(Debug, Clone, Copy)]
struct ReadAt {
    element: usize,
    component: Option<usize>,
    kind: ColumnType,
}

/// The column value at `at`: the checked value when the definition there
/// maps to the column's type, otherwise the text parsed as that type (an
/// element the spec does not define, or a group whose definition differs).
/// Text is copied into `bytes`.
fn read(
    checked: &[Checked],
    segment: &Segment<'_>,
    at: ReadAt,
    separator: u8,
    joined: &mut Vec<u8>,
    bytes: &mut Vec<u8>,
) -> Slot {
    let known = checked
        .iter()
        .find(|c| (c.element, c.component, c.kind) == (at.element, at.component, at.kind));
    let value = match known {
        Some(checked) => checked.value,
        None => {
            let text = leaf_text(segment.element(at.element), at.component, separator, joined);
            at.kind.parse(text)
        }
    };
    match value {
        Some(Parsed::Text) => {
            let text = leaf_text(segment.element(at.element), at.component, separator, joined);
            let start = bytes.len();
            bytes.extend_from_slice(text);
            Slot::Bytes(start, bytes.len())
        }
        Some(Parsed::Int(value)) => Slot::Int(value),
        Some(Parsed::Decimal(value)) => Slot::Decimal(value),
        Some(Parsed::Date(value)) => Slot::Date(value),
        Some(Parsed::Time(value)) => Slot::Time(value),
        None => no_value(segment, at, bytes),
    }
}

/// The slot of an element with no value: a text column tells a present but
/// empty value (`""`) from an absent one (null); other types have no empty
/// value.
fn no_value(segment: &Segment<'_>, at: ReadAt, bytes: &[u8]) -> Slot {
    if at.kind == ColumnType::Binary && is_present(segment, at) {
        Slot::Bytes(bytes.len(), bytes.len())
    } else {
        Slot::Null
    }
}

/// What an append could not store.
#[derive(Debug)]
pub(super) enum Dropped {
    /// A text value: its column, the byte total the column would have
    /// reached, and the value.
    Value(String, usize, Vec<u8>),
    /// The whole row, which its table refused for another reason than a
    /// text too large.
    Row(RowError),
}

/// How the cells of a row go into its table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Push {
    /// Every column takes its cell.
    Cells,
    /// The `loop` column, which follows `row`, takes this code of the row's
    /// anchor loop, and the cells fill the other columns.
    WithLoop(Coded),
}

/// The position of the `loop` column, after `row`, as the schema places it.
const LOOP_AT: usize = 1;

impl Push {
    /// Appends `cells` to `table`: one per column, or one per column but
    /// `loop`, which takes the code.
    fn apply(self, table: &mut Table, cells: &[Cell<'_>]) -> Result<(), RowError> {
        match self {
            Push::Cells => table.push_row(cells),
            Push::WithLoop(code) => table.push_row_with(cells, LOOP_AT, code),
        }
    }

    /// The position in the cells of the table's column `column` (0-based);
    /// `None` for the `loop` column, which takes no cell.
    fn cell_of(self, column: usize) -> Option<usize> {
        match self {
            Push::Cells => Some(column),
            Push::WithLoop(_) if column > LOOP_AT => Some(column - 1),
            Push::WithLoop(_) => (column < LOOP_AT).then_some(column),
        }
    }
}

/// Appends a collected row: its number, its anchor loop when `push` carries
/// it, its anchor segment, the rows above it, then its columns; a column no
/// segment matched is null. A row its table refuses for another reason is
/// returned as dropped whole. A text value that would take its column past
/// what `i32` offsets address is stored as null and returned with its column
/// name, the byte total it would have produced and the value itself, so row
/// numbers stay aligned and nothing disappears unreported.
pub(super) fn append(
    table: &mut Table,
    row: &Row,
    push: Push,
    scratch: &mut Vec<Cell<'static>>,
) -> Vec<Dropped> {
    let index = |value: usize| i64::try_from(value).map_or(Cell::Null, Cell::Int64);
    // The scratch vector is empty; collecting an empty iterator out of it
    // gives its allocation back under the row's lifetime when std reuses the
    // allocation in place; otherwise this is an ordinary allocation.
    scratch.clear();
    let mut cells: Vec<Cell<'_>> = std::mem::take(scratch)
        .into_iter()
        .map_while(|_| None)
        .collect();
    cells.reserve(3 + row.parents.len() + row.cells.len());
    cells.push(index(row.ordinal));
    cells.push(index(row.segment));
    cells.extend(
        row.parents
            .iter()
            .map(|parent| parent.map_or(Cell::Null, index)),
    );
    cells.extend(
        row.cells
            .iter()
            .map(|slot| slot.cell(&row.bytes, &row.lists)),
    );
    let dropped = push_or_drop(table, &mut cells, push);
    cells.clear();
    *scratch = cells.into_iter().map_while(|_| None).collect();
    dropped
}

/// Pushes `cells` as one row of `table`, as `push` says. A text value that
/// would take its column past what `i32` offsets address is replaced by null
/// and the push is tried again; each such value is returned with its column
/// name and the byte total it would have produced, in the order they were
/// dropped, and any other refusal drops the row, returned last.
#[inline]
fn push_or_drop(table: &mut Table, cells: &mut [Cell<'_>], push: Push) -> Vec<Dropped> {
    // A row that fits, the usual case, costs one push and no allocation; the
    // retries stay out of line.
    match push.apply(table, cells) {
        Ok(()) => Vec::new(),
        Err(error) => drop_and_retry(table, cells, push, error),
    }
}

/// The retries of [`push_or_drop`] after `error`, the first refusal.
#[cold]
fn drop_and_retry(
    table: &mut Table,
    cells: &mut [Cell<'_>],
    push: Push,
    error: RowError,
) -> Vec<Dropped> {
    let mut dropped = Vec::new();
    let mut refused = Some(error);
    // Each retry nulls the text cell that overflowed, and nulls always fit;
    // a refusal of any other kind drops the row.
    while let Some(error) = refused {
        match overflowed(table, cells, push, error) {
            Ok((column, bytes, cell)) => {
                let value = take_text(cell);
                dropped.push(Dropped::Value(column, bytes, value));
            }
            Err(error) => {
                dropped.push(Dropped::Row(error));
                break;
            }
        }
        refused = push.apply(table, cells).err();
    }
    dropped
}

/// The cell of `cells` whose text overflowed its column, as `error` says,
/// with the column's name and the byte total it would have reached; any
/// other refusal comes back as it is.
fn overflowed<'c, 'a>(
    table: &Table,
    cells: &'c mut [Cell<'a>],
    push: Push,
    error: RowError,
) -> Result<(String, usize, &'c mut Cell<'a>), RowError> {
    let RowError::Cell {
        column,
        source: CellError::BinaryOverflow { bytes },
        ..
    } = &error
    else {
        return Err(error);
    };
    let (column, bytes) = (column.clone(), *bytes);
    let at = table.columns().iter().position(|(name, _)| *name == column);
    match at
        .and_then(|at| push.cell_of(at))
        .and_then(|at| cells.get_mut(at))
    {
        Some(cell) => Ok((column, bytes, cell)),
        None => Err(error),
    }
}

/// The text of `cell`, which is left null.
fn take_text(cell: &mut Cell<'_>) -> Vec<u8> {
    match std::mem::replace(cell, Cell::Null) {
        Cell::Binary(value) => value.to_vec(),
        _ => Vec::new(),
    }
}
