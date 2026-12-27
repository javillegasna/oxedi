//! The scan of `read_x12`: one file at a time is read, parsed and kept
//! until all its rows of the bound table have been emitted, in chunks of at
//! most DuckDB's vector size.
//!
//! - `mod.rs`: what the bind produced ([`Bound`]), where its rows come
//!   from ([`Source`]) and the scan state ([`Scan`]).
//! - `load.rs`: one file read and checked into the rows of the bound table.
//! - `write.rs`: copying a core column into a DuckDB vector.
//! - `every.rs`: the `*` table, one row per file holding every table.

mod every;
mod load;
mod write;

use std::sync::Arc;

use libduckdb_sys as ffi;
use oxedi_core::api::{
    Builtin, ChosenSpec, ColumnType, DelimiterChoice, Identity, Mask, NestedType, ROW_COLUMN, Spec,
    SpecChoice, Table, TableSource, Tables, UnknownBuiltin, builtin,
};

use crate::builtins::Builtins;
use crate::error::ReadError;
use crate::files::FileSystem;
use crate::types::SqlType;
use load::load;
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
    /// A table the core reads alone: one of the spec's, or one about the
    /// file itself.
    Table(TableSource),
    /// The `diagnostics` table.
    Diagnostics,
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
    /// named a version or a guide.
    Given(Arc<Spec>, Option<&'static Builtin>),
}

impl BoundSpec {
    /// The spec the columns were bound with: the default built-in for
    /// `Declared`, else the one given. Every file must be of its transaction
    /// set.
    pub fn columns_spec(&self) -> Result<&Spec, UnknownBuiltin> {
        match self {
            BoundSpec::Declared { bound } => builtin(*bound).map(|known| known.spec.as_ref()),
            BoundSpec::Given(spec, _) => Ok(spec),
        }
    }

    /// The built-in a file was read with, when it was one.
    pub fn builtin_of<G>(&self, chosen: &ChosenSpec<G>) -> Option<&'static Builtin> {
        match self {
            BoundSpec::Declared { .. } => chosen.builtin(),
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
#[cfg(test)]
mod tests;
