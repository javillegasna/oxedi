//! The `*` table: one row per file whose one column holds every table the
//! spec projects, `edges` included, each as the list of its rows.

use crate::column::{NestedType, RowError, Tables};
use crate::document::Document;
use crate::mask::Mask;
use crate::process::Processor;
use crate::spec::{ReservedTable, Spec, table_columns};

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
/// row of the `*` table holds them: the rows of a full read, with every
/// coded column spelled out as binary. Fails only when a coded column's
/// texts would take its binary column past what `i32` offsets address.
pub fn every_tables(
    spec: &Spec,
    document: &Document<'_>,
    mask: Option<&Mask>,
) -> Result<Tables, RowError> {
    // The diagnostics are the `diagnostics` table's, not a field of `*`.
    let (mut tables, _) = Processor::run(spec, document, mask);
    tables.spell_out()?;
    Ok(tables)
}
