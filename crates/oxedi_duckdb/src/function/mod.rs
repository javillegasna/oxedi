//! Registration of `read_x12` on the C API, also as `read_835`, and its bind,
//! init and scan callbacks. Every callback catches panics, so none unwinds into DuckDB;
//! errors are reported through the callback's info. The panic guard and the
//! message conversion are shared with the copy format.
//!
//! - `mod.rs`: the registration and the callbacks.
//! - `shape.rs`: the table a call returns and its columns ([`Shape`]).

mod shape;

use std::any::Any;
use std::ffi::{CString, c_void};
use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, Mutex};

use libduckdb_sys as ffi;
use oxedi_core::api::{EVERY_TABLE, TABLES_COLUMN};

use crate::builtins::Builtins;
use crate::error::{ALIAS, FUNCTION, ReadError};
use crate::files::{self, CallerSettings, ClientContext, FileSystem};
use crate::options::{NAMED, Options};
use crate::scan::{Bound, Scan, Source};
use crate::types::{self, LogicalType, SqlType};

pub(crate) use shape::Shape;

/// The name of the output column that holds each row's file.
const FILENAME_COLUMN: &str = "filename";

/// One name a table function or a copy format is registered under. Each
/// name has its own callbacks, so an error names what the statement called.
pub(crate) trait Registered {
    /// The registered name.
    const NAME: &'static str;
    /// The name the errors' own text starts with.
    const WRITTEN: &'static str;

    /// The error's message as a C string, starting with `NAME`.
    fn message(error: &impl fmt::Display) -> CString {
        let text = error.to_string();
        match text.strip_prefix(Self::WRITTEN) {
            Some(rest) => c_text(&format!("{}{rest}", Self::NAME)),
            None => c_text(&text),
        }
    }
}

/// `read_x12` under its own name.
struct ReadX12;

impl Registered for ReadX12 {
    const NAME: &'static str = FUNCTION;
    const WRITTEN: &'static str = FUNCTION;
}

/// `read_x12` under its other name.
struct Read835;

impl Registered for Read835 {
    const NAME: &'static str = ALIAS;
    const WRITTEN: &'static str = FUNCTION;
}

/// Registers `read_x12` on `connection` under both of its names, with
/// `builtins` as the function's extra info.
///
/// # Safety
///
/// `connection` must be a live connection; the C API must be initialized.
pub unsafe fn register(
    connection: ffi::duckdb_connection,
    builtins: Arc<Builtins>,
) -> Result<(), String> {
    // SAFETY: `connection` is live (caller contract).
    unsafe { register_as::<ReadX12>(connection, Arc::clone(&builtins)) }?;
    // SAFETY: as above.
    unsafe { register_as::<Read835>(connection, builtins) }
}

/// Registers the function under the name `N`.
///
/// # Safety
///
/// `connection` must be a live connection; the C API must be initialized.
unsafe fn register_as<N: Registered>(
    connection: ffi::duckdb_connection,
    builtins: Arc<Builtins>,
) -> Result<(), String> {
    let name = CString::new(N::NAME).map_err(|err| err.to_string())?;
    let function = TableFunction::new();
    let any = types::any_type();
    // SAFETY: `function` is the live handle created above; every logical
    // type and string passed lives across the call, and DuckDB copies them.
    unsafe {
        ffi::duckdb_table_function_set_name(function.0, name.as_ptr());
        ffi::duckdb_table_function_add_parameter(function.0, any.raw());
        for (parameter, kind) in NAMED {
            let parameter = CString::new(parameter).map_err(|err| err.to_string())?;
            let kind = kind.logical_type();
            ffi::duckdb_table_function_add_named_parameter(
                function.0,
                parameter.as_ptr(),
                kind.raw(),
            );
        }
        let extra = Box::into_raw(Box::new(builtins));
        ffi::duckdb_table_function_set_extra_info(
            function.0,
            extra.cast(),
            Some(drop_box::<Arc<Builtins>>),
        );
        ffi::duckdb_table_function_set_bind(function.0, Some(bind::<N>));
        ffi::duckdb_table_function_set_init(function.0, Some(init::<N>));
        ffi::duckdb_table_function_set_function(function.0, Some(scan::<N>));
    }
    // SAFETY: both handles are live; DuckDB copies the function into the
    // catalog, extra info included.
    let state = unsafe { ffi::duckdb_register_table_function(connection, function.0) };
    if state == ffi::duckdb_state_DuckDBSuccess {
        Ok(())
    } else {
        Err(format!("{} could not be registered", N::NAME))
    }
}

/// A table function handle, destroyed on drop.
pub(crate) struct TableFunction(pub(crate) ffi::duckdb_table_function);

impl TableFunction {
    pub(crate) fn new() -> TableFunction {
        // SAFETY: creating a table function has no precondition.
        TableFunction(unsafe { ffi::duckdb_create_table_function() })
    }
}

impl Drop for TableFunction {
    fn drop(&mut self) {
        // SAFETY: the handle was created by DuckDB and is destroyed once.
        unsafe { ffi::duckdb_destroy_table_function(&mut self.0) };
    }
}

/// Drops a `Box<T>` DuckDB held as a raw pointer.
pub(crate) unsafe extern "C" fn drop_box<T>(pointer: *mut c_void) {
    if !pointer.is_null() {
        // SAFETY: `pointer` came from `Box::<T>::into_raw` and DuckDB
        // releases it once.
        drop(unsafe { Box::from_raw(pointer.cast::<T>()) });
    }
}

/// An internal error a callback can report: a caught panic or a missing handle.
pub(crate) trait FromPanic {
    /// The error for a panic with this message.
    fn from_panic(message: String) -> Self;
}

impl FromPanic for ReadError {
    fn from_panic(message: String) -> Self {
        ReadError::Internal { message }
    }
}

/// Runs `body`, turning a panic into an error.
pub(crate) fn guarded<T, E: FromPanic>(body: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    catch_unwind(AssertUnwindSafe(body))
        .unwrap_or_else(|payload| Err(E::from_panic(panic_message(payload.as_ref()))))
}

fn panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_owned()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "a panic without a message".to_owned()
    }
}

/// The error's message as a C string; a NUL byte is written `\0`.
pub(crate) fn c_message(error: &impl fmt::Display) -> CString {
    c_text(&error.to_string())
}

/// `text` as a C string; a NUL byte is written `\0`.
fn c_text(text: &str) -> CString {
    CString::new(text.replace('\0', "\\0")).unwrap_or_default()
}

unsafe extern "C" fn bind<N: Registered>(info: ffi::duckdb_bind_info) {
    // SAFETY: DuckDB passes a live bind info to the bind callback.
    if let Err(error) = guarded(|| unsafe { bind_with(info) }) {
        let message = N::message(&error);
        // SAFETY: as above; DuckDB copies the message.
        unsafe { ffi::duckdb_bind_set_error(info, message.as_ptr()) };
    }
}

pub(crate) fn no_context<E: FromPanic>(what: &str) -> E {
    E::from_panic(format!("the bind has no {what}"))
}

/// The built-ins the function was registered with.
///
/// # Safety
///
/// `info` must be the live bind info of a function registered with an
/// `Arc<Builtins>` as its extra info.
pub(crate) unsafe fn extra_info<'a, E: FromPanic>(
    info: ffi::duckdb_bind_info,
) -> Result<&'a Arc<Builtins>, E> {
    // SAFETY: the extra info is the `Arc<Builtins>` set at registration,
    // alive as long as the function (caller contract).
    unsafe {
        ffi::duckdb_bind_get_extra_info(info)
            .cast::<Arc<Builtins>>()
            .as_ref()
    }
    .ok_or_else(|| E::from_panic("the function has no extra info".to_owned()))
}

/// The file system of the client context of the bind in progress.
pub(crate) fn file_system_of<E: FromPanic>(context: &ClientContext) -> Result<FileSystem, E> {
    context
        .file_system()
        .ok_or_else(|| no_context("file system"))
}

/// # Safety
///
/// `info` must be the live bind info of `read_x12`.
unsafe fn bind_with(info: ffi::duckdb_bind_info) -> Result<(), ReadError> {
    // SAFETY: `info` is the live bind info (caller contract).
    let builtins = unsafe { extra_info::<ReadError>(info) }?;
    // SAFETY: as above.
    let options = unsafe { Options::of_bind(info) }?;
    // SAFETY: as above; the context is dropped when this function returns,
    // after the bind data holding the file system is built.
    let context = unsafe { ClientContext::of_bind(info) }
        .ok_or_else(|| no_context::<ReadError>("client context"))?;
    let bound = bound_of(builtins, options, &context)?;
    // SAFETY: as above.
    unsafe { add_columns(info, &bound) }?;
    // SAFETY: `info` is live; DuckDB owns the box from here and frees it
    // with `drop_box::<Bound>`.
    unsafe {
        ffi::duckdb_bind_set_bind_data(
            info,
            Box::into_raw(Box::new(bound)).cast(),
            Some(drop_box::<Bound>),
        );
    }
    Ok(())
}

/// What the bind settles from the call's options: the spec's schema, the
/// table and the files, read through the context's file system.
fn bound_of(
    builtins: &Arc<Builtins>,
    options: Options,
    context: &ClientContext,
) -> Result<Bound, ReadError> {
    let schema = options
        .spec
        .schema(builtins, || file_system_of::<ReadError>(context))?;
    let mask = (options.mask.as_ref())
        .map(|mask| mask.over(schema.spec()))
        .transpose()?;
    let shape = Shape::of(&schema, &options, mask.as_ref())?;
    let file_system = file_system_of::<ReadError>(context)?;
    let files = files::resolve(&options.paths, &CallerSettings::of(context), &file_system)?;
    Ok(Bound {
        files,
        file_system,
        builtins: Arc::clone(builtins),
        source: shape.source,
        table: shape.table,
        columns: shape.columns,
        types: shape.types,
        spec: options.spec.bound_spec(&schema),
        filename: options.filename,
        ignore_errors: options.ignore_errors,
        binary: options.binary,
        mask,
        delimiters: options.delimiters,
    })
}

/// Adds the result columns of `bound` to the bind: the flat table's, or the
/// one column of `*`, then the file name column when `filename` is set.
///
/// # Safety
///
/// `info` must be the live bind info of the running bind callback.
unsafe fn add_columns(info: ffi::duckdb_bind_info, bound: &Bound) -> Result<(), ReadError> {
    for ((column, _), sql) in bound.columns.iter().zip(&bound.types) {
        // SAFETY: `info` is the live bind info (caller contract).
        unsafe { add_column(info, column, &sql.logical_type()) }?;
    }
    if let Source::Every(nested) = &bound.source {
        let kind = types::nested_type(nested, bound.binary, (EVERY_TABLE, TABLES_COLUMN));
        // SAFETY: as above.
        kind.and_then(|kind| unsafe { add_column(info, TABLES_COLUMN, &kind) })?;
    }
    if bound.filename {
        // SAFETY: as above.
        unsafe { add_column(info, FILENAME_COLUMN, &SqlType::Varchar.logical_type()) }?;
    }
    Ok(())
}

/// Adds one result column to the bind.
///
/// # Safety
///
/// `info` must be the live bind info of the running bind callback.
unsafe fn add_column(
    info: ffi::duckdb_bind_info,
    name: &str,
    kind: &LogicalType,
) -> Result<(), ReadError> {
    let c_name = CString::new(name).map_err(|_| ReadError::Internal {
        message: format!("the column name {name:?} holds a NUL byte"),
    })?;
    // SAFETY: `info` is the live bind info (caller contract); DuckDB copies
    // the name and type.
    unsafe { ffi::duckdb_bind_add_result_column(info, c_name.as_ptr(), kind.raw()) };
    Ok(())
}

unsafe extern "C" fn init<N: Registered>(info: ffi::duckdb_init_info) {
    let result = guarded(|| -> Result<(), ReadError> {
        let state = Box::new(Mutex::new(Scan::default()));
        // SAFETY: DuckDB passes a live init info; it owns the box from here
        // and frees it with `drop_box`.
        unsafe {
            ffi::duckdb_init_set_max_threads(info, 1);
            ffi::duckdb_init_set_init_data(
                info,
                Box::into_raw(state).cast(),
                Some(drop_box::<Mutex<Scan>>),
            );
        }
        Ok(())
    });
    if let Err(error) = result {
        let message = N::message(&error);
        // SAFETY: as above; DuckDB copies the message.
        unsafe { ffi::duckdb_init_set_error(info, message.as_ptr()) };
    }
}

unsafe extern "C" fn scan<N: Registered>(
    info: ffi::duckdb_function_info,
    output: ffi::duckdb_data_chunk,
) {
    // SAFETY: DuckDB passes the live function info and output chunk of a
    // `read_x12` scan.
    let result = guarded(|| unsafe { scan_with(info, output) });
    match result {
        Ok(len) => {
            // SAFETY: as above.
            unsafe { ffi::duckdb_data_chunk_set_size(output, len as ffi::idx_t) };
        }
        Err(error) => {
            let message = N::message(&error);
            // SAFETY: as above; DuckDB copies the message.
            unsafe { ffi::duckdb_function_set_error(info, message.as_ptr()) };
        }
    }
}

/// # Safety
///
/// `info` and `output` must be the live function info and chunk of a
/// `read_x12` scan.
unsafe fn scan_with(
    info: ffi::duckdb_function_info,
    output: ffi::duckdb_data_chunk,
) -> Result<usize, ReadError> {
    let missing = |what: &str| ReadError::Internal {
        message: format!("the scan has no {what}"),
    };
    // SAFETY: the bind data of `read_x12` is the `Bound` set by `bind_with`
    // and its init data the `Mutex<Scan>` set by `init`; both live until the
    // scan ends.
    let (bound, state) = unsafe {
        (
            ffi::duckdb_function_get_bind_data(info)
                .cast::<Bound>()
                .as_ref(),
            ffi::duckdb_function_get_init_data(info)
                .cast::<Mutex<Scan>>()
                .as_ref(),
        )
    };
    let bound = bound.ok_or_else(|| missing("bind data"))?;
    let state = state.ok_or_else(|| missing("init data"))?;
    let mut scan = state.lock().map_err(|_| ReadError::Internal {
        message: "the scan state was poisoned by an earlier panic".to_owned(),
    })?;
    // SAFETY: `output` is the scan's chunk (caller contract).
    unsafe { scan.next_chunk(bound, output) }
}

#[cfg(test)]
mod tests;
