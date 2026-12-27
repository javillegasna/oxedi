//! The `*` table: one row per file, a STRUCT of a LIST of row STRUCTs per
//! table. One file is one chunk, so each list is row 0's, from offset 0 of a
//! child sized to the table; leaves go through the flat tables' writer.

use libduckdb_sys as ffi;
use oxedi_core::api::{EVERY_TABLE, NestedType, ROW_COLUMN, Table, Tables, read_tables};

use super::load::{Opened, checked};
use super::write::{Place, Vector, internal};
use super::{Bound, Rows};
use crate::error::ReadError;
use crate::types::SqlType;

/// The tables of one file, once its spec is checked to give the bound type
/// `nested`; a file that cannot be parsed gives what it gives every table.
pub(super) fn rows_of(
    bound: &Bound,
    nested: &NestedType,
    file: &str,
    bytes: &[u8],
) -> Result<Rows, ReadError> {
    let (document, chosen) = match checked(bound, file, bytes)? {
        Opened::Read(document, chosen) => (document, chosen),
        Opened::Skipped(table) => return Ok(Rows::Table(table)),
    };
    let at = (file, EVERY_TABLE);
    let names: Vec<&str> = match nested {
        NestedType::Struct(fields) => fields.iter().map(|(name, _)| name.as_str()).collect(),
        _ => Vec::new(),
    };
    let (mut tables, _) = read_tables(&document, chosen.spec(), &names, bound.mask.as_ref())
        .map_err(|error| internal(at, error))?;
    tables.spell_out().map_err(|error| internal(at, error))?;
    // The vectors are written by position with each column's own type, so
    // the whole shape is checked against the bound type before any is touched.
    if type_of(&tables) != *nested {
        return Err(internal(at, "the tables read are not of the bound type"));
    }
    Ok(Rows::Every(tables))
}

/// The type of the one row of `*` that holds `tables`.
fn type_of(tables: &Tables) -> NestedType {
    let columns = |table: &Table| {
        let columns = table.columns().iter();
        columns
            .map(|(name, data)| (name.clone(), data.kind()))
            .collect()
    };
    let tables = tables
        .iter()
        .map(|table| (table.name().to_owned(), columns(table)));
    NestedType::of_tables(tables.collect())
}

/// Writes `tables` as row 0 of the chunk's first column, the STRUCT of LISTs
/// (each list's rows in `fill_rows`), then any `filename`; returns one row.
///
/// # Safety
///
/// `output` must be the scan's chunk of a bind of `*` whose type is the one
/// of `tables`, as `rows_of` checks.
pub(super) unsafe fn fill(
    bound: &Bound,
    output: ffi::duckdb_data_chunk,
    tables: &Tables,
    file: &str,
) -> Result<usize, ReadError> {
    // SAFETY: the chunk's first column is the STRUCT (caller contract).
    let column = unsafe { Vector::of(output, 0, 1) };
    for (index, table) in tables.iter().enumerate() {
        let at = (file, table.name());
        // SAFETY: the STRUCT has one LIST field per table, in this order,
        // and the list's one row is written once in this chunk.
        let rows = unsafe { column.field(index, at)?.one_list(table.len(), at) }?;
        fill_rows(&rows, table, bound.binary, file)?;
    }
    if bound.filename {
        // SAFETY: as above; the `filename` column follows the one of `*`.
        unsafe { Vector::of(output, 1, 1) }.fill_text(1, file);
    }
    Ok(1)
}

/// Writes every column of `table` into the fields of `rows`, the STRUCT
/// child of the table's list, sized to the table.
fn fill_rows(rows: &Vector, table: &Table, binary: bool, file: &str) -> Result<(), ReadError> {
    for (index, (name, data)) in table.columns().iter().enumerate() {
        let sql = SqlType::of(table.name(), name, &data.kind().into(), binary)?;
        let place = Place {
            file,
            table: table.name(),
            column: name,
            rows: table.column(ROW_COLUMN),
        };
        // SAFETY: the STRUCT has one field per column of the table, in order.
        let mut vector = unsafe { rows.field(index, (file, table.name())) }?;
        vector.fill(data, &sql, 0, table.len(), &place)?;
    }
    Ok(())
}
