//! Every table of a spec: the methods that derive its automatic tables with
//! the loader's derivation, the only one a spec is handed.

use super::derive::automatic_tables;
use crate::spec::{AutomaticTablesError, Derivation, Spec, TableDef, TableSet};

/// The loader's derivation of the automatic tables, for the entries that
/// read every table.
pub fn derivation() -> Derivation {
    Derivation(automatic_tables)
}

impl Spec {
    /// The tables of `set`: [`Spec::tables`], then for [`TableSet::All`] the
    /// automatic tables, derived the first time they are asked for; a table's
    /// index is the same in either set. Why they cannot be derived is an
    /// [`AutomaticTablesError`].
    pub fn tables_of(&self, set: TableSet) -> Result<&[TableDef], AutomaticTablesError> {
        self.tables_with(set, derivation())
    }

    /// The automatic tables, in name order, as [`Spec::tables_of`] derives
    /// them.
    pub fn automatic_tables(&self) -> Result<&[TableDef], AutomaticTablesError> {
        let every = self.tables_of(TableSet::All)?;
        Ok(every.get(self.tables().len()..).unwrap_or_default())
    }

    /// A table of `set` by name, as [`Spec::tables_of`] gives them.
    pub fn table_in(
        &self,
        set: TableSet,
        name: &str,
    ) -> Result<Option<&TableDef>, AutomaticTablesError> {
        let tables = self.tables_of(set)?;
        Ok(tables.iter().find(|table| table.name == name))
    }
}
