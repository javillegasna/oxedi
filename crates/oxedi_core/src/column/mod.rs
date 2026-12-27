//! Typed columns laid out the way Apache Arrow lays out its arrays.
//!
//! A [`ColumnData`] is a value buffer plus a validity [`Bitmap`] (one bit per
//! row, least significant bit first, set when the row holds a value). Value
//! buffers follow Arrow's physical layouts: `Binary` keeps `i32` offsets
//! (one more than the rows, starting at 0) into one byte buffer, and the
//! fixed-width types keep one slot per row, zero for a null row. A `Coded`
//! column is a binary column of a few texts repeated on every row, such as
//! loop names: it keeps one `u32` per row into its list of texts, and reads
//! as binary. A `List` column keeps `i32` offsets into the rows of one column
//! of items, and a `Struct` column one column per field. A
//! [`Table`] is a named list of columns that always have the same length,
//! and [`Tables`] is a list of tables in the order its maker gives them (a
//! reading: its spec's order).
//!
//! The module is split by responsibility: `table` holds the tables and the
//! row appends; `coded` the coded columns and the typed append of their rows;
//! `nested` the lists and structs over columns: their type, cells and appends. This file holds the column
//! types, the bitmap, the cells and the column buffers.

use std::sync::Arc;

use crate::message::Quoted;
use crate::value::{ColumnType, date_display, decimal_display, time_display};

mod coded;
mod nested;
mod table;

pub(crate) use coded::Coded;
pub use nested::{ListCell, NestedType, StructCell};
pub use table::{RowError, Table, Tables};

/// One validity bit per row, least significant bit first; a set bit means
/// the row holds a value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bitmap {
    bytes: Vec<u8>,
    len: usize,
}

impl Bitmap {
    /// An empty bitmap.
    pub fn new() -> Bitmap {
        Bitmap::default()
    }

    /// Appends one bit.
    pub fn push(&mut self, valid: bool) {
        let bit = self.len % 8;
        if bit == 0 {
            self.bytes.push(0);
        }
        if valid && let Some(last) = self.bytes.last_mut() {
            *last |= 1 << bit;
        }
        self.len += 1;
    }

    /// The bit of row `index`; `None` past the end.
    pub fn get(&self, index: usize) -> Option<bool> {
        if index >= self.len {
            return None;
        }
        self.bytes
            .get(index / 8)
            .map(|byte| (byte >> (index % 8)) & 1 == 1)
    }

    /// Number of bits.
    pub fn len(&self) -> usize {
        self.len
    }

    /// `true` when the bitmap holds no bits.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Number of unset bits.
    pub fn unset_count(&self) -> usize {
        let set: usize = self
            .bytes
            .iter()
            .map(|byte| byte.count_ones() as usize)
            .sum();
        self.len.saturating_sub(set)
    }

    /// Makes room for `bits` more bits.
    fn reserve(&mut self, bits: usize) {
        self.bytes.reserve(bits.div_ceil(8));
    }

    /// The packed bits; bits past `len` in the last byte are zero.
    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// The value buffers of one column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Column {
    /// Raw bytes: row `i` is `data[offsets[i]..offsets[i + 1]]`.
    Binary {
        /// One more offset than rows; the first is 0.
        offsets: Vec<i32>,
        /// Every row's bytes, back to back.
        data: Vec<u8>,
    },
    /// 64-bit integers with implied decimals.
    Int64 {
        /// One value per row.
        values: Vec<i64>,
        /// Implied decimal places.
        scale: u8,
    },
    /// Scaled 128-bit integers.
    Decimal128 {
        /// One value per row, scaled by `10^scale`.
        values: Vec<i128>,
        /// Total significant digits.
        precision: u8,
        /// Decimal places.
        scale: u8,
    },
    /// Days since 1970-01-01, one per row.
    Date32(Vec<i32>),
    /// Seconds since midnight, one per row.
    Time32(Vec<i32>),
    /// Binary values from a list: row `i` is `texts[codes[i]]`, and a null
    /// row's code is 0.
    Coded {
        /// One code per row, an index into `texts`.
        codes: Vec<u32>,
        /// The texts the codes name, shared by every column that codes them.
        texts: Arc<[Box<[u8]>]>,
    },
    /// Lists: row `i` holds rows `offsets[i]..offsets[i + 1]` of `items`.
    List {
        /// One more offset than rows; the first is 0.
        offsets: Vec<i32>,
        /// Every row's items, back to back.
        items: Box<ColumnData>,
    },
    /// Structs: row `i` holds row `i` of each named field.
    Struct(Vec<(String, ColumnData)>),
}

/// What a column's type is made of, borrowed from the column.
enum Shape<'a> {
    Scalar(ColumnType),
    List(&'a ColumnData),
    Struct(&'a [(String, ColumnData)]),
}

impl Column {
    #[inline]
    fn shape(&self) -> Shape<'_> {
        match self {
            Column::Binary { .. } | Column::Coded { .. } => Shape::Scalar(ColumnType::Binary),
            Column::Int64 { scale, .. } => Shape::Scalar(ColumnType::Int64 { scale: *scale }),
            Column::Decimal128 {
                precision, scale, ..
            } => Shape::Scalar(ColumnType::Decimal128 {
                precision: *precision,
                scale: *scale,
            }),
            Column::Date32(_) => Shape::Scalar(ColumnType::Date32),
            Column::Time32(_) => Shape::Scalar(ColumnType::Time32),
            Column::List { items, .. } => Shape::List(items),
            Column::Struct(fields) => Shape::Struct(fields),
        }
    }

    /// The value of row `row`, null or not; `None` past the end.
    fn cell(&self, row: usize) -> Option<Cell<'_>> {
        match self {
            Column::Binary { offsets, data } => binary_cell(offsets, data, row),
            Column::Int64 { values, .. } => values.get(row).copied().map(Cell::Int64),
            Column::Decimal128 { values, .. } => values.get(row).copied().map(Cell::Decimal128),
            Column::Date32(values) => values.get(row).copied().map(Cell::Date32),
            Column::Time32(values) => values.get(row).copied().map(Cell::Time32),
            Column::Coded { codes, texts } => coded::cell(codes, texts, row),
            Column::List { offsets, items } => {
                nested::list_cell(offsets, items, row, 1).map(Cell::List)
            }
            Column::Struct(fields) => Some(nested::struct_cell(fields, row)),
        }
    }

    /// Makes room for `rows` more rows; a binary column's bytes grow as
    /// they come, since a row's length is not known ahead, and so do a list's
    /// items.
    fn reserve(&mut self, rows: usize) {
        match self {
            Column::Binary { offsets, .. } | Column::List { offsets, .. } => offsets.reserve(rows),
            Column::Int64 { values, .. } => values.reserve(rows),
            Column::Decimal128 { values, .. } => values.reserve(rows),
            Column::Date32(values) | Column::Time32(values) => values.reserve(rows),
            Column::Coded { codes, .. } => codes.reserve(rows),
            Column::Struct(fields) => fields.iter_mut().for_each(|(_, data)| data.reserve(rows)),
        }
    }

    fn new(kind: NestedType) -> Column {
        match kind {
            NestedType::Column(kind) => Column::scalar(kind),
            NestedType::List(item) => Column::List {
                offsets: vec![0],
                items: Box::new(ColumnData::new(*item)),
            },
            NestedType::Struct(fields) => {
                let empty = |(name, kind)| (name, ColumnData::new::<NestedType>(kind));
                Column::Struct(fields.into_iter().map(empty).collect())
            }
        }
    }

    fn scalar(kind: ColumnType) -> Column {
        match kind {
            ColumnType::Binary => Column::Binary {
                offsets: vec![0],
                data: Vec::new(),
            },
            ColumnType::Int64 { scale } => Column::Int64 {
                values: Vec::new(),
                scale,
            },
            ColumnType::Decimal128 { precision, scale } => Column::Decimal128 {
                values: Vec::new(),
                precision,
                scale,
            },
            ColumnType::Date32 => Column::Date32(Vec::new()),
            ColumnType::Time32 => Column::Time32(Vec::new()),
        }
    }
}

/// Row `row` of a binary column: the bytes between its two offsets.
fn binary_cell<'a>(offsets: &[i32], data: &'a [u8], row: usize) -> Option<Cell<'a>> {
    let start = usize::try_from(*offsets.get(row)?).ok()?;
    let end = usize::try_from(*offsets.get(row.checked_add(1)?)?).ok()?;
    data.get(start..end).map(Cell::Binary)
}

/// The most bytes a binary column holds, and the most items a list column.
#[cfg(not(test))]
fn offset_limit() -> usize {
    i32::MAX as usize
}

#[cfg(test)]
thread_local! {
    pub(crate) static OFFSET_LIMIT: std::cell::Cell<usize> =
        const { std::cell::Cell::new(i32::MAX as usize) };
}

/// The same limit; tests lower it per thread.
#[cfg(test)]
fn offset_limit() -> usize {
    OFFSET_LIMIT.with(std::cell::Cell::get)
}

/// One value on its way into, or out of, a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cell<'a> {
    /// No value.
    Null,
    /// Raw bytes.
    Binary(&'a [u8]),
    /// An integer with the column's implied decimals.
    Int64(i64),
    /// An integer scaled by the column's `10^scale`.
    Decimal128(i128),
    /// Days since 1970-01-01.
    Date32(i32),
    /// Seconds since midnight.
    Time32(i32),
    /// The items of a list column's row.
    List(ListCell<'a>),
    /// The fields of a struct column's row.
    Struct(StructCell<'a>),
}

/// Bytes as text for an error message: quoted on one line with `\xNN` for
/// invalid bytes, cut at 32 bytes without splitting a character and then
/// followed by `...`.
pub(crate) fn cut_quoted(bytes: &[u8]) -> String {
    const CUT: usize = 32;
    let shown = bytes.get(..cut_end(bytes, CUT)).unwrap_or(bytes);
    let text = Quoted(shown).to_string();
    if shown.len() < bytes.len() {
        format!("{text}...")
    } else {
        text
    }
}

/// Where to cut `bytes` at `cut` without splitting a character: a
/// continuation byte at the cut belongs to a character that began up to
/// three bytes earlier, so the cut steps back to that lead byte. Without a
/// lead byte in reach the cut stays.
fn cut_end(bytes: &[u8], cut: usize) -> usize {
    let end = cut.min(bytes.len());
    let continues = |at: usize| bytes.get(at).is_some_and(|byte| byte & 0xC0 == 0x80);
    if !continues(end) {
        return end;
    }
    (end.saturating_sub(3)..end)
        .rev()
        .find(|&at| !continues(at))
        .filter(|&at| bytes.get(at).is_some_and(|byte| *byte >= 0xC0))
        .unwrap_or(end)
}

impl Cell<'_> {
    /// The cell's value as text for an error message: numbers as stored,
    /// bytes as [`cut_quoted`] shows them.
    fn raw_text(&self) -> String {
        match self {
            Cell::Null => "null".to_string(),
            Cell::Binary(bytes) => cut_quoted(bytes),
            Cell::Int64(value) => value.to_string(),
            Cell::Decimal128(value) => value.to_string(),
            Cell::Date32(value) | Cell::Time32(value) => value.to_string(),
            Cell::List(list) => format!("{} items", list.len()),
            Cell::Struct(fields) => format!("{} fields", fields.iter().count()),
        }
    }

    fn kind_name(&self) -> &'static str {
        match self {
            Cell::Null => "null",
            Cell::Binary(_) => "binary",
            Cell::Int64(_) => "int64",
            Cell::Decimal128(_) => "decimal128",
            Cell::Date32(_) => "date32",
            Cell::Time32(_) => "time32",
            Cell::List(_) => "list",
            Cell::Struct(_) => "struct",
        }
    }
}

/// Why a cell could not be pushed into a column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CellError {
    /// The cell's type is not the column's.
    TypeMismatch {
        /// The column's type.
        column: NestedType,
        /// The cell's type, e.g. `int64`.
        cell: &'static str,
        /// The cell's value: integers as written, a decimal as its scaled
        /// integer, dates as days and times as seconds, bytes as a quoted
        /// string (`\xNN` for invalid bytes) cut at 32 bytes on a character
        /// boundary, a list or a struct as how many items or fields it has.
        value: String,
    },
    /// The bytes would take a binary column past what `i32` offsets address.
    BinaryOverflow {
        /// The column's byte length the value would have produced.
        bytes: usize,
    },
    /// The items would take a list column past what `i32` offsets address.
    ListOverflow {
        /// The column's items the list would have brought it to.
        items: usize,
    },
    /// The bytes are none of the texts a coded column lists.
    NotListed {
        /// How many texts the column lists.
        texts: usize,
        /// The bytes, quoted as in `TypeMismatch`, or `code N` for a code
        /// appended by its position in the list.
        value: String,
    },
}

impl std::error::Error for CellError {}

/// One typed column and the validity of each of its rows.
#[derive(Debug, Clone)]
pub struct ColumnData {
    column: Column,
    validity: Bitmap,
}

/// Two columns are equal when their types and rows are: a coded column
/// equals any binary column, coded or not, that holds the same texts and
/// nulls, whatever its list. Other columns compare their buffers.
impl PartialEq for ColumnData {
    fn eq(&self, other: &ColumnData) -> bool {
        let coded = |data: &ColumnData| matches!(data.column, Column::Coded { .. });
        if coded(self) || coded(other) {
            return self.kind() == other.kind()
                && self.len() == other.len()
                && (0..self.len()).all(|row| self.get(row) == other.get(row));
        }
        self.column == other.column && self.validity == other.validity
    }
}

impl Eq for ColumnData {}

impl ColumnData {
    /// An empty column of the given type.
    pub fn new<K: Into<NestedType>>(kind: K) -> ColumnData {
        ColumnData {
            column: Column::new(kind.into()),
            validity: Bitmap::new(),
        }
    }

    /// The column's type.
    pub fn kind(&self) -> NestedType {
        match self.column.shape() {
            Shape::Scalar(kind) => NestedType::Column(kind),
            Shape::List(items) => NestedType::list_of(items.kind()),
            Shape::Struct(fields) => {
                let field = |(name, data): &(String, ColumnData)| (name.clone(), data.kind());
                NestedType::Struct(fields.iter().map(field).collect())
            }
        }
    }

    /// The core column type; `None` for a column of lists or structs.
    #[inline]
    pub(crate) fn scalar(&self) -> Option<ColumnType> {
        match self.column.shape() {
            Shape::Scalar(kind) => Some(kind),
            Shape::List(_) | Shape::Struct(_) => None,
        }
    }

    /// The value buffers.
    pub fn column(&self) -> &Column {
        &self.column
    }

    /// The validity bitmap.
    pub fn validity(&self) -> &Bitmap {
        &self.validity
    }

    /// Number of rows.
    pub fn len(&self) -> usize {
        self.validity.len()
    }

    /// `true` when the column has no rows.
    pub fn is_empty(&self) -> bool {
        self.validity.is_empty()
    }

    /// Number of null rows.
    pub fn null_count(&self) -> usize {
        self.validity.unset_count()
    }

    /// The cell of row `row`; `None` past the end.
    pub fn get(&self, row: usize) -> Option<Cell<'_>> {
        if !self.validity.get(row)? {
            return Some(Cell::Null);
        }
        self.column.cell(row)
    }

    /// Row `row` as text: bytes as UTF-8 (invalid sequences replaced),
    /// integers as digits, decimals in fixed point with the column's scale
    /// ([`decimal_display`]), dates and times as [`date_display`] and
    /// [`time_display`] show them (a date too far from 1970 to convert and a
    /// time outside one day as their raw number), a list as `[a, b]`, a
    /// struct as `{name: a}` and a null as `∅`; `None`
    /// past the end, and for a decimal in a column with no decimal scale
    /// rather than a scale made up.
    pub fn render(&self, row: usize) -> Option<String> {
        match self.get(row)? {
            Cell::Null => Some("∅".to_string()),
            Cell::Binary(bytes) => Some(String::from_utf8_lossy(bytes).into_owned()),
            Cell::Int64(value) => Some(value.to_string()),
            Cell::Decimal128(value) => (self.scalar())
                .and_then(ColumnType::decimal_scale)
                .map(|scale| decimal_display(value, scale)),
            Cell::Date32(days) => Some(date_display(days)),
            Cell::Time32(seconds) => Some(time_display(seconds)),
            Cell::List(_) | Cell::Struct(_) => nested::render(&self.column, row),
        }
    }

    /// Makes room for `rows` more rows.
    pub(super) fn reserve(&mut self, rows: usize) {
        self.column.reserve(rows);
        self.validity.reserve(rows);
    }

    /// Appends a null row.
    #[inline]
    pub fn push_null(&mut self) {
        match &mut self.column {
            Column::Binary { offsets, .. } | Column::List { offsets, .. } => {
                let last = offsets.last().copied().unwrap_or_default();
                offsets.push(last);
            }
            Column::Int64 { values, .. } => values.push(0),
            Column::Decimal128 { values, .. } => values.push(0),
            Column::Date32(values) | Column::Time32(values) => values.push(0),
            Column::Coded { codes, .. } => codes.push(0),
            Column::Struct(fields) => fields.iter_mut().for_each(|(_, data)| data.push_null()),
        }
        self.validity.push(false);
    }

    /// Appends one row. A [`Cell::Null`] fits any column; any other cell
    /// must match the column's type. On error nothing is appended.
    pub fn push(&mut self, cell: Cell<'_>) -> Result<(), CellError> {
        self.check(cell)?;
        self.push_checked(cell);
        Ok(())
    }

    /// Whether `cell` can be appended.
    #[inline]
    fn check(&self, cell: Cell<'_>) -> Result<(), CellError> {
        match (&self.column, cell) {
            (Column::Binary { data, .. }, Cell::Binary(bytes)) => {
                bytes_fit(data.len().saturating_add(bytes.len()))
            }
            (Column::Coded { texts, .. }, Cell::Binary(bytes)) => coded::code_of(texts, bytes)
                .map(|_| ())
                .ok_or_else(|| CellError::NotListed {
                    texts: texts.len(),
                    value: cell.raw_text(),
                }),
            (_, Cell::Null)
            | (Column::Int64 { .. }, Cell::Int64(_))
            | (Column::Decimal128 { .. }, Cell::Decimal128(_))
            | (Column::Date32(_), Cell::Date32(_))
            | (Column::Time32(_), Cell::Time32(_)) => Ok(()),
            _ => self.check_nested(cell),
        }
    }

    /// Whether `cell`, which no scalar column takes, can be appended: a list
    /// or a struct of the column's type.
    #[inline(never)]
    fn check_nested(&self, cell: Cell<'_>) -> Result<(), CellError> {
        match (&self.column, cell) {
            (Column::List { items, .. }, Cell::List(list)) if list.is_of(items) => {
                self.takes_items(list)
            }
            (Column::Struct(fields), Cell::Struct(row)) if row.is_of(fields) => {
                self.takes_struct(row)
            }
            _ => Err(CellError::TypeMismatch {
                column: self.kind(),
                cell: cell.kind_name(),
                value: cell.raw_text(),
            }),
        }
    }

    /// Appends a cell that [`ColumnData::check`] accepted.
    #[inline]
    fn push_checked(&mut self, cell: Cell<'_>) {
        let null = matches!(cell, Cell::Null);
        if null || !(self.column.push_scalar(cell) || self.column.push_nested(cell)) {
            return self.push_null();
        }
        self.validity.push(true);
    }
}

impl Column {
    /// Appends the value of a scalar `cell`; `false`, with nothing appended,
    /// for a null and a cell of another type.
    #[inline]
    fn push_scalar(&mut self, cell: Cell<'_>) -> bool {
        match (self, cell) {
            (Column::Binary { offsets, data }, Cell::Binary(bytes)) => {
                data.extend_from_slice(bytes);
                offsets.push(i32::try_from(data.len()).unwrap_or(i32::MAX));
            }
            (Column::Int64 { values, .. }, Cell::Int64(value)) => values.push(value),
            (Column::Decimal128 { values, .. }, Cell::Decimal128(value)) => values.push(value),
            (Column::Date32(values), Cell::Date32(value))
            | (Column::Time32(values), Cell::Time32(value)) => values.push(value),
            (Column::Coded { codes, texts }, Cell::Binary(bytes)) => {
                return coded::code_of(texts, bytes)
                    .map(|code| codes.push(code))
                    .is_some();
            }
            _ => return false,
        }
        true
    }
}

/// Whether a text column can hold `bytes` bytes.
fn bytes_fit(bytes: usize) -> Result<(), CellError> {
    match bytes > offset_limit() {
        true => Err(CellError::BinaryOverflow { bytes }),
        false => Ok(()),
    }
}

#[cfg(test)]
mod tests;
