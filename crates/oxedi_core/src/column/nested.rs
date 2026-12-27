//! The type of a nested column: lists and structs over the core's column
//! types, as Arrow types its list and struct arrays.

use std::fmt;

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

    /// The type of a list of `item`s.
    pub fn list_of(item: impl Into<NestedType>) -> NestedType {
        NestedType::List(Box::new(item.into()))
    }
}

impl From<ColumnType> for NestedType {
    fn from(kind: ColumnType) -> NestedType {
        NestedType::Column(kind)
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
