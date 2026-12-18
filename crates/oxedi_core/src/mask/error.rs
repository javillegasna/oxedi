//! The errors of building a [`Mask`](super::Mask), reading a date mode and
//! checking the columns a mask lists.

/// Why a mask or a date mode could not be built.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MaskError {
    /// The key is shorter than [`Mask::MIN_KEY`](super::Mask::MIN_KEY) bytes.
    ShortKey {
        /// The number of bytes given.
        length: usize,
    },
    /// The date mode is not `year`, `shift` or `keep`.
    UnknownDateMode {
        /// The text given.
        given: String,
    },
}

impl std::error::Error for MaskError {}

/// Why a table cannot have its columns listed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unlistable {
    /// The codes of each row decide what a mask does with its columns:
    /// `parties` and `party_ids`.
    ByRowCodes,
    /// The table holds the structure of the file: `edges`.
    Structure,
}

/// Why the columns a mask lists to show and to hide were refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColumnListError {
    /// The name has no dot between its table and its column.
    NoDot {
        /// The name as listed.
        name: String,
        /// The first column of the spec's tables, as `table.column`; `None`
        /// when no table has a column.
        example: Option<String>,
    },
    /// The spec has no table of that name.
    UnknownTable {
        /// The name as listed.
        name: String,
        /// The table it names.
        table: String,
        /// The tables of the spec a list can name.
        tables: Vec<String>,
    },
    /// The table cannot have its columns listed.
    Unlistable {
        /// The name as listed.
        name: String,
        /// The table it names.
        table: String,
        /// Why.
        why: Unlistable,
    },
    /// The table has no column of that name.
    UnknownColumn {
        /// The name as listed.
        name: String,
        /// The table it names.
        table: String,
        /// The column it names.
        column: String,
        /// The columns of the table, in the order the table holds them.
        columns: Vec<String>,
    },
    /// The name is in both lists.
    BothLists {
        /// The name as listed.
        name: String,
    },
}

impl std::error::Error for ColumnListError {}
