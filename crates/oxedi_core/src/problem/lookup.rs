//! The text of a table, a column or a mask that cannot be found or built,
//! and of automatic tables that cannot be derived.

use std::fmt;

use super::text::render_names;
use crate::diagnostic::UnknownLevel;
use crate::mask::{ColumnListError, Mask, MaskError, Unlistable};
use crate::process::{ReadingError, TableReadError};
use crate::spec::{
    AutomaticTablesError, BatchLoopError, BatchesError, DerivedFrom, NamedTablesError,
    OtherTransaction, ReservedTable, TableSourceError, UnknownColumn, UnknownTable, WholeRead,
};
use crate::vocabulary::{DateMode, words_text};

impl fmt::Display for UnknownTable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "table {:?} is not a table of the spec; its tables are {}",
            self.name,
            render_names(&self.tables)
        )
    }
}

impl fmt::Display for ReadingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadingError::Document(error) => write!(f, "{error}"),
            ReadingError::Automatic(error) => write!(f, "{error}"),
        }
    }
}

impl fmt::Display for TableReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TableReadError::Named(error) => write!(f, "{error}"),
            TableReadError::Row(error) => write!(f, "{error}"),
        }
    }
}

impl fmt::Display for TableSourceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (name, what) = match self {
            TableSourceError::NoRowPerSegment { table } => {
                return write!(
                    f,
                    "a range of segments was given for table {table:?}, which has no row per \
                     segment; give a range only for table {:?} or {:?}",
                    ReservedTable::Segments.name(),
                    ReservedTable::Elements.name()
                );
            }
            TableSourceError::WholeRead(name @ WholeRead::Diagnostics) => {
                (name, "the diagnostics of a read")
            }
            TableSourceError::WholeRead(name @ WholeRead::Every) => (name, "every table at once"),
        };
        write!(
            f,
            "table {:?} is not read alone: the name stands for {what}, which a read of the \
             whole file gives; read the whole file",
            name.table().name()
        )
    }
}

impl fmt::Display for NamedTablesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NamedTablesError::Unknown(error) => write!(f, "{error}"),
            NamedTablesError::Automatic(error) => write!(f, "{error}"),
        }
    }
}

impl fmt::Display for AutomaticTablesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AutomaticTablesError::NameOfAutomaticTable { name } => write!(
                f,
                "table {name:?}: the name {name:?} is taken by an automatic table, which each loop that repeats and each segment that repeats inside a loop gets; choose another name"
            ),
            AutomaticTablesError::NameOfBlockTable { name, block } => write!(
                f,
                "table {name:?}: the name {name:?} is taken by the automatic table the occurrences marked as block {block:?} give; choose another name"
            ),
            AutomaticTablesError::DerivedTwice {
                table,
                name,
                first,
                second,
            } => write!(
                f,
                "automatic table {table:?} column {name:?}: the automatic name {name:?} is derived from {first} and from {second}; rename one of them"
            ),
            AutomaticTablesError::TableNamedTwice {
                name,
                first,
                second,
            } => write!(
                f,
                "automatic table {name:?}: the table name {name:?} is derived from {first} and from {second}; rename one of them"
            ),
            AutomaticTablesError::ReservedName { table, column } => write!(
                f,
                "automatic table {table:?} column {column:?}: the name {column:?} is taken by the reference column of a table above; rename the occurrence or the loop it comes from"
            ),
        }
    }
}

impl fmt::Display for DerivedFrom {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DerivedFrom::Loop { name } => write!(f, "loop {name:?}"),
            DerivedFrom::Occurrence {
                loop_name,
                occurrence,
            } => write!(f, "occurrence {occurrence:?} of loop {loop_name:?}"),
            DerivedFrom::Block { name } => write!(f, "the occurrences marked as block {name:?}"),
        }
    }
}

impl fmt::Display for UnknownColumn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "table {:?} has no column {:?} in the spec; its columns are {}",
            self.table,
            self.column,
            render_names(&self.columns)
        )
    }
}

impl fmt::Display for OtherTransaction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (declares, is) = if self.version_shared {
            ("a version both transaction sets have", "transaction set")
        } else {
            ("no version the spec covers", "transaction set or guide")
        };
        write!(
            f,
            "segment #{} {} holds {:?}, not a code the spec reads there ({}), and the file \
             declares {declares} at {} ({}): it is another {is} than the spec reads; read it \
             with a spec of its own",
            self.segment,
            self.at,
            self.found,
            render_names(&self.codes),
            self.version_at,
            render_names(&self.versions)
        )
    }
}

impl fmt::Display for BatchLoopError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BatchLoopError::Unknown { by, loops } => write!(
                f,
                "by {by:?}: the spec has no such loop; its loops are {}",
                loops.join(", ")
            ),
            BatchLoopError::NoEnvelope => f.write_str(
                "the spec has no envelope loop (a loop whose end segment checks it) to cut \
                 batches at; name a loop",
            ),
        }
    }
}

impl fmt::Display for BatchesError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BatchesError::Delimiters(error) => write!(f, "{error}"),
            BatchesError::Loop(error) => write!(f, "{error}"),
            BatchesError::Automatic(error) => write!(f, "{error}"),
        }
    }
}

impl fmt::Display for UnknownLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "level must be 1, 2 or 3, got {}", self.number)
    }
}

impl fmt::Display for MaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MaskError::ShortKey { length } => write!(
                f,
                "the mask key must be at least {} bytes long; got {length}",
                Mask::MIN_KEY
            ),
            MaskError::UnknownDateMode { given } => write!(
                f,
                "the mask date mode must be {}; got {given:?}",
                words_text::<DateMode>()
            ),
        }
    }
}

impl fmt::Display for Unlistable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Unlistable::ByRowCodes => {
                "the codes of each row decide what a mask does with its columns"
            }
            Unlistable::Structure => "it holds the structure of the file, not its data",
        })
    }
}

impl fmt::Display for ColumnListError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColumnListError::NoDot { name, example } => {
                write!(f, "mask column {name:?} is not written as table.column")?;
                match example {
                    Some(example) => {
                        write!(f, "; write its table, a dot and its column, as {example:?}")
                    }
                    None => f.write_str("; the spec has no table with a column to list"),
                }
            }
            ColumnListError::UnknownTable {
                name,
                table,
                tables,
            } => write!(
                f,
                "mask column {name:?}: the spec has no table {table:?}; name one of its tables: {}",
                render_names(tables)
            ),
            ColumnListError::Unlistable { name, table, why } => write!(
                f,
                "mask column {name:?}: table {table:?} cannot be listed, as {why}; list a column of a declared or automatic table"
            ),
            ColumnListError::UnknownColumn {
                name,
                table,
                column,
                columns,
            } => write!(
                f,
                "mask column {name:?}: table {table:?} has no column {column:?}; name one of its columns: {}",
                render_names(columns)
            ),
            ColumnListError::BothLists { name } => write!(
                f,
                "mask column {name:?} is listed both to show and to hide; keep it in one list"
            ),
        }
    }
}
