//! The rows of the `edges` table: the stack of open instances, the table
//! whose loop and kind columns are coded, and the edge of each instance that
//! opens inside another. Also the tables the spec declares, whose `loop`
//! column, when they have one, codes loop names as the `edges` table does.

use std::sync::Arc;

use crate::column::{Coded, ColumnData, Table};
use crate::engine::Instance;
use crate::spec::{EdgeColumn, EdgeKind, LOOP_COLUMN, LoopId, Spec, TableDef, table_columns};

use super::Projector;

/// The open loop instances, outermost first, each as its loop and its 1-based
/// ordinal among the instances of its loop name. The engine closes instances
/// innermost first, so the top is always the instance a new one opens in.
#[derive(Debug, Clone, Default)]
pub(super) struct OpenInstances(Vec<(LoopId, usize)>);

impl OpenInstances {
    pub(super) fn push(&mut self, loop_id: LoopId, ordinal: usize) {
        self.0.push((loop_id, ordinal));
    }

    pub(super) fn pop(&mut self) {
        self.0.pop();
    }

    /// The innermost open instance, `None` at the root.
    pub(super) fn top(&self) -> Option<(LoopId, usize)> {
        self.0.last().copied()
    }

    /// The instance the innermost one opened in, `None` when fewer than
    /// two are open.
    pub(super) fn parent(&self) -> Option<(LoopId, usize)> {
        self.0.iter().rev().nth(1).copied()
    }

    pub(super) fn clear(&mut self) {
        self.0.clear();
    }
}

/// The names of `spec`'s loops by id, the texts a loop's code names.
pub(super) fn loop_names(spec: &Spec) -> Arc<[Box<[u8]>]> {
    spec.loops()
        .iter()
        .map(|def| Box::from(def.name.as_bytes()))
        .collect()
}

/// The empty table `def` declares, its `loop` column coded over `loops`
/// ([`loop_names`]) so a row names its anchor loop by its id.
pub(super) fn declared_table(spec: &Spec, def: &TableDef, loops: &Arc<[Box<[u8]>]>) -> Table {
    let columns = table_columns(spec, def).into_iter().map(|(name, kind)| {
        let data = if name == LOOP_COLUMN {
            ColumnData::coded(Arc::clone(loops))
        } else {
            ColumnData::new(kind)
        };
        (name, data)
    });
    Table::with_columns(def.name.clone(), columns)
}

/// The empty `edges` table named `name`. Its loop columns code each loop by
/// its id among `loops` ([`loop_names`]), and its kind column codes each
/// kind by [`EdgeKind::code`], so a row holds codes and integers only.
pub(super) fn edges_table(name: &str, loops: &Arc<[Box<[u8]>]>) -> Table {
    let kinds: Arc<[Box<[u8]>]> = EdgeKind::ALL
        .iter()
        .map(|kind| Box::from(kind.name().as_bytes()))
        .collect();
    let column = |column: EdgeColumn| {
        let data = match column {
            EdgeColumn::ChildLoop | EdgeColumn::ParentLoop => ColumnData::coded(Arc::clone(loops)),
            EdgeColumn::Kind => ColumnData::coded(Arc::clone(&kinds)),
            EdgeColumn::ChildOrdinal | EdgeColumn::ParentOrdinal => ColumnData::new(column.kind()),
        };
        (column.name().to_string(), data)
    };
    Table::with_columns(name, EdgeColumn::ALL.map(column))
}

/// A loop as its code in the `edges` table and in a `loop` column, its id.
pub(super) fn loop_code(loop_id: LoopId) -> Coded {
    u32::try_from(loop_id.index()).map_or(Coded::Null, Coded::Code)
}

/// An ordinal as a value of the table; an ordinal never passes `i64::MAX`,
/// since it counts instances held in memory.
fn ordinal(ordinal: usize) -> Coded {
    i64::try_from(ordinal).map_or(Coded::Null, Coded::Int64)
}

impl Projector<'_> {
    /// Appends the edge of `instance`, opened by segment `trigger` (0-based
    /// index), to the `edges` table when that table is kept and the instance
    /// opens inside another, then records the instance as open. The table
    /// was built from the projector's spec with one column per value, so the
    /// row fits when the events come from an engine over that spec; a row
    /// that does not is reported as dropped.
    pub(super) fn edge_opened(&mut self, instance: &Instance, trigger: usize) {
        let kept = self.edges.filter(|&index| self.tables[index].kept);
        if let (Some(index), Some((parent, parent_ordinal))) = (kept, self.open.top()) {
            let pushed = self.tables[index].table.push_coded(&[
                loop_code(instance.loop_id),
                ordinal(instance.ordinal_in_stream),
                loop_code(parent),
                ordinal(parent_ordinal),
                Coded::Code(EdgeKind::Nesting.code()),
            ]);
            if let Err(error) = pushed {
                self.report_row_dropped(error, trigger);
            }
        }
        self.open.push(instance.loop_id, instance.ordinal_in_stream);
    }
}
