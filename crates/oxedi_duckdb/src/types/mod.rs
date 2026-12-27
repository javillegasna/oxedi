//! The DuckDB type of each core column type, and owned logical type
//! handles: those DuckDB is given and those it hands back.

use std::ffi::{CString, c_char};
use std::fmt;

use libduckdb_sys as ffi;
use oxedi_core::api::{ColumnType, NestedType};

use crate::error::{ReadError, identifier};

/// Decimal widths stored as a 128-bit integer in a DuckDB vector.
const HUGEINT_WIDTHS: std::ops::RangeInclusive<u8> = 19..=38;

/// The DuckDB type of one output column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqlType {
    /// `BIGINT`, from `int64` (its implied scale is not applied).
    Bigint,
    /// `VARCHAR`, from `binary` text that is valid UTF-8.
    Varchar,
    /// `BLOB`, from `binary` with `binary := true`.
    Blob,
    /// `DATE`, from `date32`.
    Date,
    /// `TIME`, from `time32` seconds.
    Time,
    /// `DECIMAL(width, scale)` stored as a 128-bit integer, from `decimal128`.
    Decimal {
        /// Total digits.
        width: u8,
        /// Decimal places.
        scale: u8,
    },
    /// A `LIST` of this type.
    List(Box<SqlType>),
    /// A `STRUCT` of named fields, in order.
    Struct(Vec<(String, SqlType)>),
}

impl SqlType {
    /// The DuckDB type of a core column; `binary` turns text into `BLOB`.
    pub fn of(
        table: &str,
        column: &str,
        kind: &NestedType,
        binary: bool,
    ) -> Result<SqlType, ReadError> {
        SqlType::try_of(kind, binary).ok_or_else(|| ReadError::UnsupportedType {
            table: table.to_owned(),
            column: column.to_owned(),
            kind: kind.clone(),
        })
    }

    /// The DuckDB type of a core column; `binary` turns text into `BLOB`.
    /// `None` for a decimal DuckDB does not store as a 128-bit integer, or a
    /// list or struct that holds one.
    pub fn try_of(kind: &NestedType, binary: bool) -> Option<SqlType> {
        match kind {
            NestedType::Column(kind) => SqlType::scalar(*kind, binary),
            NestedType::List(item) => {
                SqlType::try_of(item, binary).map(|item| SqlType::List(Box::new(item)))
            }
            NestedType::Struct(fields) => (fields.iter())
                .map(|(name, field)| Some((name.clone(), SqlType::try_of(field, binary)?)))
                .collect::<Option<_>>()
                .map(SqlType::Struct),
        }
    }

    fn scalar(kind: ColumnType, binary: bool) -> Option<SqlType> {
        match kind {
            ColumnType::Binary => Some(if binary {
                SqlType::Blob
            } else {
                SqlType::Varchar
            }),
            ColumnType::Int64 { .. } => Some(SqlType::Bigint),
            ColumnType::Decimal128 { precision, scale } => SqlType::decimal(precision, scale),
            ColumnType::Date32 => Some(SqlType::Date),
            ColumnType::Time32 => Some(SqlType::Time),
        }
    }

    fn decimal(width: u8, scale: u8) -> Option<SqlType> {
        (HUGEINT_WIDTHS.contains(&width) && scale <= width)
            .then_some(SqlType::Decimal { width, scale })
    }

    /// A new logical type handle for this type; an error for a field name
    /// DuckDB cannot take.
    pub fn logical_type(&self) -> Result<LogicalType, ReadError> {
        match self {
            SqlType::Bigint => Ok(primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_BIGINT)),
            SqlType::Varchar => Ok(primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_VARCHAR)),
            SqlType::Blob => Ok(primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_BLOB)),
            SqlType::Date => Ok(primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_DATE)),
            SqlType::Time => Ok(primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_TIME)),
            // SAFETY: width and scale were checked in `SqlType::of` (scale
            // at most width, width at most 38).
            SqlType::Decimal { width, scale } => Ok(LogicalType(unsafe {
                ffi::duckdb_create_decimal_type(*width, *scale)
            })),
            SqlType::List(item) => item.logical_type().map(list_type),
            SqlType::Struct(fields) => struct_type(fields),
        }
    }
}

impl fmt::Display for SqlType {
    /// The type as DuckDB's `DESCRIBE` writes it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SqlType::Bigint => write!(f, "BIGINT"),
            SqlType::Varchar => write!(f, "VARCHAR"),
            SqlType::Blob => write!(f, "BLOB"),
            SqlType::Date => write!(f, "DATE"),
            SqlType::Time => write!(f, "TIME"),
            SqlType::Decimal { width, scale } => write!(f, "DECIMAL({width},{scale})"),
            SqlType::List(item) => write!(f, "{item}[]"),
            SqlType::Struct(fields) => {
                let field =
                    |(name, kind): &(String, SqlType)| format!("{} {kind}", identifier(name));
                let fields: Vec<String> = fields.iter().map(field).collect();
                write!(f, "STRUCT({})", fields.join(", "))
            }
        }
    }
}

/// The type of a primitive id.
fn primitive(id: ffi::DUCKDB_TYPE) -> LogicalType {
    // SAFETY: creating a logical type from a primitive id has no
    // precondition; the handle is destroyed by `LogicalType`.
    LogicalType(unsafe { ffi::duckdb_create_logical_type(id) })
}

/// The `ANY` type, for the path parameter.
pub fn any_type() -> LogicalType {
    primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_ANY)
}

/// The `VARCHAR` type.
pub fn varchar_type() -> LogicalType {
    primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_VARCHAR)
}

/// The list type of `child`.
pub fn list_type(child: LogicalType) -> LogicalType {
    // SAFETY: `child` is a live handle; DuckDB copies it into the new type.
    LogicalType(unsafe { ffi::duckdb_create_list_type(child.raw()) })
}

/// The type of a STRUCT of `fields`.
fn struct_type(fields: &[(String, SqlType)]) -> Result<LogicalType, ReadError> {
    let (names, types) = (fields.iter())
        .map(|(name, field)| Ok((c_name(name)?, field.logical_type()?)))
        .collect::<Result<(Vec<_>, Vec<_>), ReadError>>()?;
    let count = ffi::idx_t::try_from(fields.len()).map_err(|_| ReadError::Internal {
        message: format!("a STRUCT of {} fields is past DuckDB's index", fields.len()),
    })?;
    let mut pointers: Vec<*const c_char> = names.iter().map(|name| name.as_ptr()).collect();
    let mut raw: Vec<_> = types.iter().map(LogicalType::raw).collect();
    // SAFETY: both arrays hold `count` live entries; DuckDB copies the names
    // and types, which are released after the call.
    Ok(LogicalType(unsafe {
        ffi::duckdb_create_struct_type(raw.as_mut_ptr(), pointers.as_mut_ptr(), count)
    }))
}

/// A field name as a C string.
fn c_name(name: &str) -> Result<CString, ReadError> {
    CString::new(name).map_err(|_| ReadError::Internal {
        message: format!("the field name {name:?} holds a NUL byte"),
    })
}

/// The `INTEGER` type.
pub fn integer_type() -> LogicalType {
    primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_INTEGER)
}

/// The `BOOLEAN` type.
pub fn boolean_type() -> LogicalType {
    primitive(ffi::DUCKDB_TYPE_DUCKDB_TYPE_BOOLEAN)
}

/// An owned DuckDB logical type handle, destroyed on drop.
#[derive(Debug)]
pub struct LogicalType(ffi::duckdb_logical_type);

impl LogicalType {
    /// Takes ownership of a logical type handle; `None` for a null handle.
    ///
    /// # Safety
    ///
    /// `raw` must be null or a logical type handle the caller owns and
    /// gives up.
    pub unsafe fn owned(raw: ffi::duckdb_logical_type) -> Option<LogicalType> {
        (!raw.is_null()).then_some(LogicalType(raw))
    }

    /// The raw handle, valid while `self` lives.
    pub fn raw(&self) -> ffi::duckdb_logical_type {
        self.0
    }
}

impl Drop for LogicalType {
    fn drop(&mut self) {
        // SAFETY: the handle was created by DuckDB and is destroyed once.
        unsafe { ffi::duckdb_destroy_logical_type(&mut self.0) };
    }
}

#[cfg(test)]
mod tests;
