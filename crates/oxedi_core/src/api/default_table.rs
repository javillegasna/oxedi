//! The table a read gives when the caller names none.

use super::batches::innermost_envelope;
use crate::spec::Spec;

/// The table a read of `spec` gives when the caller names none: the one the
/// spec declares (`default_table`), else the automatic table of its innermost
/// envelope loop, one row per transaction in X12. `None` when the spec
/// declares none and derives no table for that loop, or has no such loop.
pub fn default_table(spec: &Spec) -> Option<&str> {
    if let Some(declared) = spec.default_table() {
        return Some(declared);
    }
    let name = spec.loop_name(innermost_envelope(spec)?);
    // A spec that cannot derive its automatic tables has none to give.
    let automatic = spec.automatic_tables().ok()?;
    let mut tables = automatic.iter();
    let of_the_loop = tables.find(|table| table.name == name && table.occurrence.is_none());
    of_the_loop.map(|table| table.name.as_str())
}
