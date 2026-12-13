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
