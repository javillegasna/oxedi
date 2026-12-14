//! The scan of `read_835`: one file at a time is read, parsed and kept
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
    Builtin, ChosenSpec, ColumnType, DelimiterChoice, Document, Identity, Mask, NestedType,
    ROW_COLUMN, RowError, SegmentChoice, Spec, SpecChoice, Table, Tables, UnknownVersion, builtin,
    elements_table, file_table, segments_table,
};

use crate::builtins::Builtins;
use crate::error::ReadError;
use crate::files::FileSystem;
use crate::types::SqlType;
use load::{chosen_builtin, load};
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
    /// A table about the file itself.
    About(FileTable),
    /// The `*` table, whose one column has this type.
    Every(NestedType),
}

impl Source {
    /// This source reading the segments `chosen`: a table with a row per
    /// segment builds those alone, and any table reads every segment. `None`
    /// for a range of segments of a table that has no row per segment.
    pub fn of_segments(self, chosen: SegmentChoice) -> Option<Source> {
        match (self, chosen) {
            (Source::About(table), _) => table.of_segments(chosen).map(Source::About),
            (other, SegmentChoice::Every) => Some(other),
            (_, SegmentChoice::Range { .. }) => None,
        }
    }
}

/// A table about the file itself, which binds no column of a spec: a file of
/// any transaction set gives its own rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileTable {
    /// The `file` table.
    File,
    /// The `segments` table, of the segments chosen.
    Segments(SegmentChoice),
    /// The `elements` table, of the segments chosen.
    Elements(SegmentChoice),
}

impl FileTable {
    /// This table of the segments `chosen`; `None` for a range of segments
    /// of `file`, which has one row.
    fn of_segments(self, chosen: SegmentChoice) -> Option<FileTable> {
        match (self, chosen) {
            (FileTable::Segments(_), _) => Some(FileTable::Segments(chosen)),
            (FileTable::Elements(_), _) => Some(FileTable::Elements(chosen)),
            (FileTable::File, SegmentChoice::Every) => Some(FileTable::File),
            (FileTable::File, SegmentChoice::Range { .. }) => None,
        }
    }

    /// The table's rows for `document`, read with the spec it `chosen`.
    fn rows<G: std::ops::Deref<Target = Spec>>(
        self,
        bound: &Bound,
        chosen: &ChosenSpec<G>,
        document: &Document<'_>,
    ) -> Result<Table, RowError> {
        let (spec, mask) = (chosen.spec(), bound.mask.as_ref());
        match self {
            FileTable::File => file_table(bound.spec.builtin_of(chosen), document),
            FileTable::Segments(chosen) => segments_table(spec, document, chosen, mask),
            FileTable::Elements(chosen) => elements_table(spec, document, chosen, mask),
        }
    }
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
#[cfg(test)]
mod tests;
