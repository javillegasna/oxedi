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
    /// Every table at once.
    Every,
}

impl ReservedTable {
    /// Every reserved name, in the order the messages list them.
    pub const ALL: [ReservedTable; 4] = [
        ReservedTable::Diagnostics,
        ReservedTable::File,
        ReservedTable::Segments,
        ReservedTable::Every,
    ];

    /// The name as a table is called by it.
    pub const fn name(self) -> &'static str {
        match self {
            ReservedTable::Diagnostics => "diagnostics",
            ReservedTable::File => "file",
            ReservedTable::Segments => "segments",
            ReservedTable::Every => "*",
        }
    }

    /// Whether a table of this name exists today; `*` is reserved before the
    /// table it will name.
    pub const fn has_table(self) -> bool {
        !matches!(self, ReservedTable::Every)
    }

    /// The reserved table `name` is, if it is one.
    pub fn of(name: &str) -> Option<ReservedTable> {
        Self::ALL.into_iter().find(|table| table.name() == name)
    }
}
