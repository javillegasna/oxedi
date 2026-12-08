//! The `file` table: one row about the file a read parsed.

use std::ops::Deref;

use super::choice::ChosenSpec;
use crate::column::{Cell, CellError, RowError, Table};
use crate::document::Document;
use crate::spec::Spec;
use crate::spec_load::Builtin;
use crate::value::ColumnType;

/// The name of the table.
pub const FILE_TABLE: &str = "file";

/// The table's columns, in order. Each is text (the bytes of a delimiter or
/// of a spec's name) except the two counts.
const COLUMNS: [(&str, ColumnType); 8] = [
    ("spec_version", ColumnType::Binary),
    ("transaction_set", ColumnType::Binary),
    ("segments", ColumnType::Int64 { scale: 0 }),
    ("bytes", ColumnType::Int64 { scale: 0 }),
    ("element", ColumnType::Binary),
    ("component", ColumnType::Binary),
    ("segment", ColumnType::Binary),
    ("repetition", ColumnType::Binary),
];

/// The columns of the `file` table: name and type.
pub fn file_columns() -> Vec<(String, ColumnType)> {
    COLUMNS
        .iter()
        .map(|&(name, kind)| (name.to_owned(), kind))
        .collect()
}

/// The `file` table of a read: one row with the version and transaction set
/// of the spec the file was read with, the size of the file and the
/// delimiters it uses. A spec that is none of the built-ins (one the caller
/// composed) declares neither, so those two cells are NULL, as is the
/// repetition delimiter of a file that has none. The row holds no value of
/// the file's data, so no mask applies to it.
pub fn file_table<G: Deref<Target = Spec>>(
    chosen: &ChosenSpec<G>,
    document: &Document<'_>,
) -> Result<Table, RowError> {
    let (version, transaction) = builtin_of(chosen).map_or((Cell::Null, Cell::Null), |builtin| {
        (
            Cell::Binary(builtin.version.text().as_bytes()),
            Cell::Binary(builtin.transaction.as_str().as_bytes()),
        )
    });
    let delimiters = document.delimiters();
    let table = FILE_TABLE;
    let mut file = Table::new(table, file_columns());
    file.push_row(&[
        version,
        transaction,
        count(table, "segments", document.len())?,
        count(table, "bytes", document.as_bytes().len())?,
        Cell::Binary(&[delimiters.element]),
        Cell::Binary(&[delimiters.component]),
        Cell::Binary(&[delimiters.segment]),
        delimiters
            .repetition
            .as_ref()
            .map_or(Cell::Null, |byte| Cell::Binary(std::slice::from_ref(byte))),
    ])?;
    Ok(file)
}

/// The built-in the read used: the one chosen, or the one whose spec is the
/// given spec itself (not an equal copy of it).
fn builtin_of<G: Deref<Target = Spec>>(chosen: &ChosenSpec<G>) -> Option<&'static Builtin> {
    match chosen {
        ChosenSpec::Builtin(builtin) => Some(builtin),
        ChosenSpec::Given(given) => Builtin::all()
            .iter()
            .find(|builtin| std::ptr::eq(&*builtin.spec, &**given)),
    }
}

/// A count as an integer cell; one past `i64` is refused with its column.
pub(super) fn count(table: &str, column: &str, value: usize) -> Result<Cell<'static>, RowError> {
    i64::try_from(value)
        .map(Cell::Int64)
        .map_err(|_| RowError::Cell {
            table: table.to_owned(),
            column: column.to_owned(),
            source: CellError::TypeMismatch {
                column: ColumnType::Int64 { scale: 0 },
                cell: "usize",
                value: value.to_string(),
            },
        })
}
