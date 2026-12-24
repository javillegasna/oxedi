//! The table a reader shows when none is named (`default_table`), checked
//! against the tables of the spec.

use super::error::SpecError;
use crate::spec::{Spec, TableSet};

/// The `default_table`, which must name a table of `spec`: one it declares
/// or, looked up only when it declares none of that name, an automatic one.
pub(super) fn compile_default_table(
    spec: &Spec,
    raw: Option<String>,
) -> Result<Option<String>, SpecError> {
    let Some(table) = raw else {
        return Ok(None);
    };
    if spec.table(&table).is_some() {
        return Ok(Some(table));
    }
    let known = match spec.tables_of(TableSet::All) {
        Ok(every) if every.iter().any(|known| known.name == table) => return Ok(Some(table)),
        Ok(every) => every.iter().map(|known| known.name.clone()).collect(),
        Err(_) => spec.table_names(),
    };
    Err(SpecError::UnknownDefaultTable { table, known })
}
