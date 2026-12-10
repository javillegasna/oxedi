//! The `*` table: one row per file whose one column is a STRUCT with a
//! field per table of the spec, each a LIST of the table's rows as STRUCTs.
//!
//! One file is one chunk: its row is row 0, so each table's list spans its
//! whole child vector from offset 0, sized to the table however many rows it
//! has. The leaves go through the column writer of the flat tables.

use libduckdb_sys as ffi;
use oxedi_core::api::{ROW_COLUMN, Table, Tables, every_tables};

use super::write::{Place, Vector};
use super::{Bound, Opened, Rows, checked};
use crate::error::ReadError;
use crate::types::SqlType;

/// The tables of one file, once its spec is checked to give the bound type;
/// a file that cannot be parsed gives what it gives every table.
pub(super) fn rows_of(bound: &Bound, file: &str, bytes: &[u8]) -> Result<Rows, ReadError> {
    match checked(bound, file, bytes)? {
        Opened::Read(document, chosen) => {
            every_tables(chosen.spec(), &document, bound.mask.as_ref())
                .map(Rows::Every)
                .map_err(|error| ReadError::Internal {
                    message: format!("{file:?}: {error}"),
                })
        }
        Opened::Skipped(table) => Ok(Rows::Table(table)),
    }
}

/// Writes `tables` as row 0 of the chunk's first column, one level of the
/// type per function: here the STRUCT of LISTs, in `fill_rows` a LIST's rows;
/// then the `filename` column when the bind has one. Returns the one row.
///
/// # Safety
///
/// `output` must be the scan's chunk of a bind of `*` whose tables, by
/// position, are those of `tables`: read with the spec the bind took its
/// type from, or one `check_schema` found to give that type.
pub(super) unsafe fn fill(
    bound: &Bound,
    output: ffi::duckdb_data_chunk,
    tables: &Tables,
    file: &str,
) -> Result<usize, ReadError> {
    // SAFETY: the chunk's first column is the STRUCT (caller contract).
    let column = unsafe { Vector::of(output, 0, 1) };
    for (index, table) in tables.iter().enumerate() {
        // SAFETY: the STRUCT has one LIST field per table, in this order,
        // and the list's one row is written once in this chunk.
        let rows = unsafe { column.field(index)?.one_list(table.len()) }?;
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
        let sql = SqlType::of(table.name(), name, data.kind(), binary)?;
        let place = Place {
            file,
            table: table.name(),
            column: name,
            rows: table.column(ROW_COLUMN),
        };
        // SAFETY: the STRUCT has one field per column of the table, in order.
        unsafe { rows.field(index) }?.fill(data, sql, 0, table.len(), &place)?;
    }
    Ok(())
}
