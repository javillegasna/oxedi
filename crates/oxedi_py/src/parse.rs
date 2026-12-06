//! `parse`: one pass over a whole file, with the GIL released.

use oxedi_core::api::{
    self, DelimiterChoice, LeadingTrivia, ReadOptions, ReadingError, SpecChoice,
};

use pyo3::buffer::PyBuffer;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{PyList, PyString};
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pyfunction, gen_stub_pymethods};

use crate::auto::{Choice, PyDelimitersAuto, PySpecAuto};
use crate::diagnostic;
use crate::document::{ParseError, PyDelimiters, PyDocument};
use crate::mask::PyMask;
use crate::native;
use crate::spec::{HeldSpec, PySpec, SpecError};
use crate::tables::{PyTableSet, PyTables};

/// Copies the input exactly once into memory Rust owns. Any object with the
/// buffer protocol is accepted (`bytes`, `bytearray`, `memoryview`, `mmap`).
pub fn copy_input(function: &str, data: &Bound<'_, PyAny>) -> PyResult<Vec<u8>> {
    if data.is_instance_of::<PyString>() {
        return Err(PyTypeError::new_err(
            "the input must be bytes or another buffer, not str: open the file in binary mode or encode the text",
        ));
    }
    match PyBuffer::<u8>::get(data) {
        Ok(buffer) => buffer.to_vec(data.py()),
        Err(_) => Err(PyTypeError::new_err(format!(
            "{function}: argument data must be a buffer of unsigned bytes, format 'B', 'b' or 'c'; found {}",
            found(data)
        ))),
    }
}

/// What the object is, for the refusal: its buffer format when it has one,
/// else its type name.
fn found(data: &Bound<'_, PyAny>) -> String {
    let format = data
        .py()
        .import("builtins")
        .and_then(|builtins| builtins.getattr("memoryview"))
        .and_then(|view| view.call1((data,)))
        .and_then(|view| view.getattr("format"))
        .and_then(|format| format.repr())
        .map(|format| format.to_string());
    match format {
        Ok(format) => format!("format {format}"),
        Err(_) => format!(
            "type {}",
            data.get_type()
                .name()
                .map_or_else(|_| "?".to_string(), |name| name.to_string())
        ),
    }
}

/// What one parse produced.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Result", module = "oxedi", frozen)]
pub struct PyParseResult {
    document: Py<PyDocument>,
    tables: Py<PyTables>,
    diagnostics: Py<PyList>,
}

#[gen_stub_pymethods]
#[pymethods]
impl PyParseResult {
    /// The file, held losslessly.
    #[getter]
    fn document(&self, py: Python<'_>) -> Py<PyDocument> {
        self.document.clone_ref(py)
    }

    /// The projected tables, by name.
    #[getter]
    fn tables(&self, py: Python<'_>) -> Py<PyTables> {
        self.tables.clone_ref(py)
    }

    /// The spec that projected the tables: the one given, or the built-in
    /// selected from the file's version.
    #[getter]
    fn spec(&self, py: Python<'_>) -> PySpec {
        PySpec::from(self.tables.bind(py).get().spec().clone())
    }

    /// Every diagnostic, in stream order.
    #[getter]
    #[gen_stub(override_return_type(type_repr = "builtins.list[Diagnostic]", imports = ("builtins",)))]
    fn diagnostics(&self, py: Python<'_>) -> Py<PyList> {
        self.diagnostics.clone_ref(py)
    }

    /// The summary `name` the spec declares, as the value of its kind: an
    /// `int` for a `count` or `distinct` summary (a `distinct` one compares
    /// values as text, so `0123` and `123` are two), a `Decimal` at the
    /// column's scale for a `sum`, a dict of a row's fields for a `row`, or
    /// `None` for a `row` the file holds nothing of. Raises `KeyError` for a
    /// summary the spec does not declare or a table or column it lacks,
    /// `TypeError` for a `sum` over a column that is not decimal, and
    /// `ValueError` for a `row` over a table without exactly one row or a sum
    /// that overflows.
    #[gen_stub(override_return_type(type_repr = "builtins.int | decimal.Decimal | builtins.dict[builtins.str, builtins.str | None] | None", imports = ("builtins", "decimal")))]
    fn summary<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyAny>> {
        native::value(py, self.tables.bind(py).get(), name)
    }

    fn __repr__(&self, py: Python<'_>) -> String {
        format!(
            "Result(segments={}, tables={}, diagnostics={})",
            self.document.bind(py).get().inner.len(),
            self.tables.bind(py).get().count(),
            self.diagnostics.bind(py).len()
        )
    }
}

pub type SpecArg = Choice<PySpec, PySpecAuto>;

pub type DelimitersArg = Choice<PyDelimiters, PyDelimitersAuto>;

pub const SPEC_FROM_FILE: SpecArg = Choice::Auto(PySpecAuto);

pub const DELIMITERS_FROM_HEADER: DelimitersArg = Choice::Auto(PyDelimitersAuto);

/// Parses a whole file: indexes every segment, runs the loop engine, the
/// structure checker and the projector, and returns the document, the
/// tables and every diagnostic. With `SpecAuto.FROM_FILE`, the built-in spec
/// of the version the file declares is used, else the default one; with
/// `DelimitersAuto.FROM_HEADER`, the delimiters are the ones the ISA states.
/// With `mask`, the patient data of the tables and diagnostics is hidden.
/// `tables` is the set the reading fills: `TableSet.DECLARED` by default, or
/// `TableSet.ALL` for the automatic tables too, derived when first asked for;
/// a spec that cannot derive them raises `SpecError`. A file that declares
/// none of the spec's versions and whose transaction header holds a code the
/// spec does not read there (an 837 read with an 835 spec) raises
/// `ParseError`.
#[gen_stub_pyfunction]
#[pyfunction]
#[pyo3(signature = (data, spec = SPEC_FROM_FILE, delimiters = DELIMITERS_FROM_HEADER, mask = None, tables = PyTableSet::DECLARED))]
pub fn parse(
    py: Python<'_>,
    #[gen_stub(override_type(type_repr = "typing_extensions.Buffer", imports = ("typing_extensions",)))]
    data: &Bound<'_, PyAny>,
    spec: SpecArg,
    delimiters: DelimitersArg,
    mask: Option<&Bound<'_, PyMask>>,
    tables: PyTableSet,
) -> PyResult<PyParseResult> {
    let bytes = copy_input("parse", data)?;
    let options_spec = spec.or(SpecChoice::Declared, |spec| SpecChoice::Given(spec.inner));
    let options_delimiters = delimiters.or(DelimiterChoice::FromHeader, |given| {
        DelimiterChoice::Given(given.inner)
    });
    let mask = mask.map(|mask| mask.get().inner.clone());
    let read = py.detach(|| {
        let options = ReadOptions {
            spec: options_spec,
            delimiters: options_delimiters,
            mask: mask.as_ref(),
        };
        let reading = api::read_with(bytes, options, tables.0).map_err(Refusal::Reading)?;
        api::check_transaction(reading.spec.spec(), &reading.document)
            .map_err(|err| Refusal::Parse(err.to_string()))?;
        Ok::<_, Refusal>(reading)
    });
    let reading = read.map_err(PyErr::from)?;
    PyParseResult::new(py, reading)
}

/// Why a parse is refused: the text of a file that cannot be read, or the
/// reading's own error.
enum Refusal {
    Parse(String),
    Reading(ReadingError),
}

impl From<Refusal> for PyErr {
    /// A file that cannot be read is a `ParseError`; a spec that cannot
    /// derive its automatic tables is a `SpecError`, both with the core's text.
    fn from(refusal: Refusal) -> PyErr {
        match refusal {
            Refusal::Parse(text) => ParseError::new_err(text),
            Refusal::Reading(ReadingError::Document(error)) => {
                ParseError::new_err(error.to_string())
            }
            Refusal::Reading(ReadingError::Automatic(error)) => {
                SpecError::new_err(error.to_string())
            }
        }
    }
}

impl PyParseResult {
    /// Wraps the parts of one parse as Python objects.
    fn new(py: Python<'_>, reading: api::Reading<'static, HeldSpec>) -> PyResult<PyParseResult> {
        let spec = HeldSpec::from(reading.spec);
        Ok(PyParseResult {
            document: Py::new(
                py,
                PyDocument {
                    inner: reading.document,
                },
            )?,
            tables: Py::new(py, PyTables::projected(reading.tables, spec))?,
            diagnostics: diagnostic::to_list(py, reading.diagnostics)?.unbind(),
        })
    }
}

/// Indexes a file without building its tables, for adapters to external
/// validators. Returns the document, the built-in spec of the version the file
/// declares (the default one when it declares none) and the bytes before the
/// first segment's text (byte order mark and whitespace before the ISA). Input
/// without an ISA raises `ParseError`, as `parse` does. It does not check the
/// transaction set: an 837 whose version no built-in declares gives the
/// default 835.
#[gen_stub_pyfunction]
#[pyfunction]
#[pyo3(name = "parse_document")]
pub fn parse_document(
    py: Python<'_>,
    #[gen_stub(override_type(type_repr = "typing_extensions.Buffer", imports = ("typing_extensions",)))]
    data: &Bound<'_, PyAny>,
) -> PyResult<(PyDocument, PySpec, usize)> {
    let bytes = copy_input("parse_document", data)?;
    let (document, spec, leading) = py.detach(|| -> PyResult<_> {
        let leading = LeadingTrivia::of(&bytes).len();
        let document = DelimiterChoice::FromHeader
            .document(bytes)
            .map_err(|err| ParseError::new_err(err.to_string()))?;
        let spec = HeldSpec::from(SpecChoice::<HeldSpec>::Declared.choose(document.segments()));
        Ok((document, spec, leading))
    })?;
    Ok((PyDocument { inner: document }, PySpec::from(spec), leading))
}
