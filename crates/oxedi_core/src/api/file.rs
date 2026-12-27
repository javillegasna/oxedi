//! The `file` table: one row about the file a read parsed.

use crate::column::{Cell, CellError, RowError, Table};
use crate::document::Document;
use crate::spec::ReservedTable;
use crate::spec_load::Builtin;
use crate::value::ColumnType;

/// The name of the table.
pub const FILE_TABLE: &str = ReservedTable::File.name();

/// The table's columns, in order. Each is text (the bytes of a delimiter or
/// of a spec's name) except the two counts.
const COLUMNS: [(&str, ColumnType); 9] = [
    ("spec_version", ColumnType::Binary),
    ("transaction_set", ColumnType::Binary),
    ("segments", ColumnType::Int64 { scale: 0 }),
    ("bytes", ColumnType::Int64 { scale: 0 }),
    ("element", ColumnType::Binary),
    ("component", ColumnType::Binary),
    ("segment", ColumnType::Binary),
    ("repetition", ColumnType::Binary),
    ("guide", ColumnType::Binary),
];

/// The columns of the `file` table: name and type.
pub fn file_columns() -> Vec<(String, ColumnType)> {
    owned(COLUMNS.iter())
}

/// Columns given as static names, as the owned names a table takes.
pub(super) fn owned<'a>(
    columns: impl Iterator<Item = &'a (&'static str, ColumnType)>,
) -> Vec<(String, ColumnType)> {
    columns
        .map(|&(name, kind)| (name.to_owned(), kind))
        .collect()
}

/// The `file` table of a read: one row with the version, transaction set and
/// guide of `builtin`, the built-in the file was read with, the number of segments and
/// the size of the file and
/// the delimiters it uses. A read with a spec that is no built-in (`None`)
/// declares none, so those three cells are NULL, as is the repetition
/// delimiter of a file that has none. The row holds no value of the file's
/// data, so no mask applies to it.
pub fn file_table(builtin: Option<&Builtin>, document: &Document<'_>) -> Result<Table, RowError> {
    let named = |name: fn(&Builtin) -> &str| {
        builtin.map_or(Cell::Null, |builtin| Cell::Binary(name(builtin).as_bytes()))
    };
    let delimiters = document.delimiters();
    let table = FILE_TABLE;
    let mut file = Table::new(table, file_columns());
    file.push_row(&[
        named(|builtin| builtin.version.text()),
        named(|builtin| builtin.transaction.as_str()),
        count(table, "segments", identified(document))?,
        count(table, "bytes", document.as_bytes().len())?,
        Cell::Binary(&[delimiters.element]),
        Cell::Binary(&[delimiters.component]),
        Cell::Binary(&[delimiters.segment]),
        delimiters
            .repetition
            .as_ref()
            .map_or(Cell::Null, |byte| Cell::Binary(std::slice::from_ref(byte))),
        named(|builtin| builtin.guide.as_str()),
    ])?;
    Ok(file)
}

/// The pieces of `document` with a segment identifier; one without (a line
/// break alone at the end, an empty piece) is in the document, not a segment.
fn identified(document: &Document<'_>) -> usize {
    let has_id = |&at: &usize| document.segment_id(at).is_some_and(|id| !id.is_empty());
    (0..document.len()).filter(has_id).count()
}

/// A count as an integer cell; one past `i64` is refused with its column.
pub(super) fn count(table: &str, column: &str, value: usize) -> Result<Cell<'static>, RowError> {
    i64::try_from(value)
        .map(Cell::Int64)
        .map_err(|_| RowError::Cell {
            table: table.to_owned(),
            column: column.to_owned(),
            source: CellError::TypeMismatch {
                column: ColumnType::Int64 { scale: 0 }.into(),
                cell: "usize",
                value: value.to_string(),
            },
        })
}
