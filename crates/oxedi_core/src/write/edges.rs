//! A given `edges` table read and checked against the spec: each row names a
//! child loop instance and the instance it sits in.

use crate::column::{Cell, Table, Tables};
use crate::spec::{EDGES_TABLE, EdgeColumn, EdgeKind, LoopId, Spec};

use super::finding::{EdgeFault, WriteError};
use super::lineage::{Instance, Lineage, Link};

/// Reads the `edges` table of `tables`; `None` when it is not given. A
/// column it lacks refuses it, then the first fault in row order: a null
/// cell, an ordinal below 1, a loop the spec does not define, an unknown
/// kind, a parent the spec does not put the child in, or a child an earlier
/// row already placed. The column types are those [`super::data::bind`]
/// checks, so a text column's cells are text and an ordinal column's
/// integers.
pub(super) fn read_edges(spec: &Spec, tables: &Tables) -> Result<Option<Lineage>, WriteError> {
    let Some(table) = tables.get(EDGES_TABLE) else {
        return Ok(None);
    };
    let missing = EdgeColumn::ALL
        .into_iter()
        .find(|column| table.column(column.name()).is_none());
    if let Some(column) = missing {
        return Err(WriteError::EdgesColumnMissing { column });
    }
    let mut links = Vec::with_capacity(table.len());
    // The rows are read up to the first faulty one; a child placed twice
    // among the rows before it is the earlier fault.
    let read: Result<(), WriteError> = (0..table.len()).try_for_each(|row| {
        links.push(read_link(spec, Cells { table, row })?);
        Ok(())
    });
    links.sort_unstable_by_key(|link| (link.child, link.row));
    if let Some(twice) = first_duplicate(spec, &links) {
        return Err(twice);
    }
    read?;
    Ok(Some(Lineage::new(spec, links)))
}

/// A row read into a link: its faults in column order, then its parent
/// checked against the spec.
fn read_link(spec: &Spec, cells: Cells<'_>) -> Result<Link, WriteError> {
    let child = cells.instance(spec, EdgeColumn::ChildLoop, EdgeColumn::ChildOrdinal)?;
    let parent = cells.instance(spec, EdgeColumn::ParentLoop, EdgeColumn::ParentOrdinal)?;
    cells.kind()?;
    if !sits_in(spec, child.loop_id, parent.loop_id) {
        return Err(cells.fault(EdgeFault::NotAParent {
            child: spec.loop_name(child.loop_id).to_owned(),
            parent: spec.loop_name(parent.loop_id).to_owned(),
            parents: parent_names(spec, child.loop_id),
        }));
    }
    let row = cells.row;
    Ok(Link { child, parent, row })
}

/// The cells of one row of the given table.
#[derive(Clone, Copy)]
struct Cells<'t> {
    table: &'t Table,
    row: usize,
}

impl<'t> Cells<'t> {
    /// A fault of this row.
    fn fault(&self, fault: EdgeFault) -> WriteError {
        let row = self.row;
        WriteError::Edge { row, fault }
    }

    /// The bytes of a text column, plain or coded: a null cell is a fault.
    fn text(&self, column: EdgeColumn) -> Result<&'t [u8], WriteError> {
        match self.cell(column) {
            Some(Cell::Binary(bytes)) => Ok(bytes),
            _ => Err(self.fault(EdgeFault::Null { column })),
        }
    }

    /// The cell of `column`: `None` past the last row, which a row of the
    /// table never is, since [`read_edges`] checked every column is given.
    fn cell(&self, column: EdgeColumn) -> Option<Cell<'t>> {
        self.table.column(column.name())?.get(self.row)
    }

    /// The instance a loop-name column and an ordinal column name.
    fn instance(
        &self,
        spec: &Spec,
        name: EdgeColumn,
        ordinal: EdgeColumn,
    ) -> Result<Instance, WriteError> {
        let loop_id = self.loop_id(spec, name)?;
        let ordinal = self.ordinal(ordinal)?;
        Ok(Instance { loop_id, ordinal })
    }

    /// The loop a loop-name column names, as the first copy of its name.
    fn loop_id(&self, spec: &Spec, column: EdgeColumn) -> Result<LoopId, WriteError> {
        let name = self.text(column)?;
        let found = std::str::from_utf8(name)
            .ok()
            .and_then(|name| spec.loop_id(name));
        let unknown = || EdgeFault::UnknownLoop {
            column,
            name: name.to_vec(),
        };
        found.ok_or_else(|| self.fault(unknown()))
    }

    /// The 1-based ordinal of an ordinal column: a null cell or an ordinal
    /// below 1 is a fault.
    fn ordinal(&self, column: EdgeColumn) -> Result<i64, WriteError> {
        match self.cell(column) {
            Some(Cell::Int64(value)) if value >= 1 => Ok(value),
            Some(Cell::Int64(value)) => Err(self.fault(EdgeFault::NotAnOrdinal { column, value })),
            _ => Err(self.fault(EdgeFault::Null { column })),
        }
    }

    /// The kind of the `kind` column.
    fn kind(&self) -> Result<EdgeKind, WriteError> {
        let value = self.text(EdgeColumn::Kind)?;
        let unknown = || EdgeFault::UnknownKind {
            value: value.to_vec(),
        };
        EdgeKind::from_name(value).ok_or_else(|| self.fault(unknown()))
    }
}

/// Whether some copy of `child`'s loop sits directly in a copy of
/// `parent`'s; both are first copies.
fn sits_in(spec: &Spec, child: LoopId, parent: LoopId) -> bool {
    let first = |above: LoopId| spec.first_copy(above);
    (spec.copies(child)).any(|copy| spec.get(copy).parent.map(first) == Some(parent))
}

/// The names of the loops the copies of `child`'s loop sit in, each once,
/// in spec order.
fn parent_names(spec: &Spec, child: LoopId) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for above in spec.copies(child).filter_map(|copy| spec.get(copy).parent) {
        let name = spec.loop_name(above);
        if !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    }
    names
}

/// The earliest row, in row order, whose child an earlier row already
/// placed: in `links` sorted by child then row, the second link of a pair
/// with the same child.
fn first_duplicate(spec: &Spec, links: &[Link]) -> Option<WriteError> {
    let (first, second) = (links.windows(2))
        .filter_map(|pair| match pair {
            [a, b] if a.child == b.child => Some((a, b)),
            _ => None,
        })
        .min_by_key(|(_, second)| second.row)?;
    Some(WriteError::Edge {
        row: second.row,
        fault: EdgeFault::DuplicateChild {
            loop_name: spec.loop_name(second.child.loop_id).to_owned(),
            ordinal: second.child.ordinal,
            first: first.row,
        },
    })
}
