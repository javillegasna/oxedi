//! The table a reader shows when none is named (`default_table`), checked
//! against the tables of the spec.

use super::error::SpecError;
use crate::spec::Spec;

/// The `default_table`, which must name a table of `spec`.
pub(super) fn compile_default_table(
    spec: &Spec,
    raw: Option<String>,
) -> Result<Option<String>, SpecError> {
    match raw {
        Some(table) if spec.table(&table).is_none() => Err(SpecError::UnknownDefaultTable {
            table,
            known: spec.table_names(),
        }),
        raw => Ok(raw),
    }
}
