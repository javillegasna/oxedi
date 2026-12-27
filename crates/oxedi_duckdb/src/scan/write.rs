//! Writing rows of a core column into a DuckDB output vector.

use std::ffi::c_char;
use std::ops::Range;

use libduckdb_sys as ffi;
use oxedi_core::api::{Cell, Column, ColumnData, TimeUnit};

use crate::error::ReadError;
use crate::types::SqlType;

/// Microseconds in a second: DuckDB's `TIME` counts microseconds.
const MICROS_PER_SECOND: i64 = TimeUnit::Microsecond.ticks_per_second();

/// Where a cell came from, for error messages.
pub struct Place<'a> {
    /// The path of the file.
    pub file: &'a str,
    /// The table read.
    pub table: &'a str,
    /// The column of the cell.
    pub column: &'a str,
    /// The table's `row` column, the value that names a row as users see it.
    pub rows: Option<&'a ColumnData>,
}

impl Place<'_> {
    /// The value of the `row` column at `index`, when there is one.
    fn row(&self, index: usize) -> Option<i64> {
        match self.rows?.get(index)? {
            Cell::Int64(row) => Some(row),
            _ => None,
        }
    }

    /// The error of a column with fewer than `end` rows.
    fn short(&self, end: usize) -> ReadError {
        ReadError::Internal {
            message: format!(
                "{:?}, table {:?}, column {:?} has fewer than {end} rows",
                self.file, self.table, self.column
            ),
        }
    }

    /// The error of a column whose vector is of another type.
    fn mismatch(&self, column: &Column, sql: &SqlType) -> ReadError {
        ReadError::Internal {
            message: format!(
                "{:?}, table {:?}, column {:?}: a {} column cannot fill a {sql} vector",
                self.file,
                self.table,
                self.column,
                kind_name(column)
            ),
        }
    }
}

/// One output vector of the chunk being filled.
pub struct Vector {
    raw: ffi::duckdb_vector,
    /// Rows the vector can hold.
    capacity: usize,
}

impl Vector {
    /// The vector of output column `index`.
    ///
    /// # Safety
    ///
    /// `chunk` must be the output chunk DuckDB passed to the running scan
    /// callback, `index` one of its columns, and `capacity` at most its
    /// vector size.
    pub unsafe fn of(chunk: ffi::duckdb_data_chunk, index: usize, capacity: usize) -> Vector {
        // SAFETY: `chunk` is live and `index` is one of its columns (caller
        // contract).
        let raw = unsafe { ffi::duckdb_data_chunk_get_vector(chunk, index as ffi::idx_t) };
        Vector { raw, capacity }
    }

    /// Field `index` of this STRUCT vector, holding as many rows as it.
    ///
    /// # Safety
    ///
    /// The vector must be a STRUCT vector with more than `index` fields.
    pub unsafe fn field(&self, index: usize, at: (&str, &str)) -> Result<Vector, ReadError> {
        let index = idx(index, at)?;
        // SAFETY: the vector is a STRUCT with that field (caller contract).
        let raw = unsafe { ffi::duckdb_struct_vector_get_child(self.raw, index) };
        Ok(Vector {
            raw,
            capacity: self.capacity,
        })
    }

    /// Makes row 0 of this LIST vector the list of the first `len` items of
    /// its child, sized to hold exactly them, and returns the child.
    ///
    /// # Safety
    ///
    /// The vector must be a LIST vector of at least one row, whose child no
    /// other row of this chunk uses.
    pub unsafe fn one_list(&mut self, len: usize, at: (&str, &str)) -> Result<Vector, ReadError> {
        // SAFETY: the vector is a LIST (caller contract).
        let child = unsafe { self.list_of(len, at) }?;
        let length = idx(len, at)?;
        // SAFETY: a LIST vector stores one `duckdb_list_entry` per row.
        if let Some(entry) = unsafe { self.values::<ffi::duckdb_list_entry>(1) }.first_mut() {
            *entry = ffi::duckdb_list_entry { offset: 0, length };
        }
        Ok(child)
    }

    /// The child of this LIST vector, sized to hold exactly the `len` items
    /// of its rows.
    ///
    /// # Safety
    ///
    /// The vector must be a LIST vector whose items are not written yet.
    unsafe fn list_of(&mut self, len: usize, at: (&str, &str)) -> Result<Vector, ReadError> {
        let length = idx(len, at)?;
        // SAFETY: the vector is a LIST (caller contract); reserving grows
        // its child and the child's own children to `len` rows.
        let sized = unsafe {
            ffi::duckdb_list_vector_reserve(self.raw, length) == ffi::duckdb_state_DuckDBSuccess
                && ffi::duckdb_list_vector_set_size(self.raw, length)
                    == ffi::duckdb_state_DuckDBSuccess
        };
        if !sized {
            return Err(internal(
                at,
                format!("a list of {len} rows could not be reserved"),
            ));
        }
        // SAFETY: as above; the child is reserved to `len` rows.
        let raw = unsafe { ffi::duckdb_list_vector_get_child(self.raw) };
        Ok(Vector { raw, capacity: len })
    }

    /// The vector's first `len` values as `T`, the physical type of its
    /// logical type.
    ///
    /// # Safety
    ///
    /// `T` must be the physical type DuckDB stores for the vector's type.
    unsafe fn values<T>(&mut self, len: usize) -> &mut [T] {
        let len = len.min(self.capacity);
        // SAFETY: the vector's data holds `capacity` values of its physical
        // type (`T`, caller contract) and nothing else aliases it while the
        // chunk is being filled.
        unsafe {
            std::slice::from_raw_parts_mut(ffi::duckdb_vector_get_data(self.raw).cast::<T>(), len)
        }
    }

    /// Marks row `index` NULL.
    pub fn set_null(&mut self, index: usize) {
        // SAFETY: the vector is live; ensuring a writable validity mask
        // before reading it is what the C API requires.
        unsafe {
            ffi::duckdb_vector_ensure_validity_writable(self.raw);
            let validity = ffi::duckdb_vector_get_validity(self.raw);
            ffi::duckdb_validity_set_row_invalid(validity, index as ffi::idx_t);
        }
    }

    /// Stores `bytes` as the VARCHAR or BLOB of row `index`. DuckDB does
    /// not check them: a VARCHAR must have been checked for UTF-8 first.
    fn set_bytes(&mut self, index: usize, bytes: &[u8]) {
        // SAFETY: the vector is a VARCHAR or BLOB vector, and VARCHAR bytes
        // were checked to be UTF-8 by the caller; DuckDB copies the
        // `bytes.len()` bytes at `bytes` into its own string heap.
        unsafe {
            ffi::duckdb_unsafe_vector_assign_string_element_len(
                self.raw,
                index as ffi::idx_t,
                bytes.as_ptr().cast::<c_char>(),
                bytes.len() as ffi::idx_t,
            );
        }
    }

    /// Stores `text` as the VARCHAR of row `index`.
    pub fn set_text(&mut self, index: usize, text: &str) {
        if index < self.capacity {
            self.set_bytes(index, text.as_bytes());
        }
    }

    /// Stores `value` as the INTEGER of row `index`.
    ///
    /// # Safety
    ///
    /// The vector must be an INTEGER vector.
    pub unsafe fn set_integer(&mut self, index: usize, value: i32) {
        // SAFETY: INTEGER vectors store `i32` (caller contract).
        if let Some(slot) = unsafe { self.values::<i32>(self.capacity) }.get_mut(index) {
            *slot = value;
        }
    }

    /// Stores `text` in every one of the first `len` rows.
    pub fn fill_text(&mut self, len: usize, text: &str) {
        for index in 0..len.min(self.capacity) {
            self.set_bytes(index, text.as_bytes());
        }
    }

    /// Copies rows `start..start + len` of `data` into the vector, which has
    /// type `sql` and has none of its rows written yet.
    pub fn fill(
        &mut self,
        data: &ColumnData,
        sql: &SqlType,
        start: usize,
        len: usize,
        place: &Place<'_>,
    ) -> Result<(), ReadError> {
        let rows = start..start.saturating_add(len.min(self.capacity));
        match (data.column(), sql) {
            (Column::Binary { .. }, SqlType::Varchar | SqlType::Blob) => {
                self.fill_bytes(data, sql, rows.clone(), place)
            }
            (Column::List { offsets, items }, SqlType::List(item)) => {
                self.fill_lists((offsets, items), item, rows.clone(), place)
            }
            (Column::Struct(columns), SqlType::Struct(fields)) => {
                self.fill_fields(columns, fields, rows.clone(), place)
            }
            (column, sql) => self.fill_fixed(column, sql, rows.clone(), place),
        }?;
        if data.null_count() > 0 {
            (rows.enumerate())
                .filter(|(_, row)| data.validity().get(*row) == Some(false))
                .for_each(|(at, _)| self.set_null(at));
        }
        Ok(())
    }

    /// Copies the texts of `rows`, checked to be UTF-8 for a VARCHAR.
    fn fill_bytes(
        &mut self,
        data: &ColumnData,
        sql: &SqlType,
        rows: Range<usize>,
        place: &Place<'_>,
    ) -> Result<(), ReadError> {
        for (at, row) in rows.clone().enumerate() {
            let bytes = match data.get(row) {
                Some(Cell::Binary(bytes)) => bytes,
                Some(_) => continue,
                None => return Err(place.short(rows.end)),
            };
            // This check is what reports invalid text: DuckDB's checked
            // assign would store NULL for it without an error, and the
            // unchecked one used after it stores the bytes as they are.
            if *sql == SqlType::Varchar && std::str::from_utf8(bytes).is_err() {
                return Err(ReadError::InvalidUtf8 {
                    file: place.file.to_owned(),
                    table: place.table.to_owned(),
                    column: place.column.to_owned(),
                    row: place.row(row),
                    index: row,
                    bytes: bytes.to_vec(),
                });
            }
            self.set_bytes(at, bytes);
        }
        Ok(())
    }

    /// Copies `rows` of a column of fixed-width values.
    fn fill_fixed(
        &mut self,
        column: &Column,
        sql: &SqlType,
        rows: Range<usize>,
        place: &Place<'_>,
    ) -> Result<(), ReadError> {
        // SAFETY: each arm names the physical type DuckDB stores for the
        // vector's type: BIGINT an `i64`; DECIMAL of width 19 to 38, the only
        // ones `SqlType::of` yields, a `duckdb_hugeint`; DATE an `i32` of days
        // since 1970-01-01; TIME an `i64` of microseconds since midnight.
        let copied = unsafe {
            match (column, sql) {
                (Column::Int64 { values, .. }, SqlType::Bigint) => {
                    self.copy(values, rows.clone(), |value: i64| value)
                }
                (Column::Decimal128 { values, .. }, SqlType::Decimal { .. }) => {
                    self.copy(values, rows.clone(), hugeint)
                }
                (Column::Date32(values), SqlType::Date) => {
                    self.copy(values, rows.clone(), |days: i32| days)
                }
                (Column::Time32(values), SqlType::Time) => {
                    let micros = |seconds| i64::from(seconds) * MICROS_PER_SECOND;
                    self.copy(values, rows.clone(), micros)
                }
                (column, sql) => return Err(place.mismatch(column, sql)),
            }
        };
        copied.ok_or_else(|| place.short(rows.end))
    }

    /// Stores each value of `rows` as `stored` gives it; `None` when there
    /// are fewer.
    ///
    /// # Safety
    ///
    /// `T` must be the physical type DuckDB stores for the vector's type.
    unsafe fn copy<S: Copy, T>(
        &mut self,
        values: &[S],
        rows: Range<usize>,
        stored: impl Fn(S) -> T,
    ) -> Option<()> {
        let source = values.get(rows)?;
        // SAFETY: caller contract.
        let target = unsafe { self.values::<T>(source.len()) };
        for (slot, value) in target.iter_mut().zip(source) {
            *slot = stored(*value);
        }
        Some(())
    }

    /// Copies the lists of `rows`: one entry per row over the child, which
    /// gets the items of every row back to back.
    fn fill_lists(
        &mut self,
        (offsets, items): (&[i32], &ColumnData),
        item: &SqlType,
        rows: Range<usize>,
        place: &Place<'_>,
    ) -> Result<(), ReadError> {
        let at = (place.file, place.table);
        let bounds = list_bounds(offsets, &rows, place)?;
        let first = bounds.first().copied().unwrap_or_default();
        let len = bounds.last().map_or(0, |last| last - first);
        // SAFETY: the vector is a LIST, as its type says.
        let mut child = unsafe { self.list_of(len, at) }?;
        // SAFETY: a LIST vector stores one `duckdb_list_entry` per row.
        let entries = unsafe { self.values::<ffi::duckdb_list_entry>(rows.len()) };
        for (entry, (from, to)) in
            (entries.iter_mut()).zip(bounds.iter().zip(bounds.iter().skip(1)))
        {
            *entry = ffi::duckdb_list_entry {
                offset: idx(from - first, at)?,
                length: idx(to - from, at)?,
            };
        }
        let within = Place {
            rows: None,
            ..*place
        };
        // The row of an item is the last one whose list starts at or before it.
        let row_of = |item: usize| rows.start + bounds.partition_point(|from| *from <= item) - 1;
        (child.fill(items, item, first, len, &within))
            .map_err(|error| error.in_row(|item| (row_of(item), place.row(row_of(item)))))
    }

    /// Copies `rows` of each field of a struct column.
    fn fill_fields(
        &mut self,
        columns: &[(String, ColumnData)],
        fields: &[(String, SqlType)],
        rows: Range<usize>,
        place: &Place<'_>,
    ) -> Result<(), ReadError> {
        for (index, ((_, data), (_, sql))) in columns.iter().zip(fields).enumerate() {
            // SAFETY: the vector is a STRUCT with one field per column.
            let mut field = unsafe { self.field(index, (place.file, place.table)) }?;
            field.fill(data, sql, rows.start, rows.len(), place)?;
        }
        Ok(())
    }
}

/// Where the lists of `rows` start in the items, and where the last ends.
fn list_bounds(
    offsets: &[i32],
    rows: &Range<usize>,
    place: &Place<'_>,
) -> Result<Vec<usize>, ReadError> {
    (offsets.get(rows.start..=rows.end))
        .ok_or_else(|| place.short(rows.end))?
        .iter()
        .map(|offset| usize::try_from(*offset))
        .collect::<Result<_, _>>()
        .map_err(|error| internal((place.file, place.table), error))
}

/// A count or position as DuckDB's index type.
fn idx(value: usize, at: (&str, &str)) -> Result<ffi::idx_t, ReadError> {
    ffi::idx_t::try_from(value)
        .map_err(|_| internal(at, format!("{value} is past DuckDB's index type")))
}

/// An internal error about the table `at.1` of the file `at.0`.
pub(super) fn internal((file, table): (&str, &str), what: impl std::fmt::Display) -> ReadError {
    ReadError::Internal {
        message: format!("{file:?}, table {table:?}: {what}"),
    }
}

/// A 128-bit integer split as DuckDB's `hugeint` stores it.
pub(super) fn hugeint(value: i128) -> ffi::duckdb_hugeint {
    ffi::duckdb_hugeint {
        lower: value as u64,
        upper: (value >> 64) as i64,
    }
}

/// The name of a column's physical type, for internal errors.
fn kind_name(column: &Column) -> &'static str {
    match column {
        Column::Binary { .. } => "binary",
        Column::Int64 { .. } => "int64",
        Column::Decimal128 { .. } => "decimal128",
        Column::Date32(_) => "date32",
        Column::Time32(_) => "time32",
        Column::Coded { .. } => "coded",
        Column::List { .. } => "list",
        Column::Struct(_) => "struct",
    }
}
