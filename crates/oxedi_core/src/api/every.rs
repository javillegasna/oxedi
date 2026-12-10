//! The `*` table: one row per file whose one column holds every table the
//! spec projects, `edges` included, each as the list of its rows.

use super::read::read_tables;
use crate::column::{NestedType, Tables};
use crate::document::Document;
use crate::mask::Mask;
use crate::spec::{NamedTablesError, ReservedTable, Spec, table_columns};

/// The name of the table.
pub const EVERY_TABLE: &str = ReservedTable::Every.name();

/// The name of its one column.
pub const TABLES_COLUMN: &str = "tables";

/// The type of the one column of the `*` table read with `spec`: a struct
/// with one field per table of the spec, in the spec's order, each a list of
/// structs with the table's columns. A mask hides values, not columns, so
/// the type is the same with one.
pub fn every_type(spec: &Spec) -> NestedType {
    let tables = spec.tables().iter();
    let columns = tables.map(|table| (table.name.clone(), table_columns(spec, table)));
    NestedType::of_tables(columns.collect())
}

/// Every table `spec` projects from `document`, in the spec's order, as one
/// row of the `*` table holds them ([`super::Nested::of_tables`]).
pub fn every_tables(
    spec: &Spec,
    document: &Document<'_>,
    mask: Option<&Mask>,
) -> Result<Tables, NamedTablesError> {
    let names: Vec<&str> = spec
        .tables()
        .iter()
        .map(|table| table.name.as_str())
        .collect();
    read_tables(document, spec, &names, mask)
}
