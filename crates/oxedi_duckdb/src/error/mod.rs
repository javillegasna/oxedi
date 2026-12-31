//! The errors `read_x12` reports. Each message names the rule that failed,
//! where it failed (the parameter, or the file, table, column and row) and
//! the offending value.

use std::fmt;

use oxedi_core::api::{
    ColumnListError, DocumentError, Identity, MaskError, NestedType, OtherTransaction,
    ReservedTable, UnknownBuiltin, UnknownTable,
};

use crate::builtins::LookupError;
use crate::copy::DelimitersError;
use crate::packages::PackagesError;

/// The name every message starts with, as DuckDB shows it to the user.
pub const FUNCTION: &str = "read_x12";

/// The other name the function is registered under, with the same result.
pub const ALIAS: &str = "read_835";

/// The reserved tables `table_name` may name, quoted and joined as a
/// sentence: `"a", "b" or "c"`.
fn reserved_tables() -> String {
    let names: Vec<String> = (ReservedTable::ALL.into_iter())
        .map(|table| format!("{:?}", table.name()))
        .collect();
    match names.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} or {last}", rest.join(", ")),
        _ => names.join(""),
    }
}

/// Why `read_x12` could not bind or scan.
#[derive(Debug)]
pub enum ReadError {
    /// The path argument is neither a string nor a list of strings.
    PathType {
        /// The DuckDB type of the argument.
        found: String,
    },
    /// The path argument, or one entry of the list, is NULL.
    NullPath {
        /// The 1-based position in the list, or `None` for a single path.
        position: Option<usize>,
    },
    /// The list of paths is empty.
    EmptyPathList,
    /// The `packages` given do not make a stack, or are given with
    /// `version`.
    Packages {
        /// What failed, with its own message.
        source: PackagesError,
    },
    /// A named parameter that has no NULL meaning was given as NULL.
    NullOption {
        /// The parameter's name.
        name: &'static str,
    },
    /// A text parameter received a table macro's parameter, which DuckDB
    /// passed as the parameter's qualified name instead of a value.
    MacroParameter {
        /// The `read_x12` parameter.
        name: &'static str,
        /// The macro parameter forwarded to it, when its name can be told
        /// from the macro's.
        parameter: Option<String>,
        /// The text DuckDB passed.
        value: String,
    },
    /// `mask_key` or `mask_dates` does not build a mask.
    Mask {
        /// The `read_x12` parameter at fault.
        name: &'static str,
        /// The core's error.
        source: MaskError,
    },
    /// `delimiters` gives no delimiters.
    Delimiters(DelimitersError),
    /// `mask_dates` was given without `mask_key`, so there is nothing to
    /// choose the date mode of.
    MaskDatesWithoutKey {
        /// The mode given.
        dates: String,
    },
    /// `mask_show` or `mask_hide` was given without `mask_key`, so there is
    /// no mask to list columns of.
    MaskColumnsWithoutKey {
        /// The `read_x12` parameter given.
        name: &'static str,
    },
    /// One column of `mask_show` or `mask_hide` is NULL.
    NullMaskColumn {
        /// The `read_x12` parameter.
        name: &'static str,
        /// The 1-based position in the list.
        position: usize,
    },
    /// `mask_show` or `mask_hide` lists a name the spec of the call refuses.
    MaskColumns {
        /// The core's error.
        source: ColumnListError,
    },
    /// `segment_range` is not a STRUCT of a first segment and a count.
    SegmentRange {
        /// The value given, with its type.
        given: String,
    },
    /// `segment_range` was given for a table that has no row per segment.
    SegmentRangeTable {
        /// The table the call reads.
        table: String,
    },
    /// `table_name` names no table of the spec.
    UnknownTable {
        /// The core's account of the name given and the tables there are.
        source: UnknownTable,
    },
    /// `table_name` was not given and the spec has no default table among
    /// the tables read: it declares none, and its transactions' is not one.
    NoDefaultTable {
        /// The tables of the spec, in its order.
        tables: Vec<String>,
    },
    /// `transaction`, `version` and `guide` name no built-in spec.
    UnknownBuiltin {
        /// The core's account of the one given and the ones there are.
        source: UnknownBuiltin,
    },
    /// A glob pattern was given while the caller's `enable_external_access`
    /// is off, so it may not be expanded.
    PatternWithoutExternalAccess {
        /// The pattern as given.
        pattern: String,
    },
    /// A glob pattern was given to the DuckDB-WASM build, whose file system
    /// cannot list the files a page registered.
    PatternInWasm {
        /// The pattern as given.
        pattern: String,
    },
    /// A glob pattern matched no file.
    NoFiles {
        /// The pattern as given.
        pattern: String,
    },
    /// DuckDB could not expand a glob pattern.
    Glob {
        /// The pattern as given.
        pattern: String,
        /// DuckDB's message.
        message: String,
    },
    /// DuckDB's file system could not open a file.
    Open {
        /// The path as given or expanded.
        file: String,
        /// DuckDB's message.
        message: String,
    },
    /// DuckDB's file system failed while reading a file.
    Read {
        /// The path as given or expanded.
        file: String,
        /// DuckDB's message.
        message: String,
    },
    /// The file is not an X12 interchange the core can index.
    Parse {
        /// The path as given or expanded.
        file: String,
        /// The core's error.
        source: DocumentError,
    },
    /// A text cell is not valid UTF-8, so it cannot be a VARCHAR.
    InvalidUtf8 {
        /// The path as given or expanded.
        file: String,
        /// The table read.
        table: String,
        /// The column of the cell.
        column: String,
        /// The value of the table's `row` column for the cell's row, the
        /// 1-based ordinal of its loop instance, when the table has one.
        row: Option<i64>,
        /// The 0-based position of the cell's row in the file's table.
        index: usize,
        /// The cell's bytes.
        bytes: Vec<u8>,
    },
    /// A file is a transaction set the spec the query was bound with does
    /// not read.
    OtherTransaction {
        /// The path as given or expanded.
        file: String,
        /// The core's refusal, naming the header and its code; boxed, as it
        /// is larger than every other variant.
        source: Box<OtherTransaction>,
    },
    /// The spec a file selected projects the table with other columns than
    /// the ones bound.
    SchemaMismatch {
        /// The path as given or expanded.
        file: String,
        /// The table read.
        table: String,
        /// The guide and version of the spec the file selected.
        declared: Box<Identity<'static>>,
        /// The guide and version of the spec the columns were bound with.
        bound: Box<Identity<'static>>,
    },
    /// A column type of the core has no DuckDB type here.
    UnsupportedType {
        /// The table read.
        table: String,
        /// The column.
        column: String,
        /// The core's type.
        kind: NestedType,
    },
    /// Something that should not happen: a panic caught before it could
    /// cross into DuckDB, or a handle or state DuckDB did not provide.
    Internal {
        /// What went wrong.
        message: String,
    },
}

/// DuckDB's reserved keywords (`duckdb_keywords()` with category `reserved`),
/// which cannot be written as a bare identifier.
const RESERVED_KEYWORDS: &[&str] = &[
    "all",
    "analyse",
    "analyze",
    "and",
    "any",
    "array",
    "as",
    "asc",
    "asymmetric",
    "both",
    "case",
    "cast",
    "check",
    "collate",
    "column",
    "constraint",
    "create",
    "default",
    "deferrable",
    "desc",
    "describe",
    "distinct",
    "do",
    "else",
    "end",
    "except",
    "false",
    "fetch",
    "for",
    "foreign",
    "from",
    "group",
    "having",
    "in",
    "initially",
    "intersect",
    "into",
    "lambda",
    "lateral",
    "leading",
    "limit",
    "not",
    "null",
    "offset",
    "on",
    "only",
    "or",
    "order",
    "pivot",
    "pivot_longer",
    "pivot_wider",
    "placing",
    "primary",
    "qualify",
    "references",
    "returning",
    "select",
    "show",
    "some",
    "summarize",
    "symmetric",
    "table",
    "then",
    "to",
    "trailing",
    "true",
    "union",
    "unique",
    "unpivot",
    "using",
    "variadic",
    "when",
    "where",
    "window",
    "with",
];

/// The SQL spelling of an identifier: as is when it is a plain lowercase name
/// that is not a reserved keyword, otherwise in double quotes with inner
/// double quotes doubled.
pub(crate) fn identifier(name: &str) -> String {
    let mut chars = name.chars();
    let plain = chars
        .next()
        .is_some_and(|first| first.is_ascii_lowercase() || first == '_')
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_');
    if plain && !RESERVED_KEYWORDS.contains(&name) {
        name.to_owned()
    } else {
        format!("\"{}\"", name.replace('"', "\"\""))
    }
}

/// How an error about a forwarded macro parameter names it: what the macro
/// passed, and what to write instead of `:=`. Without a name the hint says
/// to write the parameter itself.
pub(crate) fn macro_hint(parameter: Option<&str>, value: &str) -> (String, String) {
    match parameter {
        Some(name) => (
            format!("its parameter {name:?} as {value:?}"),
            identifier(name),
        ),
        None => (
            format!("a parameter as {value:?}"),
            "<the parameter>".to_owned(),
        ),
    }
}

impl ReadError {
    /// An error about an item of a list as one about the row that holds it:
    /// `row_of` gives, for an item's position, the row's position and the
    /// value of its `row` column.
    pub(crate) fn in_row(mut self, row_of: impl Fn(usize) -> (usize, Option<i64>)) -> ReadError {
        if let ReadError::InvalidUtf8 { row, index, .. } = &mut self {
            (*index, *row) = row_of(*index);
        }
        self
    }
}

impl From<PackagesError> for ReadError {
    fn from(source: PackagesError) -> ReadError {
        ReadError::Packages { source }
    }
}

impl From<LookupError> for ReadError {
    fn from(error: LookupError) -> ReadError {
        match error.split() {
            Ok(source) => ReadError::UnknownBuiltin { source },
            Err(message) => ReadError::Internal { message },
        }
    }
}

impl From<UnknownTable> for ReadError {
    fn from(source: UnknownTable) -> ReadError {
        ReadError::UnknownTable { source }
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::PathType { found } => write!(
                f,
                "{FUNCTION}: the path must be a VARCHAR or a list of VARCHAR; found {found}"
            ),
            ReadError::NullPath { position: None } => {
                write!(f, "{FUNCTION}: the path must not be NULL")
            }
            ReadError::NullPath {
                position: Some(position),
            } => write!(
                f,
                "{FUNCTION}: every path of the list must be a string; path {position} is NULL"
            ),
            ReadError::EmptyPathList => {
                write!(f, "{FUNCTION}: the list of paths must not be empty")
            }
            ReadError::Packages { source } => write!(f, "{FUNCTION}: {source}"),
            ReadError::NullOption { name: "mask_key" } => write!(
                f,
                "{FUNCTION}: mask_key must not be NULL; leave it out to read without masking, \
                 or give a key of at least 16 bytes (a NULL often means a variable is not set)"
            ),
            ReadError::NullOption { name } => write!(
                f,
                "{FUNCTION}: {name} must not be NULL; leave it out to use its default"
            ),
            ReadError::MacroParameter {
                name,
                parameter,
                value,
            } => {
                let (passed, written) = macro_hint(parameter.as_deref(), value);
                write!(
                    f,
                    "{FUNCTION}: {name} must be a constant string; a table macro passed \
                     {passed}; this DuckDB version does not substitute a macro parameter given with := or \
                     =>, so write {name} = {written}"
                )
            }
            ReadError::Mask { name, source } => write!(f, "{FUNCTION}: {name}: {source}"),
            ReadError::Delimiters(source) => write!(f, "{FUNCTION}: {source}"),
            ReadError::MaskDatesWithoutKey { dates } => write!(
                f,
                "{FUNCTION}: mask_dates {dates:?} was given without mask_key; mask_dates only \
                 chooses how a mask treats dates, so give mask_key as well"
            ),
            ReadError::MaskColumnsWithoutKey { name } => write!(
                f,
                "{FUNCTION}: {name} was given without mask_key; {name} only lists columns of a \
                 mask, so give mask_key as well"
            ),
            ReadError::NullMaskColumn { name, position } => write!(
                f,
                "{FUNCTION}: every column of {name} must be a string; column {position} is \
                 NULL; remove it or name a column as table.column"
            ),
            ReadError::MaskColumns { source } => write!(f, "{FUNCTION}: {source}"),
            ReadError::SegmentRange { given } => write!(
                f,
                "{FUNCTION}: segment_range is {given}, which names no range of segments; give \
                 the 0-based index of the first segment and how many to read, each a whole \
                 number from 0 to 4294967295, as segment_range := {{'first': 24, 'count': 1}}"
            ),
            ReadError::SegmentRangeTable { table } => write!(
                f,
                "{FUNCTION}: segment_range chooses segments, and the table {table:?} has no row \
                 per segment; give it with table_name := 'segments' or 'elements', or leave it \
                 out and filter the rows with WHERE"
            ),
            ReadError::UnknownTable { source } => write!(
                f,
                "{FUNCTION}: {source}; table_name may also be {}",
                reserved_tables()
            ),
            ReadError::NoDefaultTable { tables } => write!(
                f,
                "{FUNCTION}: the spec declares no default table and none of its tables is the one \
                 of its transactions, so table_name must name one; its tables are {}; \
                 table_name may also be {}",
                (tables.iter().map(|table| format!("{table:?}")))
                    .collect::<Vec<_>>()
                    .join(", "),
                reserved_tables()
            ),
            ReadError::UnknownBuiltin { source } => write!(f, "{FUNCTION}: {source}"),
            ReadError::PatternWithoutExternalAccess { pattern } => write!(
                f,
                "{FUNCTION}: the pattern {pattern:?} cannot be expanded while \
                 enable_external_access is false; list the files instead"
            ),
            ReadError::PatternInWasm { pattern } => write!(
                f,
                "{FUNCTION}: the pattern {pattern:?} is not expanded in DuckDB-WASM, whose file \
                 system cannot list the files a page registered; list the files instead"
            ),
            ReadError::NoFiles { pattern } => {
                write!(f, "{FUNCTION}: no file matches the pattern {pattern:?}")
            }
            ReadError::Glob { pattern, message } => write!(
                f,
                "{FUNCTION}: the pattern {pattern:?} could not be expanded: {message}"
            ),
            ReadError::Open { file, message } => {
                write!(f, "{FUNCTION}: {file:?} could not be opened: {message}")
            }
            ReadError::Read { file, message } => {
                write!(f, "{FUNCTION}: {file:?} could not be read: {message}")
            }
            ReadError::Parse { file, source } => {
                write!(
                    f,
                    "{FUNCTION}: {file:?} is not an X12 interchange: {source}"
                )
            }
            ReadError::InvalidUtf8 {
                file,
                table,
                column,
                row,
                index,
                bytes,
            } => write!(
                f,
                "{FUNCTION}: {file:?}, table {table:?}, column {column:?}, {}: \
                 a VARCHAR must be valid UTF-8; found b\"{}\"; \
                 pass binary := true to read text columns as BLOB",
                match row {
                    Some(row) => format!("\"row\" {row}"),
                    None => format!("row index {index}"),
                },
                bytes.escape_ascii()
            ),
            ReadError::OtherTransaction { file, source } => write!(
                f,
                "{FUNCTION}: {file:?}: {source}, or leave it out of the paths"
            ),
            ReadError::SchemaMismatch {
                file,
                table,
                declared,
                bound,
            } => write!(
                f,
                "{FUNCTION}: {file:?} declares guide {} (version {}), whose table {table:?} has \
                 other columns than guide {} (version {}), which the query was bound with; \
                 pass guide := '{}' to read such files on their own",
                declared.guide,
                declared.version.text(),
                bound.guide,
                bound.version.text(),
                declared.guide
            ),
            ReadError::UnsupportedType {
                table,
                column,
                kind,
            } => write!(
                f,
                "{FUNCTION}: table {table:?}, column {column:?}: the core type {kind} has no DuckDB type"
            ),
            ReadError::Internal { message } => {
                write!(f, "{FUNCTION}: internal error: {message}")
            }
        }
    }
}

impl std::error::Error for ReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // `Parse`, `Mask`, `MaskColumns`, `Delimiters`, `UnknownTable`, `UnknownBuiltin` and
        // `OtherTransaction` print the error in
        // full, so the chain stops here instead of printing it a second time.
        match self {
            ReadError::PathType { .. }
            | ReadError::NullPath { .. }
            | ReadError::EmptyPathList
            | ReadError::Packages { .. }
            | ReadError::NullOption { .. }
            | ReadError::MacroParameter { .. }
            | ReadError::Mask { .. }
            | ReadError::Delimiters(_)
            | ReadError::MaskDatesWithoutKey { .. }
            | ReadError::MaskColumnsWithoutKey { .. }
            | ReadError::NullMaskColumn { .. }
            | ReadError::MaskColumns { .. }
            | ReadError::SegmentRange { .. }
            | ReadError::SegmentRangeTable { .. }
            | ReadError::UnknownTable { .. }
            | ReadError::NoDefaultTable { .. }
            | ReadError::UnknownBuiltin { .. }
            | ReadError::PatternWithoutExternalAccess { .. }
            | ReadError::PatternInWasm { .. }
            | ReadError::NoFiles { .. }
            | ReadError::Glob { .. }
            | ReadError::Open { .. }
            | ReadError::Read { .. }
            | ReadError::Parse { .. }
            | ReadError::InvalidUtf8 { .. }
            | ReadError::OtherTransaction { .. }
            | ReadError::SchemaMismatch { .. }
            | ReadError::UnsupportedType { .. }
            | ReadError::Internal { .. } => None,
        }
    }
}

#[cfg(test)]
mod tests;
