//! Tables: named columns of equal length, appended a row at a time.

use std::fmt;

use super::{Cell, CellError, ColumnData};
use crate::value::ColumnType;

/// Why a row could not be appended to a table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowError {
    /// The row has a different number of cells than the table has columns.
    Arity {
        /// The table.
        table: String,
        /// Columns in the table.
        expected: usize,
        /// Cells in the row.
        found: usize,
    },
    /// A value was given for a column position the table does not have.
    NoColumnAt {
        /// The table.
        table: String,
        /// The 0-based column position given.
        at: usize,
        /// Columns in the table.
        columns: usize,
    },
    /// One cell does not fit its column.
    Cell {
        /// The table.
        table: String,
        /// The column.
        column: String,
        /// Why the cell does not fit.
        source: CellError,
    },
}

impl std::error::Error for RowError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            // `Cell` prints the cell error in full, so the chain stops here
            // instead of printing it a second time.
            RowError::Arity { .. } | RowError::NoColumnAt { .. } | RowError::Cell { .. } => None,
        }
    }
}

/// Named columns of equal length.
#[derive(Debug, Clone)]
pub struct Table {
    pub(super) name: String,
    pub(super) columns: Vec<(String, ColumnData)>,
    pub(super) rows: usize,
    /// The rows to make room for at the next row appended after a
    /// [`Table::take_rows`]: the smaller of the last two drains.
    pub(super) room: usize,
    /// The rows the last [`Table::take_rows`] took.
    pub(super) drained: usize,
}

/// Two tables are equal when their names, columns and rows are; the room
/// kept for the next rows is not part of the table.
impl PartialEq for Table {
    fn eq(&self, other: &Table) -> bool {
        self.name == other.name && self.columns == other.columns && self.rows == other.rows
    }
}

impl Eq for Table {}

impl Table {
    /// An empty table with the given columns, in order.
    pub fn new(
        name: impl Into<String>,
        columns: impl IntoIterator<Item = (String, ColumnType)>,
    ) -> Table {
        Table {
            name: name.into(),
            columns: columns
                .into_iter()
                .map(|(name, kind)| (name, ColumnData::new(kind)))
                .collect(),
            rows: 0,
            room: 0,
            drained: 0,
        }
    }

    /// An empty table with the columns of `columns`, in order: each keeps its
    /// type and, for a coded column, its texts, but none of its rows.
    pub fn with_columns(
        name: impl Into<String>,
        columns: impl IntoIterator<Item = (String, ColumnData)>,
    ) -> Table {
        Table {
            name: name.into(),
            columns: columns
                .into_iter()
                .map(|(name, data)| (name, data.emptied()))
                .collect(),
            rows: 0,
            room: 0,
            drained: 0,
        }
    }

    /// The table's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Every column with its name, in order.
    pub fn columns(&self) -> &[(String, ColumnData)] {
        &self.columns
    }

    /// A column by name.
    pub fn column(&self, name: &str) -> Option<&ColumnData> {
        self.columns
            .iter()
            .find(|(column, _)| column == name)
            .map(|(_, data)| data)
    }

    /// Number of rows; every column has this length.
    pub fn len(&self) -> usize {
        self.rows
    }

    /// `true` when the table has no rows.
    pub fn is_empty(&self) -> bool {
        self.rows == 0
    }

    /// Appends one row, one cell per column in column order. Either every
    /// cell is appended or, on error, none is.
    pub fn push_row(&mut self, cells: &[Cell<'_>]) -> Result<(), RowError> {
        self.make_room();
        self.check_arity(cells.len())?;
        check_cells(&self.name, &self.columns, cells)?;
        push_cells(&mut self.columns, cells);
        self.rows += 1;
        Ok(())
    }

    /// A [`RowError::Arity`] unless a row of `found` values has one per column.
    #[inline]
    pub(super) fn check_arity(&self, found: usize) -> Result<(), RowError> {
        if found == self.columns.len() {
            return Ok(());
        }
        Err(RowError::Arity {
            table: self.name.clone(),
            expected: self.columns.len(),
            found,
        })
    }

    /// The header line: every column as `name: type`, separated by ` | `.
    pub fn header(&self) -> String {
        self.columns
            .iter()
            .map(|(name, column)| format!("{name}: {}", column.kind()))
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// Row `row` as one line, each cell rendered by [`ColumnData::render`]
    /// and separated by ` | `; `None` past the end.
    pub fn render_row(&self, row: usize) -> Option<String> {
        if row >= self.rows {
            return None;
        }
        Some(
            self.columns
                .iter()
                .map(|(_, column)| column.render(row).unwrap_or_default())
                .collect::<Vec<_>>()
                .join(" | "),
        )
    }

    /// Moves the rows out into a new table and leaves this one empty, with
    /// the same columns and types. The first row appended after it makes room
    /// for as many rows as the smaller of this drain and the one before took,
    /// so a table drained at regular points refills without growing its
    /// buffers step by step, one large drain does not make the smaller ones
    /// after it reserve its size, and one drained for good holds no room.
    pub fn take_rows(&mut self) -> Table {
        let columns = self
            .columns
            .iter_mut()
            .map(|(name, data)| {
                let empty = data.emptied();
                (name.clone(), std::mem::replace(data, empty))
            })
            .collect();
        self.room = self.rows.min(self.drained);
        self.drained = self.rows;
        Table {
            name: self.name.clone(),
            columns,
            rows: std::mem::take(&mut self.rows),
            room: 0,
            drained: 0,
        }
    }

    /// Before the first row of an empty table, makes room for the rows
    /// [`Table::take_rows`] set aside.
    pub(super) fn make_room(&mut self) {
        if self.rows == 0 && self.room > 0 {
            let room = std::mem::take(&mut self.room);
            for (_, data) in &mut self.columns {
                data.reserve(room);
            }
        }
    }
}

/// Checks that each cell of `cells` fits its column of `columns`, in order;
/// the first that does not is the error, naming the column of `table`.
#[inline]
pub(super) fn check_cells(
    table: &str,
    columns: &[(String, ColumnData)],
    cells: &[Cell<'_>],
) -> Result<(), RowError> {
    for ((column, data), &cell) in columns.iter().zip(cells) {
        data.check(cell).map_err(|source| RowError::Cell {
            table: table.to_owned(),
            column: column.clone(),
            source,
        })?;
    }
    Ok(())
}

/// Appends each cell of `cells`, which [`check_cells`] accepted, to its
/// column of `columns`.
#[inline]
pub(super) fn push_cells(columns: &mut [(String, ColumnData)], cells: &[Cell<'_>]) {
    for ((_, data), &cell) in columns.iter_mut().zip(cells) {
        data.push_checked(cell);
    }
}

/// The table as text: `## <name> (rows: <n>)`, the [`Table::header`], one
/// [`Table::render_row`] line per row, then an empty line.
impl fmt::Display for Table {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "## {} (rows: {})", self.name, self.rows)?;
        writeln!(f, "{}", self.header())?;
        for row in 0..self.rows {
            writeln!(f, "{}", self.render_row(row).unwrap_or_default())?;
        }
        writeln!(f)
    }
}

/// Tables in the order their maker gives them: a reading lists them in its
/// spec's order. Two lists of the same tables in another order differ.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tables {
    tables: Vec<Table>,
}

impl Tables {
    /// Collects tables in the order given.
    pub fn new(tables: Vec<Table>) -> Tables {
        Tables { tables }
    }

    /// A table by name.
    pub fn get(&self, name: &str) -> Option<&Table> {
        self.tables.iter().find(|table| table.name == name)
    }

    /// Moves a table out by name, leaving the others in order.
    pub fn remove(&mut self, name: &str) -> Option<Table> {
        let at = self.tables.iter().position(|table| table.name == name)?;
        Some(self.tables.remove(at))
    }

    /// Every table, in order.
    pub fn iter(&self) -> std::slice::Iter<'_, Table> {
        self.tables.iter()
    }

    /// Number of tables.
    pub fn len(&self) -> usize {
        self.tables.len()
    }

    /// `true` when there are no tables.
    pub fn is_empty(&self) -> bool {
        self.tables.is_empty()
    }

    /// Spells out the coded columns of every table ([`Table::spell_out`]).
    pub fn spell_out(&mut self) -> Result<(), RowError> {
        self.tables.iter_mut().try_for_each(Table::spell_out)
    }
}

/// Every table as [`Table`] displays it, in order.
impl fmt::Display for Tables {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.tables
            .iter()
            .try_for_each(|table| write!(f, "{table}"))
    }
}

impl<'t> IntoIterator for &'t Tables {
    type Item = &'t Table;
    type IntoIter = std::slice::Iter<'t, Table>;

    fn into_iter(self) -> Self::IntoIter {
        self.tables.iter()
    }
}
