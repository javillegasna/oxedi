//! Nested columns: the type of a list or a struct over the core's column
//! types, as Arrow types its list and struct arrays, and the cells and
//! appends of the columns that hold them.

use std::fmt;

use super::{Cell, CellError, Column, ColumnData, bytes_fit, offset_limit};
use crate::value::ColumnType;

/// The type of a column that may nest.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NestedType {
    /// A core column of this type.
    Column(ColumnType),
    /// A list whose items are all of one type.
    List(Box<NestedType>),
    /// A struct of named fields, in order.
    Struct(Vec<(String, NestedType)>),
}

impl NestedType {
    /// The type of one value holding tables of these columns: a struct with
    /// one field per table, in order, each a list of structs, one per row,
    /// with the table's columns.
    pub fn of_tables(tables: Vec<(String, Vec<(String, NestedType)>)>) -> NestedType {
        let rows = |(name, columns)| (name, NestedType::list_of(NestedType::Struct(columns)));
        NestedType::Struct(tables.into_iter().map(rows).collect())
    }

    /// The type of a list of `item`s.
    pub fn list_of(item: impl Into<NestedType>) -> NestedType {
        NestedType::List(Box::new(item.into()))
    }

    /// The core column type; `None` for a list or a struct.
    pub fn scalar(&self) -> Option<ColumnType> {
        match self {
            NestedType::Column(kind) => Some(*kind),
            NestedType::List(_) | NestedType::Struct(_) => None,
        }
    }
}

impl From<ColumnType> for NestedType {
    fn from(kind: ColumnType) -> NestedType {
        NestedType::Column(kind)
    }
}

impl PartialEq<ColumnType> for NestedType {
    fn eq(&self, other: &ColumnType) -> bool {
        self.scalar() == Some(*other)
    }
}

impl fmt::Display for NestedType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NestedType::Column(kind) => write!(f, "{kind}"),
            NestedType::List(item) => write!(f, "list<{item}>"),
            NestedType::Struct(fields) => {
                write!(f, "struct<")?;
                for (at, (name, field)) in fields.iter().enumerate() {
                    let comma = if at == 0 { "" } else { ", " };
                    write!(f, "{comma}{name}: {field}")?;
                }
                write!(f, ">")
            }
        }
    }
}

/// The items of one row of a list column: `len` rows of `items` from `start`.
#[derive(Debug, Clone, Copy)]
pub struct ListCell<'a> {
    items: &'a ColumnData,
    start: usize,
    len: usize,
}

impl<'a> ListCell<'a> {
    /// Whether the items are of the type of `items`.
    pub(super) fn is_of(self, items: &ColumnData) -> bool {
        self.items.same_type(items)
    }

    /// The list of every row of `items`.
    pub fn of(items: &'a ColumnData) -> ListCell<'a> {
        let len = items.len();
        ListCell {
            items,
            start: 0,
            len,
        }
    }

    /// The list of the `len` rows of `items` from `start`; `None` when it
    /// ends past them.
    pub fn slice(items: &'a ColumnData, start: usize, len: usize) -> Option<ListCell<'a>> {
        let end = start.checked_add(len)?;
        (end <= items.len()).then_some(ListCell { items, start, len })
    }

    /// Number of items.
    pub fn len(self) -> usize {
        self.len
    }

    /// `true` when the list has no items.
    pub fn is_empty(self) -> bool {
        self.len == 0
    }

    /// Each item, in order.
    pub fn iter(self) -> impl Iterator<Item = Cell<'a>> {
        let end = self.start.saturating_add(self.len);
        (self.start..end).filter_map(move |row| self.items.get(row))
    }
}

/// One value of a list's item: the item itself, or one field of a struct.
pub(crate) struct ItemValue<'a> {
    /// The item, from 1.
    pub(crate) repetition: usize,
    /// The struct's field, from 0; `None` when the item is the value.
    pub(crate) field: Option<usize>,
    /// The column that holds the value, and its row.
    pub(crate) held: (&'a ColumnData, usize),
}

impl<'a> ListCell<'a> {
    /// Every value of every item, in order: an item that is a struct gives
    /// one per field.
    pub(crate) fn values(self) -> impl Iterator<Item = ItemValue<'a>> {
        let fields = match &self.items.column {
            Column::Struct(fields) => Some(fields),
            _ => None,
        };
        let of = move |at: usize, index: usize| {
            let (field, data) = match fields {
                Some(fields) => (Some(index), &fields.get(index)?.1),
                None => (None, self.items),
            };
            Some(ItemValue {
                repetition: at + 1,
                field,
                held: (data, self.start.checked_add(at)?),
            })
        };
        let width = fields.map_or(1, Vec::len);
        (0..self.len).flat_map(move |at| (0..width).filter_map(move |index| of(at, index)))
    }
}

/// Two lists are equal when their items are, whatever rows hold them.
impl PartialEq for ListCell<'_> {
    fn eq(&self, other: &ListCell<'_>) -> bool {
        self.items.same_type(other.items) && self.iter().eq(other.iter())
    }
}

impl Eq for ListCell<'_> {}

/// One row of a struct column: the cell of each field at `row`.
#[derive(Debug, Clone, Copy)]
pub struct StructCell<'a> {
    fields: &'a [(String, ColumnData)],
    row: usize,
}

impl<'a> StructCell<'a> {
    /// Whether the struct has the fields of `fields`, by name and type.
    pub(super) fn is_of(self, fields: &[(String, ColumnData)]) -> bool {
        same_fields(self.fields, fields)
    }

    /// Each field's cell, in order.
    pub fn iter(self) -> impl Iterator<Item = Cell<'a>> {
        let row = self.row;
        (self.fields.iter()).map(move |(_, data)| data.get(row).unwrap_or(Cell::Null))
    }

    /// Whether every field is null.
    pub fn is_empty(self) -> bool {
        self.iter().all(|cell| cell == Cell::Null)
    }
}

/// Two structs are equal when their fields' names and cells are.
impl PartialEq for StructCell<'_> {
    fn eq(&self, other: &StructCell<'_>) -> bool {
        same_fields(self.fields, other.fields) && self.iter().eq(other.iter())
    }
}

impl Eq for StructCell<'_> {}

/// Whether two structs have the same fields, by name and type, in order.
fn same_fields(ours: &[(String, ColumnData)], theirs: &[(String, ColumnData)]) -> bool {
    ours.len() == theirs.len()
        && (ours.iter().zip(theirs)).all(|((a, x), (b, y))| a == b && x.same_type(y))
}

/// The items of rows `start..start + len` of a list column, as one list.
pub(super) fn list_cell<'a>(
    offsets: &[i32],
    items: &'a ColumnData,
    start: usize,
    len: usize,
) -> Option<ListCell<'a>> {
    let from = usize::try_from(*offsets.get(start)?).ok()?;
    let to = usize::try_from(*offsets.get(start.checked_add(len)?)?).ok()?;
    let len = to.checked_sub(from)?;
    Some(ListCell {
        items,
        start: from,
        len,
    })
}

/// Row `row` of a struct column.
pub(super) fn struct_cell(fields: &[(String, ColumnData)], row: usize) -> Cell<'_> {
    Cell::Struct(StructCell { fields, row })
}

/// The text of a list's or a struct's row: `[a, b]`, `{x: a, y: b}`.
pub(super) fn render(column: &Column, row: usize) -> Option<String> {
    let text = |data: &ColumnData, row| data.render(row).unwrap_or_default();
    match column {
        Column::List { offsets, items } => {
            let list = list_cell(offsets, items, row, 1)?;
            let rows = list.start..list.start.saturating_add(list.len);
            let shown: Vec<String> = rows.map(|at| text(items, at)).collect();
            Some(format!("[{}]", shown.join(", ")))
        }
        Column::Struct(fields) => {
            let shown = fields.iter().map(|(name, data)| (name, text(data, row)));
            let shown: Vec<String> = shown
                .map(|(name, text)| format!("{name}: {text}"))
                .collect();
            Some(format!("{{{}}}", shown.join(", ")))
        }
        _ => None,
    }
}

impl ColumnData {
    /// Whether both columns hold values of one type.
    pub(super) fn same_type(&self, other: &ColumnData) -> bool {
        match (&self.column, &other.column) {
            (Column::List { items, .. }, Column::List { items: theirs, .. }) => {
                items.same_type(theirs)
            }
            (Column::Struct(fields), Column::Struct(theirs)) => same_fields(fields, theirs),
            _ => self.kind() == other.kind(),
        }
    }

    /// Appends one row to a struct column, one cell per field in order.
    /// Either every cell is appended or, on error, none is.
    pub fn push_fields(&mut self, cells: &[Cell<'_>]) -> Result<(), CellError> {
        let kind = self.kind();
        match &mut self.column {
            Column::Struct(fields) if fields.len() == cells.len() => {
                for ((_, data), &cell) in fields.iter().zip(cells) {
                    data.check(cell)?;
                }
                for ((_, data), &cell) in fields.iter_mut().zip(cells) {
                    data.push_checked(cell);
                }
                self.validity.push(true);
                Ok(())
            }
            _ => Err(CellError::TypeMismatch {
                column: kind,
                cell: "struct",
                value: format!("{} fields", cells.len()),
            }),
        }
    }

    /// Whether the items of `list` can be appended to this list column:
    /// neither its items nor the bytes of a binary column under them pass
    /// what `i32` offsets address.
    pub(super) fn takes_items(&self, list: ListCell<'_>) -> Result<(), CellError> {
        let Column::List { items, .. } = &self.column else {
            return Ok(());
        };
        let rows = items.len().saturating_add(list.len);
        if rows > offset_limit() {
            return Err(CellError::ListOverflow { items: rows });
        }
        items.takes_rows(list.items, list.start, list.len)
    }

    /// Whether `cell`, a struct of this struct column's fields, can be appended.
    pub(super) fn takes_struct(&self, cell: StructCell<'_>) -> Result<(), CellError> {
        let Column::Struct(fields) = &self.column else {
            return Ok(());
        };
        (fields.iter().zip(cell.fields))
            .try_for_each(|((_, data), (_, from))| data.takes_rows(from, cell.row, 1))
    }

    /// Whether rows `start..start + len` of `from`, a column of this one's
    /// type, can be appended.
    fn takes_rows(&self, from: &ColumnData, start: usize, len: usize) -> Result<(), CellError> {
        match (&self.column, &from.column) {
            (Column::Binary { data, .. }, _) => {
                let cells = (start..start.saturating_add(len)).filter_map(|row| from.get(row));
                let added = cells.map(|cell| cell.byte_len());
                bytes_fit(added.fold(data.len(), usize::saturating_add))
            }
            (Column::List { .. }, Column::List { offsets, items }) => {
                list_cell(offsets, items, start, len).map_or(Ok(()), |list| self.takes_items(list))
            }
            (Column::Struct(fields), Column::Struct(theirs)) => (fields.iter().zip(theirs))
                .try_for_each(|((_, data), (_, from))| data.takes_rows(from, start, len)),
            _ => Ok(()),
        }
    }
}

impl Column {
    /// Appends the items of a list or the fields of a struct, whose type
    /// is the column's; `false`, with nothing appended, for any other cell.
    #[inline(never)]
    pub(super) fn push_nested(&mut self, cell: Cell<'_>) -> bool {
        match (self, cell) {
            (Column::List { offsets, items }, Cell::List(list)) => {
                list.iter().for_each(|cell| items.push_checked(cell));
                offsets.push(i32::try_from(items.len()).unwrap_or(i32::MAX));
            }
            (Column::Struct(fields), Cell::Struct(cell)) => {
                (fields.iter_mut().zip(cell.iter()))
                    .for_each(|((_, data), cell)| data.push_checked(cell));
            }
            _ => return false,
        }
        true
    }
}

impl Cell<'_> {
    /// The bytes a binary column stores for the cell.
    fn byte_len(&self) -> usize {
        match self {
            Cell::Binary(bytes) => bytes.len(),
            _ => 0,
        }
    }
}

#[cfg(test)]
mod tests;
