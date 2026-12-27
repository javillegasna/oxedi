//! The state of the rows being collected: the slots of a row, the per-table
//! state, and the opening and closing of a row when an anchor loop opens and
//! closes.

use std::sync::Arc;

use crate::column::{Cell, Coded, ColumnData, ListCell, Table};
use crate::engine::Instance;
use crate::spec::{LoopId, Relation, Watcher};
use crate::vocabulary::Pick;

use super::Projector;
use super::carry::Carried;
use super::edges::loop_code;
use super::fill::{Push, append};
use super::mask::MaskedAs;

/// A column value of a row being collected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Slot {
    /// No segment has matched the column's source yet.
    Unset,
    Null,
    /// A range of the row's byte buffer.
    Bytes(usize, usize),
    Int(i64),
    Decimal(i128),
    Date(i32),
    Time(i32),
    /// A list, as its 0-based position among the row's lists.
    List(usize),
}

impl Slot {
    /// The cell the slot gives a row of a table: an unset slot is null, a
    /// byte range is read from `bytes`, the row's buffer, and a list from
    /// `lists`, the row's (null when out of range).
    #[inline]
    pub(super) fn cell<'r>(self, bytes: &'r [u8], lists: &'r [Arc<ColumnData>]) -> Cell<'r> {
        match self {
            Slot::Unset | Slot::Null => Cell::Null,
            Slot::Bytes(start, end) => bytes.get(start..end).map_or(Cell::Null, Cell::Binary),
            Slot::Int(value) => Cell::Int64(value),
            Slot::Decimal(value) => Cell::Decimal128(value),
            Slot::Date(value) => Cell::Date32(value),
            Slot::Time(value) => Cell::Time32(value),
            Slot::List(at) => {
                (lists.get(at)).map_or(Cell::Null, |items| Cell::List(ListCell::of(items)))
            }
        }
    }
}

/// A row being collected.
#[derive(Debug, Clone, Default)]
pub(super) struct Row {
    /// The row's `row`, 1-based: the ordinal of its anchor loop instance, or
    /// for a table anchored on a segment its count among the table's rows.
    pub(super) ordinal: usize,
    /// The row's anchor loop, for a table anchored on loops of several names;
    /// `None` for a row no loop instance opened.
    pub(super) anchor: Option<LoopId>,
    pub(super) segment: usize,
    pub(super) parents: Vec<Option<usize>>,
    pub(super) cells: Vec<Slot>,
    /// Per column: how many segments have matched its source, for a column
    /// that picks the n-th.
    pub(super) seen: Vec<usize>,
    pub(super) bytes: Vec<u8>,
    pub(super) lists: Vec<Arc<ColumnData>>,
}

/// What the projector keeps for one table.
#[derive(Debug, Clone)]
pub(super) struct TableState {
    /// Rows a table anchored on a segment has taken since the stream began:
    /// the `row` of its last row, since such a table numbers its rows from 1.
    pub(super) taken: usize,
    /// Whether the table is anchored on loops of several names, so its rows
    /// carry their anchor loop's name after `row`.
    pub(super) loop_column: bool,
    /// `true` while an instance of an anchor loop is open (tables without
    /// `segment` only).
    pub(super) open: bool,
    pub(super) row: Row,
    /// The values of the columns that read a loop above the anchor, kept
    /// from the enclosing instance of that loop until a row opens.
    pub(super) carried: Vec<Carried>,
    /// `false` for a table left out of the projection: its open row still
    /// holds the instance's ordinal, so the tables below it keep their parent
    /// references, but no column is read and no row is stored.
    pub(super) kept: bool,
    /// Whether the open row's columns are read: a kept table, or one left
    /// out whose seed column the rows below it shift their dates by.
    pub(super) collect: bool,
    /// What the mask does with each declared column, set by the mask; empty
    /// when it masks none, so a row is appended as read.
    pub(super) masked: Vec<Option<MaskedAs>>,
    /// The table and the column of `columns` whose value seeds the date
    /// shift of a row: the table's own seed column, else that of the nearest
    /// table above that declares one; set by the mask.
    pub(super) seed: Option<(usize, usize)>,
    pub(super) table: Table,
}

/// Where a column's next value goes: the slot, the count of matches so far
/// and the bytes a text slot ranges over.
#[derive(Debug)]
pub(super) struct Destination<'a> {
    pub(super) slot: &'a mut Slot,
    seen: &'a mut usize,
    pub(super) bytes: &'a mut Vec<u8>,
    /// Whether the value is carried: a new value replaces its bytes.
    carried: bool,
}

impl<'a> Destination<'a> {
    fn carried(carried: &'a mut Carried) -> Self {
        Self {
            slot: &mut carried.slot,
            seen: &mut carried.seen,
            bytes: &mut carried.bytes,
            carried: true,
        }
    }

    /// The destination in the open row `row`, when one is open.
    fn of_row(row: &'a mut Row, column: usize, open: bool) -> Option<Self> {
        open.then_some(())?;
        Some(Self {
            slot: row.cells.get_mut(column)?,
            seen: row.seen.get_mut(column)?,
            bytes: &mut row.bytes,
            carried: false,
        })
    }

    /// The destination, unless `pick` takes the first match and it has come.
    fn unless_picked(self, pick: Pick) -> Option<Self> {
        (pick != Pick::First || *self.slot == Slot::Unset).then_some(self)
    }

    /// Whether the segment that matched is the one `pick` takes. An n-th pick
    /// counts the match; a taken carried value starts over in its bytes.
    pub(super) fn takes(&mut self, pick: Pick) -> bool {
        if let Pick::Nth(nth) = pick {
            *self.seen = self.seen.saturating_add(1);
            if *self.seen != nth {
                return false;
            }
        }
        if self.carried {
            self.bytes.clear();
        }
        true
    }
}

impl TableState {
    /// How `row`'s cells go into the table: with its anchor loop's code when
    /// the table has a `loop` column (null when no instance opened the row).
    pub(super) fn push(&self, row: &Row) -> Push {
        if self.loop_column {
            Push::WithLoop(row.anchor.map_or(Coded::Null, loop_code))
        } else {
            Push::Cells
        }
    }

    /// The open row, when an instance of an anchor loop is open.
    pub(super) fn open_row(&self) -> Option<&Row> {
        self.open.then_some(&self.row)
    }

    /// Where `watcher`'s column takes its value in this table: `None` when
    /// the table does not collect, when the column reads into the open row
    /// and none is open, or when the first match is picked and has come.
    pub(super) fn destination(&mut self, watcher: &Watcher) -> Option<Destination<'_>> {
        if !self.collect {
            return None;
        }
        let destination = match watcher.relation {
            Relation::Above { carried } => Destination::carried(self.carried.get_mut(carried)?),
            Relation::Anchor | Relation::Inside => {
                Destination::of_row(&mut self.row, watcher.column, self.open)?
            }
        };
        destination.unless_picked(watcher.pick)
    }

    /// The slot of `watcher`'s list column and the lists it names one of, in
    /// the destination [`TableState::destination`] gave: a carried value
    /// replaces its list.
    pub(super) fn list_destination(
        &mut self,
        watcher: &Watcher,
    ) -> Option<(&mut Slot, &mut Vec<Arc<ColumnData>>)> {
        match watcher.relation {
            Relation::Above { carried } => {
                let carried = self.carried.get_mut(carried)?;
                carried.lists.clear();
                Some((&mut carried.slot, &mut carried.lists))
            }
            Relation::Anchor | Relation::Inside => {
                let slot = self.row.cells.get_mut(watcher.column)?;
                Some((slot, &mut self.row.lists))
            }
        }
    }
}

impl Projector<'_> {
    pub(super) fn opened(&mut self, instance: Instance, trigger: usize) {
        self.edge_opened(&instance, trigger);
        let id = instance.loop_id;
        self.reset_carried(id);
        for reads in self.reads.each() {
            if let Some(index) = reads.anchored(id) {
                self.open_row_of(index, instance, trigger);
            }
        }
    }

    /// Opens the row of table `index`, anchored in the loop of `instance`.
    fn open_row_of(&mut self, index: usize, instance: Instance, trigger: usize) {
        let state = &mut self.tables[index];
        if !state.collect {
            // Only the number is needed, for the rows below that refer to it.
            state.row.ordinal = instance.ordinal_in_stream;
            state.open = true;
            return;
        }
        let def = &self.defs[index];
        let mut row = std::mem::take(&mut self.tables[index].row);
        row.parents.clear();
        row.parents
            .extend(def.ancestors.iter().map(|&above| self.open_row(above)));
        row.cells.clear();
        row.cells.resize(def.columns.len(), Slot::Unset);
        row.seen.clear();
        row.seen.resize(def.columns.len(), 0);
        row.bytes.clear();
        row.lists.clear();
        row.segment = trigger;
        let state = &mut self.tables[index];
        for carried in &state.carried {
            carried.copy_into(&mut row);
        }
        row.ordinal = instance.ordinal_in_stream;
        row.anchor = Some(instance.loop_id);
        state.row = row;
        state.open = true;
    }

    pub(super) fn closed(&mut self, instance: Instance) {
        self.open.pop();
        for reads in self.reads.each() {
            if let Some(index) = reads.anchored(instance.loop_id) {
                self.close_row_of(index);
            }
        }
    }

    /// Closes the row of table `index`, appending it when the table is kept.
    fn close_row_of(&mut self, index: usize) {
        let state = &mut self.tables[index];
        let append_row = state.open && state.kept;
        state.open = false;
        if !append_row {
            return;
        }
        if !state.masked.is_empty() {
            let mut row = std::mem::take(&mut state.row);
            self.mask_row(index, &mut row);
            self.tables[index].row = row;
        }
        let state = &mut self.tables[index];
        let push = state.push(&state.row);
        let dropped = append(&mut state.table, &state.row, push, &mut self.cells);
        let segment = state.row.segment;
        self.report_dropped(dropped, index, segment);
    }

    /// The `row` of the row `table` is collecting, the ordinal of its open
    /// instance, if one is open.
    pub(super) fn open_row(&self, table: usize) -> Option<usize> {
        let state = &self.tables[table];
        state.open.then_some(state.row.ordinal)
    }
}
