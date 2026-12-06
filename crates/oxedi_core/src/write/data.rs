//! The caller's tables bound to the spec's: each spec table's columns found
//! by name and checked against the types the spec gives them.

use crate::column::{Cell, ColumnData, Table, Tables};
use crate::spec::{
    ROW_COLUMN, SEGMENT_COLUMN, Spec, TableDef, TableSet, UnknownTable, require_column,
    table_columns,
};
use crate::spec_load::derivation;
use crate::value::ColumnType;

use super::finding::WriteError;
use super::lineage::Lineage;
use super::settle::checked_edges;

/// One spec table's data: absent tables have no rows, absent columns are
/// null.
#[derive(Debug, Clone)]
pub(super) struct Data<'t> {
    /// The table's name.
    pub(super) name: String,
    /// Its rows.
    pub(super) rows: usize,
    /// The row number column.
    pub(super) row: Option<&'t ColumnData>,
    /// The anchor segment's index column.
    pub(super) segment: Option<&'t ColumnData>,
    /// The reference to each table above, by that table's index.
    pub(super) refs: Vec<(usize, Option<&'t ColumnData>)>,
    /// The declared columns, by index into the spec's columns.
    pub(super) columns: Vec<Option<&'t ColumnData>>,
    /// The references the given edges fill where the row's cell is empty,
    /// by the index of the table above, then by 0-based row. A table above
    /// gets its vector when its first value is derived, so a table whose
    /// reference cells are all given holds none.
    pub(super) derived: Vec<(usize, Vec<Option<i64>>)>,
}

impl<'t> Data<'t> {
    /// The cell of a declared column.
    pub(super) fn cell(&self, column: usize, row: usize) -> Cell<'t> {
        self.columns
            .get(column)
            .copied()
            .flatten()
            .and_then(|data| data.get(row))
            .unwrap_or(Cell::Null)
    }

    /// A declared column, when the caller gave it.
    pub(super) fn column(&self, column: usize) -> Option<&'t ColumnData> {
        self.columns.get(column).copied().flatten()
    }

    /// The reference to table `above` of a row: its cell, else the value the
    /// edges derived; `None` when neither gives one.
    pub(super) fn reference(&self, above: usize, row: usize) -> Option<i64> {
        self.given_reference(above, row).or_else(|| {
            let (_, values) = self.derived.iter().find(|(table, _)| *table == above)?;
            values.get(row).copied().flatten()
        })
    }

    /// The cell of the reference to table `above` of a row; `None` when
    /// null or absent.
    pub(super) fn given_reference(&self, above: usize, row: usize) -> Option<i64> {
        let data = self
            .refs
            .iter()
            .find(|(table, _)| *table == above)
            .and_then(|(_, data)| *data)?;
        match data.get(row)? {
            Cell::Int64(value) => Some(value),
            _ => None,
        }
    }

    /// The row number of a row: its row number column, or its 1-based
    /// position when that is null or absent, as reading numbers its rows.
    /// Once rows of a reading are filtered out, the positions of those left
    /// no longer match the reading's ordinals: such a table without its row
    /// number column is not to be written with the reading's `edges`.
    pub(super) fn key(&self, row: usize) -> i64 {
        match self.row.and_then(|data| data.get(row)) {
            Some(Cell::Int64(value)) => value,
            // A position past i64::MAX needs a table of 2^63 rows, which no
            // memory holds; the saturation only keeps the function total.
            _ => i64::try_from(row).map_or(i64::MAX, |at| at.saturating_add(1)),
        }
    }
}

/// Binds every spec table to the caller's table of the same name, then
/// reads the `edges` table when the caller gives one, once its columns'
/// types are checked, keeps the edges whose child row is given, checks the
/// rows' reference columns against them and fills the empty ones.
pub(super) fn bind<'t>(
    spec: &Spec,
    tables: &'t Tables,
) -> Result<(Vec<Data<'t>>, Option<Lineage>), WriteError> {
    for table in tables {
        let known = spec.require_table(table.name());
        known.map_err(|unknown| automatic_or_unknown(spec, unknown))?;
    }
    let mut data: Vec<Data<'t>> = (spec.tables().iter())
        .map(|def| bind_table(spec, def, tables.get(&def.name)))
        .collect::<Result<_, _>>()?;
    let lineage = checked_edges(spec, tables, &mut data)?;
    Ok((data, lineage))
}

/// The refusal of a table name the spec does not declare: an automatic
/// table, which writing does not read, or a name no table has. A spec whose
/// automatic tables cannot be derived has none to name, so every name it
/// does not declare is unknown and the derivation's error is not repeated
/// here; reading every table reports it.
fn automatic_or_unknown(spec: &Spec, unknown: UnknownTable) -> WriteError {
    let every = spec.tables_with(TableSet::All, derivation());
    match every {
        Ok(tables) if tables.iter().any(|table| table.name == unknown.name) => {
            WriteError::AutomaticTable {
                table: unknown.name,
            }
        }
        _ => WriteError::UnknownTable(unknown),
    }
}

/// One spec table bound to the caller's table of that name, when given.
fn bind_table<'t>(
    spec: &Spec,
    def: &TableDef,
    given: Option<&'t Table>,
) -> Result<Data<'t>, WriteError> {
    let schema = table_columns(spec, def);
    let mut found: Vec<Option<&ColumnData>> = vec![None; schema.len()];
    for (name, data) in given.map_or(&[][..], |table| table.columns()) {
        let at = locate(def, &schema, name, data)?;
        if let Some(slot) = found.get_mut(at) {
            *slot = Some(data);
        }
    }
    let by_name = |name: &str| {
        schema
            .iter()
            .position(|(column, _)| column == name)
            .and_then(|at| found.get(at).copied().flatten())
    };
    Ok(Data {
        name: def.name.clone(),
        rows: given.map_or(0, |table| table.len()),
        row: by_name(ROW_COLUMN),
        segment: by_name(SEGMENT_COLUMN),
        refs: def
            .ancestors
            .iter()
            .map(|&above| {
                let reference = spec
                    .tables()
                    .get(above)
                    .map(|table| table.reference.as_str())
                    .unwrap_or_default();
                (above, by_name(reference))
            })
            .collect(),
        columns: def.columns.iter().map(|(name, _)| by_name(name)).collect(),
        derived: Vec::new(),
    })
}

/// The position in `schema` of the caller's column `name`, refused when the
/// table has no such column or the column's type is not the spec's.
fn locate(
    def: &TableDef,
    schema: &[(String, ColumnType)],
    name: &str,
    data: &ColumnData,
) -> Result<usize, WriteError> {
    let (at, expected) = require_column(&def.name, schema, name)?;
    if data.kind() != expected {
        return Err(WriteError::ColumnType {
            table: def.name.clone(),
            column: name.to_owned(),
            expected,
            found: data.kind(),
        });
    }
    Ok(at)
}
