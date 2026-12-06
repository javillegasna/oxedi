//! The `edges` table, whose loop and kind columns are coded.

use std::sync::Arc;

use crate::column::{ColumnData, Table};
use crate::spec::{EdgeColumn, EdgeKind, Spec};

/// The empty `edges` table named `name`. Its loop columns code each loop by
/// its id among the names of `spec`'s loops, and its kind column codes each
/// kind by [`EdgeKind::code`], so a row holds codes and integers only.
pub(super) fn edges_table(spec: &Spec, name: &str) -> Table {
    let loops: Arc<[Box<[u8]>]> = spec
        .loops()
        .iter()
        .map(|def| Box::from(def.name.as_bytes()))
        .collect();
    let kinds: Arc<[Box<[u8]>]> = EdgeKind::ALL
        .iter()
        .map(|kind| Box::from(kind.name().as_bytes()))
        .collect();
    let column = |column: EdgeColumn| {
        let data = match column {
            EdgeColumn::ChildLoop | EdgeColumn::ParentLoop => ColumnData::coded(Arc::clone(&loops)),
            EdgeColumn::Kind => ColumnData::coded(Arc::clone(&kinds)),
            EdgeColumn::ChildOrdinal | EdgeColumn::ParentOrdinal => ColumnData::new(column.kind()),
        };
        (column.name().to_string(), data)
    };
    Table::with_columns(name, EdgeColumn::ALL.map(column))
}
