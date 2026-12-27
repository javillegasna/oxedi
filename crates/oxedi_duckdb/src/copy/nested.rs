//! The fields of an input STRUCT as its rows are read: a scalar one value by
//! value from its vector, a LIST or a STRUCT converted whole beforehand.

use libduckdb_sys as ffi;
use oxedi_core::api::{Cell, ColumnData, ListCell};

use super::input::{BoundField, FieldType};
use super::sink::{Field, valid};

/// The row a value sits in and why it does not convert.
type Refused = (u64, String);

/// What reads the values of one field.
pub(super) enum Source<'a> {
    Values(Field<'a>),
    Nested(ColumnData),
}

impl<'a> Source<'a> {
    /// The source of the `rows` rows of `vector`.
    ///
    /// # Safety
    ///
    /// `vector` must be live, flat, of `rows` rows and of the type `bound`
    /// was bound from, and so must what it nests.
    pub(super) unsafe fn of(
        vector: ffi::duckdb_vector,
        bound: &'a BoundField,
        rows: u64,
    ) -> Result<Source<'a>, Refused> {
        // SAFETY: caller contract.
        unsafe {
            match bound.kind.scalar() {
                Some(kind) => Ok(Source::Values(Field::new(vector, bound, kind))),
                None => nested(vector, bound, rows).map(Source::Nested),
            }
        }
    }

    /// The value at `row` as a cell of the column's type.
    ///
    /// # Safety
    ///
    /// `row` must be below the rows the source was made for, whose vector is
    /// still live.
    pub(super) unsafe fn cell(&self, row: usize) -> Result<Cell<'_>, String> {
        match self {
            // SAFETY: caller contract.
            Source::Values(field) => unsafe { field.cell(row) },
            Source::Nested(data) => Ok(data.get(row).unwrap_or(Cell::Null)),
        }
    }
}

/// The `rows` rows of a LIST, STRUCT or NULL vector as a column.
///
/// # Safety
///
/// As [`Source::of`].
unsafe fn nested(
    vector: ffi::duckdb_vector,
    bound: &BoundField,
    rows: u64,
) -> Result<ColumnData, Refused> {
    let mut column = ColumnData::new(bound.kind.clone());
    // SAFETY: caller contract.
    unsafe {
        match bound.input {
            FieldType::List => push_lists(&mut column, vector, bound, rows)?,
            FieldType::Struct => push_structs(&mut column, vector, bound, rows)?,
            _ => (0..rows).for_each(|_| column.push_null()),
        }
    }
    Ok(column)
}

/// Appends the `rows` rows of a LIST vector to `column`.
///
/// # Safety
///
/// As [`Source::of`], for a LIST vector.
unsafe fn push_lists(
    column: &mut ColumnData,
    vector: ffi::duckdb_vector,
    bound: &BoundField,
    rows: u64,
) -> Result<(), Refused> {
    // SAFETY: the vector is a live LIST (caller contract).
    let (entries, child, size) = unsafe {
        (
            ffi::duckdb_vector_get_data(vector).cast::<ffi::duckdb_list_entry>(),
            ffi::duckdb_list_vector_get_child(vector),
            ffi::duckdb_list_vector_get_size(vector),
        )
    };
    // SAFETY: the list data holds `rows` entries; a null row's is not read.
    let entry = |row: u64| unsafe { valid(vector, row).then(|| *entries.add(row as usize)) };
    // The row whose list holds `item`, for a refusal.
    let holder = |item: u64| {
        let end = |entry: ffi::duckdb_list_entry| entry.offset.saturating_add(entry.length);
        let holds = |entry: ffi::duckdb_list_entry| (entry.offset..end(entry)).contains(&item);
        let mut held = (0..rows).filter(|&row| entry(row).is_some_and(holds));
        held.next().unwrap_or(0)
    };
    let Some((_, item)) = bound.children.first() else {
        return Err((
            0,
            "an internal mismatch: a list with no item type".to_owned(),
        ));
    };
    // SAFETY: the child is a flat vector of `size` rows of the item's type.
    let items = unsafe { whole(child, item, size) }.map_err(|(at, reason)| (holder(at), reason))?;
    for row in 0..rows {
        let list = entry(row).map(|entry| {
            ListCell::slice(&items, entry.offset as usize, entry.length as usize)
                .ok_or_else(|| (row, format!("a list ends past its {size} items")))
        });
        let cell = list.transpose()?.map_or(Cell::Null, Cell::List);
        column
            .push(cell)
            .map_err(|error| (row, error.to_string()))?;
    }
    Ok(())
}

/// Appends the `rows` rows of a STRUCT vector to `column`.
///
/// # Safety
///
/// As [`Source::of`], for a STRUCT vector.
unsafe fn push_structs<'b>(
    column: &mut ColumnData,
    vector: ffi::duckdb_vector,
    bound: &'b BoundField,
    rows: u64,
) -> Result<(), Refused> {
    let source = |(position, field): &'b (usize, BoundField)| {
        // SAFETY: the STRUCT vector has a flat child of `rows` rows at each
        // bound position (caller contract).
        unsafe {
            let child = ffi::duckdb_struct_vector_get_child(vector, *position as ffi::idx_t);
            Source::of(child, field, rows)
        }
    };
    let sources: Vec<Source<'_>> = (bound.children.iter())
        .map(source)
        .collect::<Result<_, _>>()?;
    for row in 0..rows {
        // SAFETY: `row` is below the vector's rows.
        if !unsafe { valid(vector, row) } {
            column.push_null();
            continue;
        }
        let cells = (sources.iter())
            // SAFETY: as above, for each field's vector.
            .map(|source| unsafe { source.cell(row as usize) })
            .collect::<Result<Vec<_>, _>>()
            .map_err(|reason| (row, reason))?;
        column
            .push_fields(&cells)
            .map_err(|error| (row, error.to_string()))?;
    }
    Ok(())
}

/// Every row of `vector` as a column, scalar or not.
///
/// # Safety
///
/// As [`Source::of`].
unsafe fn whole(
    vector: ffi::duckdb_vector,
    bound: &BoundField,
    rows: u64,
) -> Result<ColumnData, Refused> {
    // SAFETY: caller contract.
    let field = match unsafe { Source::of(vector, bound, rows) }? {
        Source::Nested(column) => return Ok(column),
        Source::Values(field) => field,
    };
    let mut column = ColumnData::new(bound.kind.clone());
    for row in 0..rows {
        // SAFETY: `row` is below the vector's rows.
        unsafe { field.cell(row as usize) }
            .and_then(|cell| column.push(cell).map_err(|error| error.to_string()))
            .map_err(|reason| (row, reason))?;
    }
    Ok(column)
}
