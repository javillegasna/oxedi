//! The scan of `read_835`: one file at a time is read, parsed and kept
//! until all its rows of the bound table have been emitted, in chunks of at
//! most DuckDB's vector size.
//!
//! - `mod.rs`: what the bind produced ([`Bound`]) and the scan state
//!   ([`Scan`]).
//! - `write.rs`: copying a core column into a DuckDB vector.
//! - `every.rs`: the `*` table, one row per file holding every table.

mod every;
mod write;

use std::sync::Arc;

use libduckdb_sys as ffi;
use oxedi_core::api::{
    Builtin, ChosenSpec, ColumnType, DelimiterChoice, Document, DocumentError, Identity, Mask,
    NestedType, ROW_COLUMN, ReadOptions, RowError, Spec, SpecChoice, Table, Tables, UnknownVersion,
    builtin, check_transaction, elements_table, every_type, file_table, read, read_tables,
    segments_table,
};

use crate::builtins::{Builtins, SpecSchema};
use crate::diagnostics;
use crate::error::ReadError;
use crate::files::FileSystem;
use crate::types::SqlType;
use write::Place;
pub(crate) use write::Vector;

/// Everything the bind settled, read by the scan.
#[derive(Debug)]
pub struct Bound {
    /// The files to read, in order.
    pub files: Vec<String>,
    /// The client context's file system.
    pub file_system: FileSystem,
    /// The built-in specs.
    pub builtins: Arc<Builtins>,
    /// The table to emit.
    pub table: String,
    /// The table's columns as bound: name and core type; none for `*`.
    pub columns: Vec<(String, ColumnType)>,
    /// The DuckDB type of each column.
    pub types: Vec<SqlType>,
    /// The spec the call reads with.
    pub spec: BoundSpec,
    /// Whether a `filename` column follows the table's columns.
    pub filename: bool,
    /// Where the table's rows come from.
    pub source: Source,
    /// Whether a file that cannot be parsed is reported instead of failing:
    /// as one row of `diagnostics`, and as no rows of any other table.
    pub ignore_errors: bool,
    /// Whether text columns are BLOB instead of VARCHAR.
    pub binary: bool,
    /// The mask that hides patient data, when one was asked for.
    pub mask: Option<Mask>,
    /// Where each file's delimiters come from.
    pub delimiters: DelimiterChoice,
}

/// Where the rows of the bound table come from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Source {
    /// A table of the spec.
    Spec,
    /// The `diagnostics` table.
    Diagnostics,
    /// The `file` table.
    File,
    /// The `segments` table.
    Segments,
    /// The `elements` table.
    Elements,
    /// The `*` table, whose one column has this type.
    Every(NestedType),
}

/// The spec a bind reads with.
#[derive(Debug, Clone)]
pub enum BoundSpec {
    /// Each file uses the built-in version it declares; the columns were
    /// bound with the built-in `bound` names.
    Declared {
        /// The built-in whose spec the columns were bound with.
        bound: Identity<'static>,
    },
    /// Every file uses this spec, which is `Some` built-in when the call
    /// named a version.
    Given(Arc<Spec>, Option<&'static Builtin>),
}

impl BoundSpec {
    /// The spec the columns were bound with: the default built-in for
    /// `Declared`, else the one given. Every file must be of its transaction
    /// set.
    pub fn columns_spec(&self) -> Result<&Spec, UnknownVersion> {
        match self {
            BoundSpec::Declared { bound } => builtin(*bound).map(|known| known.spec.as_ref()),
            BoundSpec::Given(spec, _) => Ok(spec),
        }
    }

    /// The built-in a file was read with, when it was one.
    pub fn builtin_of<G>(&self, chosen: &ChosenSpec<G>) -> Option<&'static Builtin> {
        match self {
            BoundSpec::Declared { .. } => chosen_builtin(chosen),
            BoundSpec::Given(_, named) => *named,
        }
    }

    /// The choice a read makes over the file's segments.
    pub fn choice(&self) -> SpecChoice<Arc<Spec>> {
        match self {
            BoundSpec::Declared { .. } => SpecChoice::Declared,
            BoundSpec::Given(spec, _) => SpecChoice::Given(Arc::clone(spec)),
        }
    }
}

/// The rows one file gives: a flat table's, or the one row of `*`.
#[derive(Debug)]
enum Rows {
    Table(Table),
    Every(Tables),
}

impl Rows {
    fn len(&self) -> usize {
        match self {
            Rows::Table(table) => table.len(),
            Rows::Every(_) => 1,
        }
    }
}

/// The rows of the file being emitted.
#[derive(Debug)]
struct Loaded {
    /// Index of the file in [`Bound::files`].
    file: usize,
    rows: Rows,
    /// Rows already emitted.
    emitted: usize,
}

/// Where the scan is.
#[derive(Debug, Default)]
pub struct Scan {
    /// Index of the next file to load.
    next_file: usize,
    current: Option<Loaded>,
}

impl Scan {
    /// Fills `output` with the next rows, or leaves it empty when every file
    /// has been emitted.
    ///
    /// # Safety
    ///
    /// `output` must be the chunk DuckDB passed to the running scan callback
    /// of the bind that produced `bound`.
    pub unsafe fn next_chunk(
        &mut self,
        bound: &Bound,
        output: ffi::duckdb_data_chunk,
    ) -> Result<usize, ReadError> {
        // SAFETY: reading the vector size has no precondition.
        let capacity = usize::try_from(unsafe { ffi::duckdb_vector_size() }).unwrap_or(0);
        loop {
            let pending = (self.current.as_ref())
                .map_or(0, |loaded| loaded.rows.len().saturating_sub(loaded.emitted));
            if pending > 0 {
                break;
            }
            let Some(file) = bound.files.get(self.next_file) else {
                self.current = None;
                return Ok(0);
            };
            let rows = load(bound, file)?;
            self.current = Some(Loaded {
                file: self.next_file,
                rows,
                emitted: 0,
            });
            self.next_file += 1;
        }
        let Some(loaded) = self.current.as_mut() else {
            return Ok(0);
        };
        let file = bound.files.get(loaded.file).map_or("", String::as_str);
        let table = match &loaded.rows {
            Rows::Table(table) => table,
            Rows::Every(tables) => {
                loaded.emitted = 1;
                // SAFETY: `output` is the scan's chunk (caller contract) of
                // a bind of `*`, whose rows these are.
                return unsafe { every::fill(bound, output, tables, file) };
            }
        };
        let start = loaded.emitted;
        let len = table.len().saturating_sub(start).min(capacity);
        for (index, ((name, data), sql)) in table.columns().iter().zip(&bound.types).enumerate() {
            // SAFETY: `output` is the scan's chunk (caller contract), whose
            // columns are the bound ones: table columns first.
            let mut vector = unsafe { Vector::of(output, index, capacity) };
            let place = Place {
                file,
                table: &bound.table,
                column: name,
                rows: table.column(ROW_COLUMN),
            };
            vector.fill(data, *sql, start, len, &place)?;
        }
        if bound.filename {
            // SAFETY: as above; the `filename` column follows the table's.
            let mut vector = unsafe { Vector::of(output, bound.columns.len(), capacity) };
            vector.fill_text(len, file);
        }
        loaded.emitted = start + len;
        Ok(len)
    }
}

/// Reads one file for the bound table: its rows, for `diagnostics` the
/// diagnostics of the file, for `file` its one row, or for `*` its tables.
fn load(bound: &Bound, file: &str) -> Result<Rows, ReadError> {
    let bytes = bound.file_system.read_all(file)?;
    rows_of(bound, file, &bytes)
}

/// The rows of the bound table: one arm per source.
fn rows_of(bound: &Bound, file: &str, bytes: &[u8]) -> Result<Rows, ReadError> {
    let mut table = match &bound.source {
        Source::Every(nested) => return every::rows_of(bound, nested, file, bytes),
        Source::Diagnostics => diagnostics_of(bound, file, bytes),
        Source::Spec => table_of(bound, file, bytes),
        Source::File => opened_table(bound, file, bytes, |chosen, document| {
            file_table(bound.spec.builtin_of(chosen), document)
        }),
        Source::Segments => opened_table(bound, file, bytes, |chosen, document| {
            segments_table(chosen.spec(), document, bound.mask.as_ref())
        }),
        Source::Elements => opened_table(bound, file, bytes, |chosen, document| {
            elements_table(chosen.spec(), document, bound.mask.as_ref())
        }),
    }?;
    // The vectors take binary buffers: a coded column (the loop names of
    // `edges`) is spelled out once per file.
    table.spell_out().map_err(|err| ReadError::Internal {
        message: format!("{file:?}: {err}"),
    })?;
    Ok(Rows::Table(table))
}

/// The diagnostics of a file read with every table filled: a text value too
/// large to store is a diagnostic of the table that would hold it.
fn diagnostics_of(bound: &Bound, file: &str, bytes: &[u8]) -> Result<Table, ReadError> {
    let options = ReadOptions {
        spec: bound.spec.choice(),
        delimiters: bound.delimiters,
        mask: bound.mask.as_ref(),
    };
    match read(bytes, options) {
        Ok(reading) => {
            of_bound_transaction(
                &bound.spec,
                chosen_builtin(&reading.spec),
                file,
                &reading.document,
            )?;
            diagnostics::of_diagnostics(&reading.diagnostics)
        }
        Err(source) => unparsable(bound, file, bytes, source),
    }
}

/// A file indexed with the spec it chose, or the table a file that cannot be
/// parsed gives instead.
enum Opened<'a> {
    Read(Document<'a>, ChosenSpec),
    Skipped(Table),
}

/// Indexes `bytes` and chooses the spec the bound call reads them with.
fn open<'a>(bound: &Bound, file: &str, bytes: &'a [u8]) -> Result<Opened<'a>, ReadError> {
    match bound.delimiters.document(bytes) {
        Ok(document) => {
            let chosen = bound.spec.choice().choose(document.segments());
            Ok(Opened::Read(document, chosen))
        }
        Err(source) => unparsable(bound, file, bytes, source).map(Opened::Skipped),
    }
}

/// A file opened once its spec is checked to project the bound table with
/// the bound columns, or what it gives when it cannot be parsed.
fn checked<'a>(bound: &Bound, file: &str, bytes: &'a [u8]) -> Result<Opened<'a>, ReadError> {
    let opened = open(bound, file, bytes)?;
    if let Opened::Read(document, chosen) = &opened {
        of_bound_transaction(&bound.spec, chosen_builtin(chosen), file, document)?;
        if let (ChosenSpec::Builtin(builtin), BoundSpec::Declared { bound: identity }) =
            (chosen, &bound.spec)
        {
            check_schema(bound, file, identity, builtin)?;
        }
    }
    Ok(opened)
}

/// The bound table of a file, once its spec is checked.
fn table_of(bound: &Bound, file: &str, bytes: &[u8]) -> Result<Table, ReadError> {
    let (document, chosen) = match checked(bound, file, bytes)? {
        Opened::Read(document, chosen) => (document, chosen),
        Opened::Skipped(table) => return Ok(table),
    };
    project(
        chosen.spec(),
        &document,
        &bound.table,
        file,
        bound.mask.as_ref(),
    )
}

/// A table about the file itself (`file`, `segments`, `elements`) made by `build` from
/// the document and the spec it chose. It binds no column of a spec, so the
/// transaction set is not checked: a file of any set gives its own rows.
fn opened_table(
    bound: &Bound,
    file: &str,
    bytes: &[u8],
    build: impl FnOnce(&ChosenSpec, &Document<'_>) -> Result<Table, RowError>,
) -> Result<Table, ReadError> {
    match open(bound, file, bytes)? {
        Opened::Skipped(table) => Ok(table),
        Opened::Read(document, chosen) => {
            build(&chosen, &document).map_err(|error| ReadError::Internal {
                message: format!("{file:?}: {error}"),
            })
        }
    }
}

/// What a file that cannot be parsed gives: its error, or with
/// `ignore_errors` an empty table, or for `diagnostics` the one row that
/// reports it.
fn unparsable(
    bound: &Bound,
    file: &str,
    bytes: &[u8],
    source: DocumentError,
) -> Result<Table, ReadError> {
    if bound.ignore_errors && !matches!(bound.source, Source::Diagnostics) {
        return Ok(Table::new(bound.table.clone(), bound.columns.clone()));
    }
    let datum = source.datum(bytes).to_vec();
    let error = ReadError::Parse {
        file: file.to_owned(),
        source,
    };
    if bound.ignore_errors {
        return diagnostics::of_unparsable(&error, &datum, bound.binary);
    }
    Err(error)
}

/// The schema of `builtin`, which a file declared.
fn schema_of<'b>(
    bound: &'b Bound,
    file: &str,
    builtin: &'static Builtin,
) -> Result<&'b SpecSchema, ReadError> {
    bound
        .builtins
        .schema_of(builtin)
        .ok_or_else(|| ReadError::Internal {
            message: format!("{file:?}: no schema for version {}", builtin.version.text()),
        })
}

/// The built-in a file chose, when the read chose one.
fn chosen_builtin<G>(chosen: &ChosenSpec<G>) -> Option<&'static Builtin> {
    match chosen {
        ChosenSpec::Builtin(builtin) => Some(builtin),
        ChosenSpec::Given(_) => None,
    }
}

/// Refuses a file of another transaction set than the one the columns were
/// bound with, whatever version it declares or the call names. With no
/// version named, a file that chose a built-in of the bound transaction set
/// (an 835 at 4010) is checked against that built-in, as a read of it alone
/// is, so a wrong header code under its own version stays a diagnostic.
fn of_bound_transaction(
    spec: &BoundSpec,
    chosen: Option<&'static Builtin>,
    file: &str,
    document: &Document<'_>,
) -> Result<(), ReadError> {
    let own = match (spec, chosen) {
        (BoundSpec::Declared { bound }, Some(declared))
            if declared.transaction.as_str() == bound.transaction =>
        {
            Some(declared.spec.as_ref())
        }
        _ => None,
    };
    let checked = match own {
        Some(spec) => spec,
        None => spec.columns_spec().map_err(|error| ReadError::Internal {
            message: format!("{file:?}: the bound built-in is not in the registry: {error}"),
        })?,
    };
    check_transaction(checked, document).map_err(|source| ReadError::OtherTransaction {
        file: file.to_owned(),
        source: Box::new(source),
    })
}

/// Refuses the built-in a file declared when it does not project the bound
/// table with the bound columns, or for `*` every table with the bound type.
fn check_schema(
    bound: &Bound,
    file: &str,
    identity: &Identity<'static>,
    declared: &'static Builtin,
) -> Result<(), ReadError> {
    let same = match &bound.source {
        Source::Every(nested) => every_type(&declared.spec) == *nested,
        _ => schema_of(bound, file, declared)?
            .table(&bound.table)
            .is_some_and(|table| table.columns == bound.columns),
    };
    if same {
        return Ok(());
    }
    Err(ReadError::SchemaMismatch {
        file: file.to_owned(),
        table: bound.table.clone(),
        version: declared.version.text(),
        bound: identity.version.text(),
    })
}

/// Fills the table `name` alone from the document, with the rows a run that
/// fills every table gives it.
fn project(
    spec: &Spec,
    document: &Document<'_>,
    name: &str,
    file: &str,
    mask: Option<&Mask>,
) -> Result<Table, ReadError> {
    read_tables(document, spec, &[name], mask)
        .map_err(|error| ReadError::Internal {
            message: format!("{file:?}: {error}"),
        })?
        .remove(name)
        .ok_or_else(|| ReadError::Internal {
            message: format!("{file:?}: the parsed file has no table {name:?}"),
        })
}

#[cfg(test)]
mod tests;
