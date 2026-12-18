//! The `parties` table as a reading builds it: empty, with its columns.

use crate::column::{ColumnData, Table};
use crate::spec::PartyColumn;

/// The empty `parties` table named `name`.
pub(super) fn parties_table(name: &str) -> Table {
    let column = |column: PartyColumn| (column.name().to_string(), ColumnData::new(column.kind()));
    Table::with_columns(name, PartyColumn::ALL.map(column))
}
