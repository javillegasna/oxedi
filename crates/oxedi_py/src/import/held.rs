//! The columns of a batch as their rows are read, with the lists and the
//! structs converted to the core's columns.

use arrow_array::cast::AsArray;
use arrow_array::{Array, ArrayRef};
use arrow_schema::DataType;
use oxedi_core::api::{Cell, ColumnData, ColumnType, ListCell, NestedType};

use super::{is_null, scalar_cell, unsupported};

/// One column of a batch: read value by value, or already converted when it
/// holds lists or structs.
pub(super) enum Held<'a> {
    Values(&'a dyn Array, ColumnType),
    Nested(ColumnData),
}

impl<'a> Held<'a> {
    /// The column of `array` for the spec's `kind`; the row and the reason of
    /// the first nested value that does not convert.
    pub(super) fn of(array: &'a dyn Array, kind: &NestedType) -> Result<Held<'a>, (usize, String)> {
        match kind.scalar() {
            Some(kind) => Ok(Held::Values(array, kind)),
            None => nested(array, kind).map(Held::Nested),
        }
    }

    /// The value of one row as a cell of the column's type.
    pub(super) fn cell(&self, row: usize) -> Result<Cell<'_>, String> {
        match self {
            Held::Values(array, _) if is_null(*array, row) => Ok(Cell::Null),
            Held::Values(array, kind) => scalar_cell(*array, row, *kind),
            Held::Nested(data) => Ok(data.get(row).unwrap_or(Cell::Null)),
        }
    }
}

/// Every row of `array` as a column of `kind`, or the row that does not
/// convert and why.
fn nested(array: &dyn Array, kind: &NestedType) -> Result<ColumnData, (usize, String)> {
    let mut column = ColumnData::new(kind.clone());
    for row in 0..array.len() {
        push(&mut column, array, row, kind).map_err(|reason| (row, reason))?;
    }
    Ok(column)
}

/// Appends the value of `row`, a list or a struct for a column of them.
fn push(
    column: &mut ColumnData,
    array: &dyn Array,
    row: usize,
    kind: &NestedType,
) -> Result<(), String> {
    if is_null(array, row) {
        column.push_null();
        return Ok(());
    }
    let pushed = match kind {
        NestedType::Column(kind) => column.push(scalar_cell(array, row, *kind)?),
        NestedType::List(item) => {
            let items = list_of(array, row, item, kind)?;
            column.push(Cell::List(ListCell::of(&items)))
        }
        NestedType::Struct(fields) => column.push_fields(&struct_cells(array, row, fields, kind)?),
    };
    pushed.map_err(|error| error.to_string())
}

/// The items of the list at `row`, as a column of `item`.
fn list_of(
    array: &dyn Array,
    row: usize,
    item: &NestedType,
    kind: &NestedType,
) -> Result<ColumnData, String> {
    let items = list_items(array, row).ok_or_else(|| unsupported(array, kind))?;
    nested(items.as_ref(), item).map_err(|(_, reason)| reason)
}

/// The items of the list at `row`; `None` when the array holds no lists.
fn list_items(array: &dyn Array, row: usize) -> Option<ArrayRef> {
    match array.data_type() {
        DataType::List(_) => Some(array.as_list_opt::<i32>()?.value(row)),
        DataType::LargeList(_) => Some(array.as_list_opt::<i64>()?.value(row)),
        _ => None,
    }
}

/// The cells of the spec's `fields` in the struct at `row`, by name: null
/// for one the array lacks, refused when it has one the spec does not.
fn struct_cells<'a>(
    array: &'a dyn Array,
    row: usize,
    fields: &[(String, NestedType)],
    kind: &NestedType,
) -> Result<Vec<Cell<'a>>, String> {
    let structs = array.as_struct_opt();
    let structs = structs.ok_or_else(|| unsupported(array, kind))?;
    let held = |name: &str| structs.column_by_name(name);
    let known = fields.iter().filter(|(name, _)| held(name).is_some());
    if known.count() < structs.num_columns() {
        return Err(unsupported(array, kind));
    }
    fields
        .iter()
        .map(|(name, field)| match (held(name), field.scalar()) {
            (Some(values), Some(field)) if !is_null(values, row) => scalar_cell(values, row, field),
            _ => Ok(Cell::Null),
        })
        .collect()
}
