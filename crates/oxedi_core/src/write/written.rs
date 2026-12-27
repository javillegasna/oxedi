//! The tables one write reads, declared or automatic by the names given,
//! and the check of the rows given for the envelope loops.

use crate::column::{Table, Tables};
use crate::spec::{
    AutomaticTablesError, LoopId, ReadIndex, Spec, TableDef, TableKind, TableSet, UnknownTable,
};
use crate::spec_load::derivation;

use super::data::Data;
use super::finding::{Finding, WriteError};

/// The tables one write reads. An index is a table's position in
/// [`Spec::tables_of`], the same whichever set it belongs to.
#[derive(Debug, Clone, Copy)]
pub(super) struct WrittenTables<'s> {
    pub(super) spec: &'s Spec,
    /// The kind of the tables read; `edges` is read with either.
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

    /// The automatic tables of `spec`.
    pub(super) fn automatic(spec: &'s Spec) -> Result<Self, AutomaticTablesError> {
        Ok(WrittenTables {
            spec,
            kind: TableKind::Automatic,
            all: spec.tables_with(TableSet::All, derivation())?,
            reads: spec.automatic_reads(derivation())?,
        })
    }

    /// The set read when no table names one: the declared tables if the spec
    /// has any, else the automatic ones.
    pub(super) fn unnamed(spec: &'s Spec) -> Result<Self, AutomaticTablesError> {
        if (spec.tables().iter()).any(|table| table.kind == TableKind::Declared) {
            return Ok(Self::declared(spec));
        }
        Self::automatic(spec)
    }

    /// The set the names of `tables` belong to; a table of each is refused.
    /// With only `edges` or no table, the one [`WrittenTables::unnamed`] gives.
    pub(super) fn of(spec: &'s Spec, tables: &Tables) -> Result<Self, WriteError> {
        let first = |wanted: &[TableKind]| {
            let is_wanted = |table: &&Table| {
                kind_of(spec, table.name()).is_some_and(|kind| wanted.contains(&kind))
            };
            tables.iter().find(is_wanted).map(Table::name)
        };
        let declared = first(&[TableKind::Declared]);
        let automatic = first(&[TableKind::Automatic]);
        if let (Some(declared), Some(automatic)) = (declared, automatic) {
            return Err(WriteError::MixedTables {
                declared: declared.to_owned(),
                automatic: automatic.to_owned(),
            });
        }
        let parties = first(&[TableKind::Parties, TableKind::PartyIds]);
        if declared.is_some() {
            return Ok(Self::declared(spec));
        }
        if automatic.or(parties).is_none() {
            return Ok(Self::unnamed(spec).unwrap_or_else(|_| Self::declared(spec)));
        }
        Ok(Self::automatic(spec).unwrap_or_else(|_| Self::declared(spec)))
    }

    /// Every table an index may name, those of the other set included, which
    /// hold no rows.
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

    /// Whether a given table is read; a party table repeats values the table
    /// of its loop holds, so it is not.
    pub(super) fn reads(&self, def: &TableDef) -> bool {
        def.kind == self.kind || def.kind == TableKind::Edges
    }

    /// Checks that the spec has a table `name`, once [`WrittenTables::of`]
    /// refused a mix; the error lists the tables of this set.
    pub(super) fn require(&self, name: &str) -> Result<(), UnknownTable> {
        if kind_of(self.spec, name).is_some() {
            return Ok(());
        }
        let read = self.all.iter().filter(|def| self.reads(def));
        Err(UnknownTable {
            name: name.to_owned(),
            tables: read.map(|def| def.name.clone()).collect(),
        })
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

    /// Reports each automatic table on an envelope loop that has no rows, and
    /// refuses more than one row of the outermost, the interchange.
    pub(super) fn check_envelopes(
        self,
        data: &[Data<'_>],
        findings: &mut Vec<Finding>,
    ) -> Result<(), WriteError> {
        if self.kind != TableKind::Automatic {
            return Ok(());
        }
        for (index, def) in self.iter().filter(|(_, def)| self.on_envelope(def)) {
            let table = def.name.clone();
            match data.get(index).map_or(0, |data| data.rows) {
                0 => findings.push(Finding::NoEnvelopeRow { table }),
                rows if rows > 1 && def.parent.is_none() => {
                    return Err(WriteError::SeveralInterchanges { table, rows });
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// Whether the rows of `def` are the instances of an envelope loop.
    fn on_envelope(&self, def: &TableDef) -> bool {
        let controlled = |&id: &LoopId| self.spec.get(id).control.is_some();
        def.segment.is_none() && def.loops.iter().any(controlled)
    }
}

/// The kind of the table `name`, declared or automatic; the automatic tables
/// are derived only for a name the spec does not declare.
fn kind_of(spec: &Spec, name: &str) -> Option<TableKind> {
    let declared = spec.table(name);
    let found = declared.or_else(|| spec.table_in(TableSet::All, name).ok().flatten());
    found.map(|def| def.kind)
}
