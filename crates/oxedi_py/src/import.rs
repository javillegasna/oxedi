//! The bridge from Arrow tables to the core's columns, for writing.
//!
//! A table comes in through the Arrow PyCapsule stream interface (pyarrow,
//! Polars and the tables of a parse export it); an object without it, such
//! as a pandas frame, is read through `pyarrow.table`. Each column is
//! converted to the type the spec gives it: text and bytes of any Arrow
//! layout (dictionary-encoded too) to bytes, integers (and whole floats) to
//! integers, decimals rescaled exactly (floats are refused for them), dates
//! from dates or midnight timestamps, and times from their Arrow units. A value that
//! would change on the way is refused with the table, column and row.

use std::fmt::Display;

use arrow_array::cast::AsArray;
use arrow_array::ffi_stream::{FFI_ArrowArrayStream, RecordBatchStreamReader};
use arrow_array::types::{
    Date32Type, Date64Type, Decimal128Type, Float32Type, Float64Type, Int8Type, Int16Type,
    Int32Type, Int64Type, Time32MillisecondType, Time32SecondType, Time64MicrosecondType,
    Time64NanosecondType, TimestampMicrosecondType, TimestampMillisecondType,
    TimestampNanosecondType, TimestampSecondType, UInt8Type, UInt16Type, UInt32Type, UInt64Type,
};
use arrow_array::{Array, ArrowPrimitiveType, RecordBatch, RecordBatchReader};
use arrow_schema::{DataType, TimeUnit};
use oxedi_core::api::{
    Cell, ColumnData, ColumnType, NestedType, Spec, Table, TableDef, TableSet, Tables,
    TimeUnit as Unit, UnknownTable, date_from_midnight, date_from_millis, integer_from_f64,
    integer_from_u128, require_column, rescale, seconds_from, table_columns,
};
use pyo3::prelude::*;
use pyo3::types::{PyCapsule, PyCapsuleMethods, PyMapping};

use crate::tables::extra;

/// What went wrong reading one table, as the message says it.
pub type Refused = String;

/// The tables of a mapping of table names to Arrow tables, each converted
/// to the spec's schema.
pub fn tables(spec: &Spec, mapping: &Bound<'_, PyMapping>) -> PyResult<Result<Tables, Refused>> {
    let mut out = Vec::new();
    for item in mapping.items()?.iter() {
        let (name, value): (String, Bound<'_, PyAny>) = item.extract()?;
        let def = match table_def(spec, &name) {
            Ok(def) => def,
            Err(unknown) => return Ok(Err(unknown.to_string())),
        };
        let schema = table_columns(spec, def);
        let reader = stream(&value)?;
        match table(&name, &schema, reader) {
            Ok(table) => out.push(table),
            Err(refused) => return Ok(Err(refused)),
        }
    }
    Ok(Ok(Tables::new(out)))
}

/// The table `name` of `spec`, declared or automatic; the automatic tables
/// are derived only for a name the spec does not declare.
fn table_def<'s>(spec: &'s Spec, name: &str) -> Result<&'s TableDef, UnknownTable> {
    spec.require_table(name).or_else(|unknown| {
        let automatic = spec.table_in(TableSet::All, name).ok().flatten();
        automatic.ok_or(unknown)
    })
}

/// What exports a table's Arrow stream: the value itself when it speaks the
/// Arrow PyCapsule interface, else pyarrow's table of it.
fn exporter<'py>(value: &Bound<'py, PyAny>) -> PyResult<Bound<'py, PyAny>> {
    if value.hasattr("__arrow_c_stream__")? {
        return Ok(value.clone());
    }
    extra(value.py(), "oxedi", "write", "pyarrow", "pandas")?
        .getattr("table")?
        .call1((value,))
}

/// The Arrow stream of a table, read from its exporter's capsule.
fn stream(value: &Bound<'_, PyAny>) -> PyResult<RecordBatchStreamReader> {
    let capsule = exporter(value)?.call_method0("__arrow_c_stream__")?;
    let pointer = capsule
        .cast::<PyCapsule>()?
        .pointer_checked(Some(c"arrow_array_stream"))?;
    // SAFETY: a capsule named "arrow_array_stream" holds an
    // `ArrowArrayStream` (the Arrow PyCapsule interface). `from_raw` moves
    // the stream out and leaves a released one in its place, so the
    // capsule's destructor releases nothing twice.
    let stream = unsafe { FFI_ArrowArrayStream::from_raw(pointer.as_ptr().cast()) };
    RecordBatchStreamReader::try_new(stream)
        .map_err(|err| pyo3::exceptions::PyValueError::new_err(err.to_string()))
}

/// One table, converted batch by batch.
fn table(
    name: &str,
    schema: &[(String, NestedType)],
    reader: RecordBatchStreamReader,
) -> Result<Table, Refused> {
    let fields = reader.schema();
    let mut columns = Vec::with_capacity(fields.fields().len());
    for field in fields.fields() {
        let (_, kind) =
            require_column(name, schema, field.name()).map_err(|unknown| unknown.to_string())?;
        columns.push((field.name().clone(), kind));
    }
    let empty = |(name, kind): &(String, NestedType)| (name.clone(), ColumnData::new(kind.clone()));
    let mut table = Table::with_columns(name, columns.iter().map(empty));
    let mut offset = 0;
    for batch in reader {
        let batch = batch.map_err(|err| format!("table {name:?} could not be read: {err}"))?;
        rows(name, &columns, &batch, offset, &mut table)?;
        offset += batch.num_rows();
    }
    Ok(table)
}

/// Appends the rows of one batch.
fn rows(
    name: &str,
    columns: &[(String, NestedType)],
    batch: &RecordBatch,
    offset: usize,
    table: &mut Table,
) -> Result<(), Refused> {
    let arrays = batch.columns();
    let mut cells = Vec::with_capacity(columns.len());
    for row in 0..batch.num_rows() {
        cells.clear();
        for ((column, kind), array) in columns.iter().zip(arrays) {
            let cell = cell(array.as_ref(), row, kind).map_err(|reason| {
                format!(
                    "table {name:?} column {column:?} row index {}: {reason}",
                    offset + row
                )
            })?;
            cells.push(cell);
        }
        table.push_row(&cells).map_err(|err| err.to_string())?;
    }
    Ok(())
}

/// The value of one row as a cell of the column's type.
fn cell<'a>(array: &'a dyn Array, row: usize, kind: &NestedType) -> Result<Cell<'a>, String> {
    if is_null(array, row) {
        return Ok(Cell::Null);
    }
    match kind.scalar() {
        Some(kind) => scalar_cell(array, row, kind),
        None => Err(unsupported(array, kind)),
    }
}

/// The cell of a value that is not null, for a column of `kind`.
fn scalar_cell(array: &dyn Array, row: usize, kind: ColumnType) -> Result<Cell<'_>, String> {
    let Some((array, row)) = undictionaried(array, row, kind)? else {
        return Ok(Cell::Null);
    };
    refuse_float(array, row, kind)?;
    read(array, row, kind).ok_or_else(|| unsupported(array, kind))?
}

/// Whether the value at `row` is null; a dictionary-encoded array reports
/// only whether its key is.
fn is_null(array: &dyn Array, row: usize) -> bool {
    array.is_null(row) || *array.data_type() == DataType::Null
}

/// The refusal of an array that cannot hold the spec's `kind` values.
fn unsupported(array: &dyn Array, kind: impl Display) -> String {
    format!(
        "an Arrow {} column cannot hold the spec's {kind} values",
        array.data_type()
    )
}

/// Refuses a float for a column of `kind` that cannot take one.
fn refuse_float(array: &dyn Array, row: usize, kind: ColumnType) -> Result<(), String> {
    if !matches!(array.data_type(), DataType::Float32 | DataType::Float64) || is_null(array, row) {
        return Ok(());
    }
    kind.takes_float().map_err(|error| {
        format!(
            "an Arrow {} column is refused: {error} (decimal.Decimal in Python)",
            array.data_type()
        )
    })
}

/// The array and row that hold the value of `row`, through every level of
/// dictionary encoding; `None` when a dictionary's value is null.
fn undictionaried(
    array: &dyn Array,
    row: usize,
    kind: ColumnType,
) -> Result<Option<(&dyn Array, usize)>, String> {
    let mut at = (array, row);
    while let Some(dictionary) = at.0.as_any_dictionary_opt() {
        let key = integer(dictionary.keys(), at.1)
            .and_then(Result::ok)
            .ok_or_else(|| unsupported(at.0, kind))?;
        let values = dictionary.values();
        let index = usize::try_from(key)
            .ok()
            .filter(|&index| index < values.len())
            .ok_or_else(|| {
                format!(
                    "the dictionary key {key} is outside the column's {} dictionary values",
                    values.len()
                )
            })?;
        if is_null(values.as_ref(), index) {
            return Ok(None);
        }
        at = (values.as_ref(), index);
    }
    Ok(Some(at))
}

/// The cell of `kind` that the value at `row` holds; `None` for an array
/// type the kind does not read.
fn read(array: &dyn Array, row: usize, kind: ColumnType) -> Option<Result<Cell<'_>, String>> {
    match kind {
        ColumnType::Binary => bytes(array, row).map(|value| Ok(Cell::Binary(value))),
        ColumnType::Int64 { .. } => integer(array, row).map(|value| value.map(Cell::Int64)),
        ColumnType::Decimal128 { scale, .. } => {
            decimal(array, row, scale).map(|value| value.map(Cell::Decimal128))
        }
        ColumnType::Date32 => date(array, row).map(|value| value.map(Cell::Date32)),
        ColumnType::Time32 => time(array, row).map(|value| value.map(Cell::Time32)),
    }
}

fn bytes(array: &dyn Array, row: usize) -> Option<&[u8]> {
    Some(match array.data_type() {
        DataType::Binary => array.as_binary_opt::<i32>()?.value(row),
        DataType::LargeBinary => array.as_binary_opt::<i64>()?.value(row),
        DataType::BinaryView => array.as_binary_view_opt()?.value(row),
        DataType::Utf8 => array.as_string_opt::<i32>()?.value(row).as_bytes(),
        DataType::LargeUtf8 => array.as_string_opt::<i64>()?.value(row).as_bytes(),
        DataType::Utf8View => array.as_string_view_opt()?.value(row).as_bytes(),
        _ => return None,
    })
}

/// The value at `row` of an array of primitive type `T`; `None` when the
/// array is of another type.
fn primitive<T: ArrowPrimitiveType>(array: &dyn Array, row: usize) -> Option<T::Native> {
    Some(array.as_primitive_opt::<T>()?.value(row))
}

/// A signed integer of any width; `None` for another type.
fn signed(array: &dyn Array, row: usize) -> Option<i64> {
    match array.data_type() {
        DataType::Int8 => primitive::<Int8Type>(array, row).map(i64::from),
        DataType::Int16 => primitive::<Int16Type>(array, row).map(i64::from),
        DataType::Int32 => primitive::<Int32Type>(array, row).map(i64::from),
        DataType::Int64 => primitive::<Int64Type>(array, row),
        _ => None,
    }
}

/// An unsigned integer of any width; `None` for another type.
fn unsigned(array: &dyn Array, row: usize) -> Option<u64> {
    match array.data_type() {
        DataType::UInt8 => primitive::<UInt8Type>(array, row).map(u64::from),
        DataType::UInt16 => primitive::<UInt16Type>(array, row).map(u64::from),
        DataType::UInt32 => primitive::<UInt32Type>(array, row).map(u64::from),
        DataType::UInt64 => primitive::<UInt64Type>(array, row),
        _ => None,
    }
}

/// A float of either width; `None` for another type.
fn float(array: &dyn Array, row: usize) -> Option<f64> {
    match array.data_type() {
        DataType::Float32 => primitive::<Float32Type>(array, row).map(f64::from),
        DataType::Float64 => primitive::<Float64Type>(array, row),
        _ => None,
    }
}

/// An integer of any width, or a float with no fraction; `None` for another
/// type, the reason for a value that does not fit.
fn integer(array: &dyn Array, row: usize) -> Option<Result<i64, String>> {
    signed(array, row)
        .map(Ok)
        .or_else(|| unsigned(array, row).map(|value| integer_from_u128(u128::from(value))))
        .or_else(|| float(array, row).map(integer_from_f64))
        .map(|converted| converted.map_err(|error| error.to_string()))
}

/// A decimal rescaled to `scale`, or an integer scaled up; `None` for
/// another type, the reason for a value that does not rescale exactly.
fn decimal(array: &dyn Array, row: usize, scale: u8) -> Option<Result<i128, String>> {
    let rescaled =
        |value: i128, from: i32| rescale(value, from, scale).map_err(|error| error.to_string());
    if let DataType::Decimal128(_, from) = array.data_type() {
        let value = primitive::<Decimal128Type>(array, row)?;
        return Some(rescaled(value, i32::from(*from)));
    }
    Some(integer(array, row)?.and_then(|value| rescaled(i128::from(value), 0)))
}

/// The value at `row` of an array of type `T`, with the `unit` it is
/// counted in; `None` for another type.
fn ticks<T>(array: &dyn Array, row: usize, unit: Unit) -> Option<(i64, Unit)>
where
    T: ArrowPrimitiveType,
    T::Native: Into<i64>,
{
    Some((primitive::<T>(array, row)?.into(), unit))
}

/// A timestamp's value and the core unit of its Arrow unit.
fn timestamp(array: &dyn Array, row: usize, unit: TimeUnit) -> Option<(i64, Unit)> {
    match unit {
        TimeUnit::Second => ticks::<TimestampSecondType>(array, row, Unit::Second),
        TimeUnit::Millisecond => ticks::<TimestampMillisecondType>(array, row, Unit::Millisecond),
        TimeUnit::Microsecond => ticks::<TimestampMicrosecondType>(array, row, Unit::Microsecond),
        TimeUnit::Nanosecond => ticks::<TimestampNanosecondType>(array, row, Unit::Nanosecond),
    }
}

/// Days since 1970-01-01 from a date, or from a timestamp without a time
/// zone at exactly midnight; `None` for another type.
fn date(array: &dyn Array, row: usize) -> Option<Result<i32, String>> {
    let converted = match array.data_type() {
        DataType::Timestamp(unit, None) => {
            let (value, unit) = timestamp(array, row, *unit)?;
            date_from_midnight(value, unit)
        }
        DataType::Date32 => Ok(primitive::<Date32Type>(array, row)?),
        DataType::Date64 => date_from_millis(primitive::<Date64Type>(array, row)?),
        _ => return None,
    };
    Some(converted.map_err(|error| error.to_string()))
}

/// A time's value and the core unit of its Arrow unit.
fn time_ticks(array: &dyn Array, row: usize) -> Option<(i64, Unit)> {
    match array.data_type() {
        DataType::Time32(TimeUnit::Second) => ticks::<Time32SecondType>(array, row, Unit::Second),
        DataType::Time32(TimeUnit::Millisecond) => {
            ticks::<Time32MillisecondType>(array, row, Unit::Millisecond)
        }
        DataType::Time64(TimeUnit::Microsecond) => {
            ticks::<Time64MicrosecondType>(array, row, Unit::Microsecond)
        }
        DataType::Time64(TimeUnit::Nanosecond) => {
            ticks::<Time64NanosecondType>(array, row, Unit::Nanosecond)
        }
        _ => None,
    }
}

/// Seconds since midnight from a time; `None` for another type.
fn time(array: &dyn Array, row: usize) -> Option<Result<i32, String>> {
    let (value, unit) = time_ticks(array, row)?;
    Some(seconds_from(value, unit).map_err(|error| error.to_string()))
}
