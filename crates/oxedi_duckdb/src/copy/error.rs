//! The errors the `x12` copy format reports. Each message names the rule
//! that failed, where it failed (the option, the input column, or the
//! table, column and row) and the offending value.

use std::fmt;

use oxedi_core::api::{
    ColumnType, DelimiterLength, EnvelopeValueError, FloatForDecimal, NestedType, RowError,
    UnknownBuiltin, WriteError,
};

use crate::builtins::LookupError;
use crate::function::FromPanic;
use crate::packages::PackagesError;

use super::options::OptionValue;

/// The name every message starts with: the format's name in `COPY`.
pub const FORMAT: &str = "x12";

/// The other name the format is registered under, with the same result.
pub const ALIAS: &str = "edi835";

/// Why `COPY … (FORMAT x12)` could not bind, read its rows or write.
#[derive(Debug)]
pub enum CopyError {
    /// An option the format does not know.
    UnknownOption {
        /// The option as given, lower case.
        name: String,
        /// The options the format knows.
        known: &'static [&'static str],
    },
    /// A file option DuckDB passes on that the format cannot honour.
    FileOption {
        /// The option as given, lower case.
        name: String,
        /// Why it does not apply.
        reason: &'static str,
    },
    /// A required option is missing.
    MissingOption {
        /// The option.
        name: &'static str,
        /// Every required option.
        required: &'static [&'static str],
    },
    /// An option was given without a value.
    NoValue {
        /// The option.
        name: &'static str,
    },
    /// An option's value has the wrong type or form.
    OptionValue {
        /// The option.
        name: &'static str,
        /// The value as given, with its DuckDB type.
        value: String,
        /// What the option takes.
        expected: &'static str,
    },
    /// A date or time the envelope cannot hold (a fraction of a second, a
    /// time outside 00:00:00 to 23:59:59, a day the calendar lacks).
    Envelope {
        /// The option.
        name: &'static str,
        /// The value as given, with its DuckDB type.
        value: String,
        /// The core's account of why the envelope cannot hold it.
        source: EnvelopeValueError,
    },
    /// `version` and `guide` name no built-in spec.
    UnknownBuiltin {
        /// The core's account of the one given and the ones there are.
        source: UnknownBuiltin,
    },
    /// The `packages` given do not make a stack.
    Packages {
        /// Why: the option, the file or the core's account.
        source: PackagesError,
    },
    /// `delimiters` gives no delimiters.
    Delimiters(DelimitersError),
    /// The query returns other than one column.
    ColumnCount {
        /// How many columns it returns.
        found: usize,
    },
    /// The query's column is not a STRUCT.
    NotStruct {
        /// The column's DuckDB type.
        found: String,
    },
    /// A field of the query's STRUCT is not a list of structs.
    NotRows {
        /// The field, named after a table.
        table: String,
        /// The field's DuckDB type.
        found: String,
    },
    /// A struct field whose DuckDB type cannot hold the column's values.
    FieldType {
        /// The table.
        table: String,
        /// The field, named after the table's column.
        field: String,
        /// The field's DuckDB type.
        found: String,
        /// The spec's type of the column.
        expected: NestedType,
    },
    /// A float field for a decimal column: a float may not hold the amount
    /// exactly.
    FloatForDecimal {
        /// The table.
        table: String,
        /// The field, named after the table's column.
        field: String,
        /// The field's DuckDB type.
        sql: String,
        /// The core's account of why the column refuses a float.
        source: FloatForDecimal,
    },
    /// A value that would change on its way into the column's type.
    Value {
        /// The table.
        table: String,
        /// The column.
        column: String,
        /// The 0-based position of the row in its table.
        row: usize,
        /// What would change.
        reason: String,
    },
    /// The core refused a row, e.g. text past what a column addresses.
    Row(RowError),
    /// The core's writer refused the tables or the envelope; nothing was
    /// written.
    Write(WriteError),
    /// DuckDB asked for a second file in one `COPY`, as `PARTITION_BY` and
    /// `PER_THREAD_OUTPUT` do.
    SecondFile {
        /// The path of the second file.
        path: String,
    },
    /// DuckDB's file system failed on the target file.
    Output {
        /// The path DuckDB gave the format.
        path: String,
        /// The step that failed, e.g. `opened for writing`.
        step: &'static str,
        /// DuckDB's message.
        message: String,
    },
    /// Something that should not happen: a panic caught before it could
    /// cross into DuckDB, or a handle or state DuckDB did not provide.
    Internal {
        /// What went wrong.
        message: String,
    },
}

/// Why a `delimiters` STRUCT gives no delimiters, shared by `COPY` and
/// `read_x12`, whose errors put their own name first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DelimitersError {
    /// The value is not a STRUCT.
    NotStruct {
        /// The value as given, with its DuckDB type.
        value: String,
    },
    /// A field that is neither text nor a BLOB, nor a NULL repetition or
    /// release.
    FieldType {
        /// The field as given.
        field: String,
        /// The field's value as given, with its DuckDB type.
        value: String,
    },
    /// A field the delimiters do not have.
    UnknownField {
        /// The field as given.
        name: String,
        /// The fields `delimiters` takes.
        known: [&'static str; 5],
    },
    /// A delimiter that is not exactly one byte.
    Length(DelimiterLength),
}

impl DelimitersError {
    /// `value` is not a STRUCT.
    pub fn not_struct(value: &OptionValue) -> DelimitersError {
        DelimitersError::NotStruct {
            value: value.shown.clone(),
        }
    }
}

impl fmt::Display for DelimitersError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DelimitersError::NotStruct { value } => write!(
                f,
                "the option \"delimiters\" is {value}; it must be a STRUCT of one-byte texts \
                 with any of the fields element, component, segment, repetition and release, \
                 such as {{'element': '|'}}"
            ),
            DelimitersError::FieldType { field, value } => write!(
                f,
                "the option \"delimiters\" is {value} in the field {field:?}; it must be a \
                 one-byte VARCHAR or BLOB"
            ),
            DelimitersError::UnknownField { name, known } => write!(
                f,
                "delimiters has no field {name:?}; its fields are {}",
                quoted(known)
            ),
            DelimitersError::Length(source) => write!(f, "{source}"),
        }
    }
}

/// `Length` prints the core's error in full, so the chain stops here instead
/// of printing it a second time.
impl std::error::Error for DelimitersError {}

/// Quotes each name and joins them with commas.
fn quoted<S: AsRef<str>>(names: &[S]) -> String {
    names
        .iter()
        .map(|name| format!("{:?}", name.as_ref()))
        .collect::<Vec<_>>()
        .join(", ")
}

impl From<LookupError> for CopyError {
    fn from(error: LookupError) -> CopyError {
        match error.split() {
            Ok(source) => CopyError::UnknownBuiltin { source },
            Err(message) => CopyError::Internal { message },
        }
    }
}

impl fmt::Display for CopyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CopyError::UnknownOption { name, known } => write!(
                f,
                "{FORMAT}: unknown option {name:?}; the options are {}",
                quoted(known)
            ),
            CopyError::FileOption { name, reason } => {
                write!(f, "{FORMAT}: the option {name:?} does not apply: {reason}")
            }
            CopyError::MissingOption { name, required } => write!(
                f,
                "{FORMAT}: the option {name:?} is required; every one of {} must be given",
                quoted(required)
            ),
            CopyError::NoValue { name } => {
                write!(f, "{FORMAT}: the option {name:?} needs a value")
            }
            CopyError::OptionValue {
                name,
                value,
                expected,
            } => write!(
                f,
                "{FORMAT}: the option {name:?} is {value}; it must be {expected}"
            ),
            CopyError::Envelope {
                name,
                value,
                source,
            } => write!(f, "{FORMAT}: the option {name:?} is {value}: {source}"),
            CopyError::UnknownBuiltin { source } => write!(f, "{FORMAT}: {source}"),
            CopyError::Packages { source } => write!(f, "{FORMAT}: {source}"),
            CopyError::Delimiters(source) => write!(f, "{FORMAT}: {source}"),
            CopyError::ColumnCount { found } => write!(
                f,
                "{FORMAT}: the query returns {found} columns; it must return one, a STRUCT with \
                 one field per table, such as SELECT {{'claims': (SELECT list(c ORDER BY c.\"row\") FROM claims c)}}"
            ),
            CopyError::NotStruct { found } => write!(
                f,
                "{FORMAT}: the query's column is {found}; it must be a STRUCT with one field per \
                 table, such as SELECT {{'claims': (SELECT list(c ORDER BY c.\"row\") FROM claims c)}}"
            ),
            CopyError::NotRows { table, found } => write!(
                f,
                "{FORMAT}: table {table:?} is {found}; it must be a list of structs holding the \
                 table's rows, such as (SELECT list(c ORDER BY c.\"row\") FROM claims c)"
            ),
            CopyError::FieldType {
                table,
                field,
                found,
                expected,
            } => write!(
                f,
                "{FORMAT}: table {table:?} field {field:?} is {found}; the spec's column is \
                 {expected}, which takes {}",
                accepted(expected)
            ),
            CopyError::FloatForDecimal {
                table,
                field,
                sql,
                source,
            } => write!(
                f,
                "{FORMAT}: table {table:?} field {field:?} is {sql}: {source}; cast it to DECIMAL"
            ),
            CopyError::Value {
                table,
                column,
                row,
                reason,
            } => write!(
                f,
                "{FORMAT}: table {table:?} column {column:?} row index {row}: {reason}"
            ),
            CopyError::Row(error) => write!(f, "{FORMAT}: {error}"),
            CopyError::Write(error) => write!(f, "{FORMAT}: {error}"),
            CopyError::SecondFile { path } => write!(
                f,
                "{FORMAT}: the COPY asks for a second file, {path:?}, but the format writes all \
                 the rows as one interchange in one file; PARTITION_BY and PER_THREAD_OUTPUT do \
                 not apply"
            ),
            CopyError::Output {
                path,
                step,
                message,
            } => write!(f, "{FORMAT}: {path:?} could not be {step}: {message}"),
            CopyError::Internal { message } => {
                write!(f, "{FORMAT}: internal error: {message}")
            }
        }
    }
}

impl From<PackagesError> for CopyError {
    fn from(source: PackagesError) -> CopyError {
        CopyError::Packages { source }
    }
}

/// The DuckDB types a column of the spec's type takes.
pub fn accepted(kind: &NestedType) -> &'static str {
    match kind {
        NestedType::Column(ColumnType::Binary) => "VARCHAR, ENUM or BLOB",
        NestedType::Column(ColumnType::Int64 { .. }) => {
            "an integer type or a FLOAT or DOUBLE holding whole numbers"
        }
        NestedType::Column(ColumnType::Decimal128 { .. }) => "DECIMAL or an integer type",
        NestedType::Column(ColumnType::Date32) => "DATE, or TIMESTAMP at midnight",
        NestedType::Column(ColumnType::Time32) => "TIME or TIME_NS in whole seconds",
        NestedType::List(_) => "a LIST",
        NestedType::Struct(_) => "a STRUCT",
    }
}

impl FromPanic for CopyError {
    fn from_panic(message: String) -> Self {
        CopyError::Internal { message }
    }
}

impl std::error::Error for CopyError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // `Envelope`, `Delimiters`, `FloatForDecimal`, `Row`, `Write`,
        // `UnknownBuiltin` and `Packages` print their inner error in
        // full, so the chain stops here instead of printing it a second time.
        match self {
            CopyError::UnknownOption { .. }
            | CopyError::FileOption { .. }
            | CopyError::MissingOption { .. }
            | CopyError::NoValue { .. }
            | CopyError::OptionValue { .. }
            | CopyError::Envelope { .. }
            | CopyError::UnknownBuiltin { .. }
            | CopyError::Packages { .. }
            | CopyError::Delimiters(_)
            | CopyError::ColumnCount { .. }
            | CopyError::NotStruct { .. }
            | CopyError::NotRows { .. }
            | CopyError::FieldType { .. }
            | CopyError::FloatForDecimal { .. }
            | CopyError::Value { .. }
            | CopyError::Row(_)
            | CopyError::Write(_)
            | CopyError::SecondFile { .. }
            | CopyError::Output { .. }
            | CopyError::Internal { .. } => None,
        }
    }
}
