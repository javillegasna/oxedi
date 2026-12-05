//! A given `edges` table read and checked against the spec: each row names a
//! child loop instance and the instance it sits in.

use crate::column::{Cell, Table, Tables};
use crate::spec::{EDGES_TABLE, EdgeColumn, EdgeKind, LoopId, Spec};

use super::finding::{EdgeFault, WriteError};
use super::lineage::{Instance, Lineage, Link};

/// Reads the `edges` table of `tables`; `None` when it is not given. A
/// column it lacks refuses it, then the first fault in row order: a null
/// cell, an ordinal below 1, a loop the spec does not define or an unknown
/// kind. The column types are those [`super::data::bind`] checks, so a text
/// column's cells are text and an ordinal column's integers.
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
    let mut links = (0..table.len())
        .map(|row| read_link(spec, Cells { table, row }))
        .collect::<Result<Vec<_>, _>>()?;
    links.sort_unstable_by_key(|link| (link.child, link.row));
    Ok(Some(Lineage::new(links)))
}

/// A row read into a link: its faults in column order.
fn read_link(spec: &Spec, cells: Cells<'_>) -> Result<Link, WriteError> {
    let child = cells.instance(spec, EdgeColumn::ChildLoop, EdgeColumn::ChildOrdinal)?;
    let parent = cells.instance(spec, EdgeColumn::ParentLoop, EdgeColumn::ParentOrdinal)?;
    cells.kind()?;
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
