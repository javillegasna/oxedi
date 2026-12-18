//! Why the automatic tables of a spec cannot be derived, where an automatic
//! name comes from, and the derivation whoever asks for every table hands
//! the spec.

use super::{Spec, TableDef};

/// Derives the automatic tables of a spec, in name order, linked after
/// [`Spec::tables`].
pub(crate) type Derive = fn(&Spec) -> Result<Vec<TableDef>, AutomaticTablesError>;

/// The loader's derivation of the automatic tables, which whoever asks for
/// every table hands the spec. Only the loader makes one, so a spec is never
/// handed another function, and a build that never asks for every table
/// holds no derivation.
#[derive(Debug, Clone, Copy)]
pub struct Derivation(pub(crate) Derive);

/// Where an automatic name comes from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DerivedFrom {
    /// The name of a loop.
    Loop {
        /// The loop's name.
        name: String,
    },
    /// An occurrence of a loop.
    Occurrence {
        /// The loop the occurrence sits in.
        loop_name: String,
        /// The occurrence's name.
        occurrence: String,
    },
    /// The block whose marked occurrences give a table.
    Block {
        /// The block's name.
        name: String,
    },
}

/// Why the automatic tables of a spec cannot be derived.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutomaticTablesError {
    /// A declared table takes the name of an automatic table.
    NameOfAutomaticTable {
        /// The declared table's name.
        name: String,
    },
    /// A declared table takes the name of the table the occurrences marked
    /// with a block give.
    NameOfBlockTable {
        /// The declared table's name.
        name: String,
        /// The block whose marked occurrences give the table.
        block: String,
    },
    /// An automatic table derives one column name twice.
    DerivedTwice {
        /// The automatic table.
        table: String,
        /// The name derived twice.
        name: String,
        /// Where it comes from first, in column order.
        first: Box<DerivedFrom>,
        /// Where it comes from again.
        second: Box<DerivedFrom>,
    },
    /// Two automatic tables take one name.
    TableNamedTwice {
        /// The name both take.
        name: String,
        /// Where the first table comes from, in derivation order.
        first: Box<DerivedFrom>,
        /// Where the second comes from.
        second: Box<DerivedFrom>,
    },
    /// A column of an automatic table is named like the reference column of
    /// a table above it.
    ReservedName {
        /// The automatic table.
        table: String,
        /// The column's name.
        column: String,
    },
}

impl std::error::Error for AutomaticTablesError {}
