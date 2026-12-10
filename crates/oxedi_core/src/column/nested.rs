//! Nested columns: lists and structs over the core's columns, laid out the
//! way Arrow lays out its list and struct arrays. A nested column borrows
//! the columns it is made of, so building one copies no cell.

use super::{ColumnData, Table, Tables};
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

/// The rows of a nested column. A list or a struct row is never NULL; a
/// cell of a core column is NULL by the column's validity.
#[derive(Debug, Clone, PartialEq)]
pub enum Nested<'a> {
    /// The rows of a core column.
    Column(&'a ColumnData),
    /// Row `r` holds the child's rows `offsets[r]..offsets[r + 1]`.
    List {
        /// One more than the rows, starting at 0 and never decreasing; the
        /// last is the child's length.
        offsets: Vec<usize>,
        /// The items of every row, one after the other.
        child: Box<Nested<'a>>,
    },
    /// Row `r` of each field, in order; every field has `rows` rows.
    Struct {
        /// The rows of the struct, which a struct of no field still has.
        rows: usize,
        /// Each field's name and rows.
        fields: Vec<(&'a str, Nested<'a>)>,
    },
}

impl<'a> Nested<'a> {
    /// The number of rows.
    pub fn len(&self) -> usize {
        match self {
            Nested::Column(data) => data.len(),
            Nested::List { offsets, .. } => offsets.len().saturating_sub(1),
            Nested::Struct { rows, .. } => *rows,
        }
    }

    /// Whether there is no row.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// One row holding every table of `tables`: a struct with one field
    /// per table, in order, each the list of the table's rows as structs of
    /// its columns.
    pub fn of_tables(tables: &'a Tables) -> Nested<'a> {
        let fields = tables.iter().map(|table| (table.name(), rows_of(table)));
        Nested::Struct {
            rows: 1,
            fields: fields.collect(),
        }
    }
}

impl NestedType {
    /// The type [`Nested::of_tables`] gives tables of these columns: a
    /// struct of one list of row structs per table, in order.
    pub fn of_tables(tables: Vec<(String, Vec<(String, ColumnType)>)>) -> NestedType {
        let list = |(name, columns): (String, Vec<(String, ColumnType)>)| {
            let row = columns
                .into_iter()
                .map(|(column, kind)| (column, NestedType::Column(kind)));
            let row = NestedType::Struct(row.collect());
            (name, NestedType::List(Box::new(row)))
        };
        NestedType::Struct(tables.into_iter().map(list).collect())
    }
}

/// The one-row list of every row of `table`, each a struct of its columns.
fn rows_of(table: &Table) -> Nested<'_> {
    let columns = table.columns().iter();
    let fields = columns.map(|(name, data)| (name.as_str(), Nested::Column(data)));
    Nested::List {
        offsets: vec![0, table.len()],
        child: Box::new(Nested::Struct {
            rows: table.len(),
            fields: fields.collect(),
        }),
    }
}
