//! The table names a binding gives a meaning of its own, so no spec table may
//! take them.

/// A table name a binding reserves. A spec whose tables, written or derived
/// from its loops, would include one does not load; names are compared as
/// written, byte for byte, as every table name is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReservedTable {
    /// The diagnostics of a read.
    Diagnostics,
    /// The facts about the file a read parsed.
    File,
    /// One row per segment of the file.
    Segments,
    /// One row per piece of each segment's text.
    Elements,
    /// Every table at once.
    Every,
}

impl ReservedTable {
    /// Every reserved name, in the order the messages list them.
    pub const ALL: [ReservedTable; 5] = [
        ReservedTable::Diagnostics,
        ReservedTable::File,
        ReservedTable::Segments,
        ReservedTable::Elements,
        ReservedTable::Every,
    ];

    /// The name as a table is called by it.
    pub const fn name(self) -> &'static str {
        match self {
            ReservedTable::Diagnostics => "diagnostics",
            ReservedTable::File => "file",
            ReservedTable::Segments => "segments",
            ReservedTable::Elements => "elements",
            ReservedTable::Every => "*",
        }
    }

    /// The reserved table `name` is, if it is one.
    pub fn of(name: &str) -> Option<ReservedTable> {
        Self::ALL.into_iter().find(|table| table.name() == name)
    }
}

/// A reserved name that is no table read alone: a read of the whole file
/// gives what it names.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WholeRead {
    /// The diagnostics of the read.
    Diagnostics,
    /// Every table at once.
    Every,
}

impl WholeRead {
    /// The reserved table the name is.
    pub const fn table(self) -> ReservedTable {
        match self {
            WholeRead::Diagnostics => ReservedTable::Diagnostics,
            WholeRead::Every => ReservedTable::Every,
        }
    }
}

/// Why a name and a choice of segments are no table read alone.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableSourceError {
    /// A range of segments was given for a table that has no row per
    /// segment.
    NoRowPerSegment {
        /// The table as the caller named it.
        table: String,
    },
    /// The name is reserved for what a read of the whole file gives.
    WholeRead(WholeRead),
}

impl std::error::Error for TableSourceError {}

impl From<WholeRead> for TableSourceError {
    fn from(name: WholeRead) -> Self {
        TableSourceError::WholeRead(name)
    }
}
