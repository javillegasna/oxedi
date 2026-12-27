//! The `x12` copy format: `COPY (query) TO 'file' (FORMAT x12, …)`
//! writes the query's tables as one 835 interchange with the core's writer.
//! `edi835` is the same format under its other name.
//!
//! The query returns one STRUCT column whose fields are tables of the spec,
//! each a list of structs with the table's columns (`SELECT {'claims':
//! (SELECT list(c ORDER BY c."row") FROM claims c)}`); several query rows concatenate. The
//! bind reads the options (the envelope and the spec) and binds each
//! field of the STRUCT to its table; the sink appends every chunk's rows;
//! the finalize writes, and opens the target only after the writer
//! accepted the tables, so a refusal does not open it. What DuckDB then
//! does with a target of a failed `COPY` is its own: with a local path and
//! its temporary file an existing file stays as it was; otherwise it may
//! remove the target depending on its version. Every callback catches panics,
//! so none unwinds into DuckDB.
//!
//! - `mod.rs`: registration and the bind, init, sink and finalize callbacks.
//! - `error.rs`: the errors the format reports.
//! - `options.rs`: the options and the envelope they make; its `delimiters`
//!   STRUCT is `read_x12`'s too.
//! - `read.rs`: the options read from DuckDB's value.
//! - `input.rs`: the query's column bound to the spec's tables.
//! - `nested.rs`: the lists and structs of the rows' fields.
//! - `sink.rs`: the rows of one input chunk.
//! - `convert.rs`: DuckDB values to the spec's column types.

mod convert;
mod error;
mod input;
mod nested;
mod options;
mod read;
mod sink;

use std::ffi::{CStr, CString};
use std::sync::{Arc, Mutex, MutexGuard};

use libduckdb_sys as ffi;
use oxedi_core::api::{ColumnData, Envelope, Table, Tables, write};

use crate::builtins::{Builtins, SpecSchema};
use crate::files::ClientContext;
use crate::function::{Registered, drop_box, guarded};
use crate::options::SpecOption;
use crate::types::LogicalType;
use error::{ALIAS, CopyError, FORMAT};
use input::{BoundField, BoundTable};
use options::Settings;

pub(crate) use error::DelimitersError;
pub(crate) use options::{Kind, OptionValue, delimiters};
pub(crate) use read::option_value;

/// The format under its own name.
struct X12;

impl Registered for X12 {
    const NAME: &'static str = FORMAT;
    const WRITTEN: &'static str = FORMAT;
}

/// The format under its other name.
struct Edi835;

impl Registered for Edi835 {
    const NAME: &'static str = ALIAS;
    const WRITTEN: &'static str = FORMAT;
}

/// Registers the `x12` copy format on `connection` under both of its names,
/// with `builtins` as the function's extra info.
///
/// # Safety
///
/// `connection` must be a live connection; the C API must be initialized.
pub unsafe fn register(
    connection: ffi::duckdb_connection,
    builtins: Arc<Builtins>,
) -> Result<(), String> {
    // SAFETY: `connection` is live (caller contract).
    unsafe { register_as::<X12>(connection, Arc::clone(&builtins)) }?;
    // SAFETY: as above.
    unsafe { register_as::<Edi835>(connection, builtins) }
}

/// Registers the format under the name `N`.
///
/// # Safety
///
/// `connection` must be a live connection; the C API must be initialized.
unsafe fn register_as<N: Registered>(
    connection: ffi::duckdb_connection,
    builtins: Arc<Builtins>,
) -> Result<(), String> {
    let name = CString::new(N::NAME).map_err(|err| err.to_string())?;
    let function = CopyFunction::new();
    // SAFETY: `function` is the live handle created above; DuckDB copies the
    // name, and owns the extra info from here, freeing it with `drop_box`.
    unsafe {
        ffi::duckdb_copy_function_set_name(function.0, name.as_ptr());
        let extra = Box::into_raw(Box::new(builtins));
        ffi::duckdb_copy_function_set_extra_info(
            function.0,
            extra.cast(),
            Some(drop_box::<Arc<Builtins>>),
        );
        ffi::duckdb_copy_function_set_bind(function.0, Some(bind::<N>));
        ffi::duckdb_copy_function_set_global_init(function.0, Some(global_init::<N>));
        ffi::duckdb_copy_function_set_sink(function.0, Some(sink::<N>));
        ffi::duckdb_copy_function_set_finalize(function.0, Some(finalize::<N>));
    }
    // SAFETY: both handles are live; DuckDB copies the function into the
    // catalog, extra info included.
    let state = unsafe { ffi::duckdb_register_copy_function(connection, function.0) };
    if state == ffi::duckdb_state_DuckDBSuccess {
        Ok(())
    } else {
        Err(format!("the format {} could not be registered", N::NAME))
    }
}

/// A copy function handle, destroyed on drop.
struct CopyFunction(ffi::duckdb_copy_function);

impl CopyFunction {
    fn new() -> CopyFunction {
        // SAFETY: creating a copy function has no precondition.
        CopyFunction(unsafe { ffi::duckdb_create_copy_function() })
    }
}

impl Drop for CopyFunction {
    fn drop(&mut self) {
        // SAFETY: the handle was created by DuckDB and is destroyed once.
        unsafe { ffi::duckdb_destroy_copy_function(&mut self.0) };
    }
}

/// What the bind settled: the spec, the envelope and the input tables.
struct Bound {
    schema: SpecSchema,
    envelope: Envelope,
    tables: Vec<BoundTable>,
    /// The first file DuckDB asked this bind for. Asking for another one
    /// is what per-thread and partitioned output do; running the same
    /// statement again asks for the same file.
    target: Mutex<Option<String>>,
}

impl Bound {
    /// Takes `path` as the one file of this bind; a different one is refused.
    fn claim(&self, path: &str) -> Result<(), CopyError> {
        let mut target = self.target.lock().map_err(|_| CopyError::Internal {
            message: "the target was poisoned by an earlier panic".to_owned(),
        })?;
        match target.as_deref() {
            Some(first) if first != path => Err(CopyError::SecondFile {
                path: path.to_owned(),
            }),
            Some(_) => Ok(()),
            None => {
                *target = Some(path.to_owned());
                Ok(())
            }
        }
    }

    /// The bound tables with their columns and no rows.
    fn empty_tables(&self) -> Vec<Table> {
        self.tables
            .iter()
            .map(|table| {
                let empty =
                    |field: &BoundField| (field.name.clone(), ColumnData::new(field.kind.clone()));
                Table::with_columns(table.table.clone(), table.fields.iter().map(empty))
            })
            .collect()
    }
}

/// The state of one `COPY`: the target and the tables built so far.
struct State {
    path: String,
    tables: Mutex<Vec<Table>>,
}

impl State {
    /// The tables built so far, locked.
    fn lock(&self) -> Result<MutexGuard<'_, Vec<Table>>, CopyError> {
        self.tables.lock().map_err(|_| CopyError::Internal {
            message: "the tables were poisoned by an earlier panic".to_owned(),
        })
    }
}

/// The bind data and the global state a callback received, both required.
fn parts<'a>(
    bound: Option<&'a Bound>,
    state: Option<&'a State>,
) -> Result<(&'a Bound, &'a State), CopyError> {
    let bound = bound.ok_or_else(|| missing("bind data"))?;
    let state = state.ok_or_else(|| missing("global state"))?;
    Ok((bound, state))
}

fn missing(what: &str) -> CopyError {
    CopyError::Internal {
        message: format!("DuckDB gave no {what}"),
    }
}

unsafe extern "C" fn bind<N: Registered>(info: ffi::duckdb_copy_function_bind_info) {
    // SAFETY: DuckDB passes a live bind info to the bind callback.
    if let Err(error) = guarded(|| unsafe { bind_with(info) }) {
        let message = N::message(&error);
        // SAFETY: as above; DuckDB copies the message.
        unsafe { ffi::duckdb_copy_function_bind_set_error(info, message.as_ptr()) };
    }
}

/// The type of each column the `COPY` writes.
///
/// # Safety
///
/// `info` must be the live bind info of the copy format.
unsafe fn input_columns(
    info: ffi::duckdb_copy_function_bind_info,
) -> Result<Vec<input::InputColumn>, CopyError> {
    // SAFETY: `info` is live (caller contract).
    let count = unsafe { ffi::duckdb_copy_function_bind_get_column_count(info) };
    (0..count)
        .map(|index| {
            // SAFETY: `index` is below the column count; the type returned is
            // owned by the guard, which destroys it.
            let kind = unsafe {
                LogicalType::owned(ffi::duckdb_copy_function_bind_get_column_type(info, index))
            }
            .ok_or_else(|| missing("column type"))?;
            // SAFETY: `kind` is live.
            Ok(unsafe { input::column_of(&kind) })
        })
        .collect()
}

/// The schema of the spec the options name; the package files are read
/// through the file system of the bind's client context, which is asked for
/// only when `spec` names packages.
///
/// # Safety
///
/// `info` must be the live bind info of the copy format.
unsafe fn schema_of(
    info: ffi::duckdb_copy_function_bind_info,
    spec: &SpecOption,
    builtins: &Builtins,
) -> Result<SpecSchema, CopyError> {
    spec.schema(builtins, || {
        // SAFETY: `info` is live (caller contract); the wrapper is owned
        // here and dropped when the file system is returned.
        let context = unsafe {
            ClientContext::owned(ffi::duckdb_copy_function_bind_get_client_context(info))
        }
        .ok_or_else(|| missing("client context"))?;
        context.file_system().ok_or_else(|| missing("file system"))
    })
}

/// # Safety
///
/// `info` must be the live bind info of the copy format.
unsafe fn bind_with(info: ffi::duckdb_copy_function_bind_info) -> Result<(), CopyError> {
    // SAFETY: the extra info is the `Arc<Builtins>` set at registration,
    // alive as long as the function.
    let builtins = unsafe {
        ffi::duckdb_copy_function_bind_get_extra_info(info)
            .cast::<Arc<Builtins>>()
            .as_ref()
    }
    .ok_or_else(|| missing("extra info"))?;
    // SAFETY: `info` is the live bind info (caller contract).
    let given = unsafe { read::options(info) };
    let settings = Settings::parse(&given)?;
    // SAFETY: `info` is live (caller contract).
    let schema = unsafe { schema_of(info, &settings.spec, builtins) }?;
    // SAFETY: `info` is live (caller contract).
    let columns = unsafe { input_columns(info) }?;
    let tables = input::bind(&schema, &columns)?;
    let bound = Bound {
        schema,
        envelope: settings.envelope,
        tables,
        target: Mutex::new(None),
    };
    // SAFETY: `info` is live; DuckDB owns the box from here and frees it
    // with `drop_box::<Bound>`.
    unsafe {
        ffi::duckdb_copy_function_bind_set_bind_data(
            info,
            Box::into_raw(Box::new(bound)).cast(),
            Some(drop_box::<Bound>),
        );
    }
    Ok(())
}

unsafe extern "C" fn global_init<N: Registered>(info: ffi::duckdb_copy_function_global_init_info) {
    let result = guarded(|| -> Result<(), CopyError> {
        // SAFETY: the bind data is the `Bound` set by `bind_with`, alive
        // until the copy ends; the path is a C string DuckDB owns during the
        // call, copied here.
        let (bound, path) = unsafe {
            (
                ffi::duckdb_copy_function_global_init_get_bind_data(info)
                    .cast::<Bound>()
                    .as_ref(),
                ffi::duckdb_copy_function_global_init_get_file_path(info),
            )
        };
        let bound = bound.ok_or_else(|| missing("bind data"))?;
        if path.is_null() {
            return Err(missing("file path"));
        }
        // SAFETY: `path` is a live NUL-terminated string (checked non-null).
        let path = unsafe { CStr::from_ptr(path) }
            .to_string_lossy()
            .into_owned();
        bound.claim(&path)?;
        let state = State {
            path,
            tables: Mutex::new(bound.empty_tables()),
        };
        // SAFETY: `info` is live; DuckDB owns the box from here and frees
        // it with `drop_box::<State>`.
        unsafe {
            ffi::duckdb_copy_function_global_init_set_global_state(
                info,
                Box::into_raw(Box::new(state)).cast(),
                Some(drop_box::<State>),
            );
        }
        Ok(())
    });
    if let Err(error) = result {
        let message = N::message(&error);
        // SAFETY: DuckDB passes a live info and copies the message.
        unsafe { ffi::duckdb_copy_function_global_init_set_error(info, message.as_ptr()) };
    }
}

unsafe extern "C" fn sink<N: Registered>(
    info: ffi::duckdb_copy_function_sink_info,
    input: ffi::duckdb_data_chunk,
) {
    let result = guarded(|| -> Result<(), CopyError> {
        // SAFETY: the bind data and global state are the `Bound` and `State`
        // set above, alive until the copy ends.
        let (bound, state) = unsafe {
            (
                ffi::duckdb_copy_function_sink_get_bind_data(info)
                    .cast::<Bound>()
                    .as_ref(),
                ffi::duckdb_copy_function_sink_get_global_state(info)
                    .cast::<State>()
                    .as_ref(),
            )
        };
        let (bound, state) = parts(bound, state)?;
        let mut tables = state.lock()?;
        // SAFETY: `input` is the flattened chunk of the bound tables.
        unsafe { sink::append(input, &bound.tables, &mut tables) }
    });
    if let Err(error) = result {
        let message = N::message(&error);
        // SAFETY: DuckDB passes a live info and copies the message.
        unsafe { ffi::duckdb_copy_function_sink_set_error(info, message.as_ptr()) };
    }
}

unsafe extern "C" fn finalize<N: Registered>(info: ffi::duckdb_copy_function_finalize_info) {
    // SAFETY: DuckDB passes a live finalize info.
    if let Err(error) = guarded(|| unsafe { finalize_with(info) }) {
        let message = N::message(&error);
        // SAFETY: as above; DuckDB copies the message.
        unsafe { ffi::duckdb_copy_function_finalize_set_error(info, message.as_ptr()) };
    }
}

/// # Safety
///
/// `info` must be the live finalize info of the copy format.
unsafe fn finalize_with(info: ffi::duckdb_copy_function_finalize_info) -> Result<(), CopyError> {
    // SAFETY: the bind data and global state are the `Bound` and `State`
    // set above, alive until the copy ends.
    let (bound, state) = unsafe {
        (
            ffi::duckdb_copy_function_finalize_get_bind_data(info)
                .cast::<Bound>()
                .as_ref(),
            ffi::duckdb_copy_function_finalize_get_global_state(info)
                .cast::<State>()
                .as_ref(),
        )
    };
    let (bound, state) = parts(bound, state)?;
    let tables = std::mem::take(&mut *state.lock()?);
    let bytes = write(bound.schema.spec(), &Tables::new(tables), &bound.envelope)
        .map_err(CopyError::Write)?;
    // SAFETY: `info` is live (caller contract).
    unsafe { write_file(info, &state.path, &bytes) }
}

/// Writes `bytes` to `path` through the file system of the call.
///
/// # Safety
///
/// `info` must be the live finalize info of the copy format.
unsafe fn write_file(
    info: ffi::duckdb_copy_function_finalize_info,
    path: &str,
    bytes: &[u8],
) -> Result<(), CopyError> {
    // SAFETY: `info` is live (caller contract); the wrapper is owned here
    // and dropped before this function returns.
    let context = unsafe {
        ClientContext::owned(ffi::duckdb_copy_function_finalize_get_client_context(info))
    }
    .ok_or_else(|| missing("client context"))?;
    let file_system = context
        .file_system()
        .ok_or_else(|| missing("file system"))?;
    file_system
        .write_all(path, bytes)
        .map_err(|failure| CopyError::Output {
            path: path.to_owned(),
            step: failure.step,
            message: failure.message,
        })
}

#[cfg(test)]
mod tests;
