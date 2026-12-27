//! The tables one write reads, and what the writer asks of them by index.

use crate::spec::{LoopId, ReadIndex, Spec, TableDef, TableKind};

/// The tables one write reads. An index is a table's position in
/// [`Spec::tables`].
#[derive(Debug, Clone, Copy)]
pub(super) struct WrittenTables<'s> {
    pub(super) spec: &'s Spec,
    /// The kind of the tables read; `edges` is read with them.
    kind: TableKind,
    all: &'s [TableDef],
    reads: &'s ReadIndex,
}

impl<'s> WrittenTables<'s> {
    /// The declared tables of `spec`.
    pub(super) fn declared(spec: &'s Spec) -> Self {
        WrittenTables {
            spec,
            kind: TableKind::Declared,
            all: spec.tables(),
            reads: spec.reads(),
        }
    }

    /// Every table an index may name, `edges` included.
    pub(super) fn all(&self) -> &'s [TableDef] {
        self.all
    }

    pub(super) fn get(&self, table: usize) -> Option<&'s TableDef> {
        self.all.get(table)
    }

    /// The tables whose rows are written, each with its index.
    pub(super) fn iter(self) -> impl Iterator<Item = (usize, &'s TableDef)> {
        (self.all.iter().enumerate()).filter(move |(_, def)| def.kind == self.kind)
    }

    /// The table whose rows are the instances of loop `id`.
    pub(super) fn anchored(&self, id: LoopId) -> Option<usize> {
        self.reads.anchored(id)
    }

    /// The name of a table; empty for an index that is no table.
    pub(super) fn name(&self, table: usize) -> String {
        self.get(table)
            .map(|def| def.name.clone())
            .unwrap_or_default()
    }

    /// The name of the column that refers to a table's rows; empty for an
    /// index that is no table.
    pub(super) fn reference(&self, table: usize) -> String {
        self.get(table)
            .map(|def| def.reference.clone())
            .unwrap_or_default()
    }

    /// The name of a column; empty for an index that is no column.
    pub(super) fn column_name(&self, table: usize, column: usize) -> String {
        self.get(table)
            .and_then(|def| def.columns.get(column))
            .map(|(name, _)| name.clone())
            .unwrap_or_default()
    }
}
