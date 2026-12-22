//! `read_table`: one table of a file read alone, and `SegmentRange`, the
//! segments the `segments` and `elements` tables give rows for.
//!
//! The core decides which names are tables, which take a range and which
//! check the transaction set (`TableSource`); this module translates the
//! arguments into that value and the table it reads into a `Table`.

use oxedi_core::api::{
    DelimiterChoice, Mask, NamedTablesError, SegmentChoice, SpecChoice, Table, TableReadError,
    TableSource, TableSourceError, WholeRead, check_transaction,
};
use pyo3::exceptions::{PyKeyError, PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyInt;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pyfunction, gen_stub_pymethods};

use crate::auto::{Choice, PySegmentRangeAuto};
use crate::document::ParseError;
use crate::mask::PyMask;
use crate::parse::{DELIMITERS_FROM_HEADER, DelimitersArg, SPEC_FROM_FILE, SpecArg, copy_input};
use crate::spec::{HeldSpec, SpecError};
use crate::tables::PyTable;

/// The segments a read of the `segments` or `elements` table gives rows for:
/// `count` segments from the 0-based index `first` on. The ones past the
/// file's last segment are left out, so a range that starts there gives no
/// rows.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(
    name = "SegmentRange",
    module = "oxedi",
    eq,
    frozen,
    hash,
    from_py_object
)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PySegmentRange {
    first: usize,
    count: usize,
}

/// A whole number of a `SegmentRange` as `usize`; a negative one, or one
/// past the largest index, is refused with a text naming `what` it is.
fn whole(name: &str, what: &str, value: &Bound<'_, PyInt>) -> PyResult<usize> {
    value.extract::<usize>().map_err(|_| {
        PyValueError::new_err(format!(
            "SegmentRange: {name} must be a whole number from 0 to {}, {what}; found {value}",
            usize::MAX
        ))
    })
}

#[gen_stub_pymethods]
#[pymethods]
impl PySegmentRange {
    #[new]
    fn new(first: &Bound<'_, PyInt>, count: &Bound<'_, PyInt>) -> PyResult<PySegmentRange> {
        Ok(PySegmentRange {
            first: whole("first", "the 0-based index of the first segment", first)?,
            count: whole("count", "how many segments, the first included", count)?,
        })
    }

    /// The 0-based index of the first segment.
    #[getter]
    fn first(&self) -> usize {
        self.first
    }

    /// How many segments, the first included.
    #[getter]
    fn count(&self) -> usize {
        self.count
    }

    fn __repr__(&self) -> String {
        format!("SegmentRange(first={}, count={})", self.first, self.count)
    }
}

pub type SegmentRangeArg = Choice<PySegmentRange, PySegmentRangeAuto>;

pub const EVERY_SEGMENT: SegmentRangeArg = Choice::Auto(PySegmentRangeAuto);

/// Reads the one table `table_name` of a file, with the same names, columns
/// and rows as that table of `parse` (with `tables=TableSet.ALL`), building
/// no other table. `file`, `segments` and `elements` are the tables about the
/// file itself: its facts, its segments and the pieces of each segment's
/// text; they are read from a file of any transaction set. `segment_range`
/// chooses the segments of `segments` and `elements`; any other table
/// refuses it. With `mask`, the patient data is hidden as `parse` hides it.
/// A file a spec table cannot be read from raises `ParseError`, as `parse`
/// does; a name that is no table raises `KeyError`.
#[gen_stub_pyfunction]
#[pyfunction]
#[pyo3(signature = (data, table_name, spec = SPEC_FROM_FILE, delimiters = DELIMITERS_FROM_HEADER, mask = None, segment_range = EVERY_SEGMENT))]
pub fn read_table(
    py: Python<'_>,
    #[gen_stub(override_type(type_repr = "typing_extensions.Buffer", imports = ("typing_extensions",)))]
    data: &Bound<'_, PyAny>,
    table_name: &str,
    spec: SpecArg,
    delimiters: DelimitersArg,
    mask: Option<&Bound<'_, PyMask>>,
    segment_range: SegmentRangeArg,
) -> PyResult<PyTable> {
    let bytes = copy_input("read_table", data)?;
    let chosen = segment_range.or(SegmentChoice::Every, |range| SegmentChoice::Range {
        first: range.first,
        count: range.count,
    });
    let source = TableSource::of(table_name, chosen).map_err(refused)?;
    let read = Read {
        spec: spec.or(SpecChoice::Declared, |spec| SpecChoice::Given(spec.inner)),
        delimiters: delimiters.or(DelimiterChoice::FromHeader, |given| {
            DelimiterChoice::Given(given.inner)
        }),
        mask: mask.map(|mask| mask.get().inner.clone()),
    };
    let (table, shown) = py.detach(|| read.table(bytes, &source))?;
    Ok(PyTable::alone(table, shown))
}

/// What a read of one table settles before it sees the file.
struct Read {
    spec: SpecChoice<HeldSpec>,
    delimiters: DelimiterChoice,
    mask: Option<Mask>,
}

impl Read {
    /// The rows `source` reads from `bytes`, with the columns the mask shows
    /// on purpose. A table of the spec is read
    /// only from a file of the spec's transaction set.
    fn table(self, bytes: Vec<u8>, source: &TableSource) -> PyResult<(Table, Vec<String>)> {
        let parse_error = |text: String| ParseError::new_err(text);
        let document = (self.delimiters.document(bytes)).map_err(|e| parse_error(e.to_string()))?;
        let spec = HeldSpec::from(self.spec.choose(document.segments()));
        if source.checks_transaction() {
            check_transaction(&spec, &document).map_err(|e| parse_error(e.to_string()))?;
        }
        let read = source.read_shown(&spec, spec.as_builtin(), &document, self.mask.as_ref());
        read.map_err(unread)
    }
}

/// Why a name and a segment range are no table read alone, with the core's
/// text; for a name only a whole read gives, where `parse` gives it.
fn refused(error: TableSourceError) -> PyErr {
    let pointer = match &error {
        TableSourceError::NoRowPerSegment { .. } => {
            return PyValueError::new_err(error.to_string());
        }
        TableSourceError::WholeRead(WholeRead::Diagnostics) => "oxedi.parse(data).diagnostics",
        TableSourceError::WholeRead(WholeRead::Every) => "oxedi.parse(data).tables",
    };
    PyValueError::new_err(format!("{error}; in Python, {pointer}"))
}

/// Why the rows of a table cannot be built: a name no table of the spec has
/// is a `KeyError`, a spec that cannot derive its automatic tables a
/// `SpecError`, both with the core's text.
fn unread(error: TableReadError) -> PyErr {
    match error {
        TableReadError::Named(NamedTablesError::Unknown(unknown)) => {
            PyKeyError::new_err(unknown.to_string())
        }
        TableReadError::Named(NamedTablesError::Automatic(error)) => {
            SpecError::new_err(error.to_string())
        }
        TableReadError::Row(error) => {
            PyRuntimeError::new_err(format!("{error}; this is a bug in oxedi, please report it"))
        }
    }
}
