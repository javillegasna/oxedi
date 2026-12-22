//! `stream`: the tables of a file in batches, one per closed loop instance.
//!
//! The stream owns a copy of the input and walks it segment by segment, so
//! no document index is built; after each instance of the chosen loop closes
//! it moves the rows appended so far out of the projector. What it holds at
//! any time is the input, the open loops and the rows of one batch.

use std::sync::{Arc, Mutex, TryLockError};

use oxedi_core::api::{
    Batch, BatchBy, Batches, BatchesError, DelimiterChoice, Mask, OtherTransaction, ReadOptions,
    SpecChoice, TableSet,
};
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::PyList;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pyfunction, gen_stub_pymethods};
use self_cell::self_cell;

use crate::auto::{Choice, PyByAuto};
use crate::diagnostic;
use crate::document::ParseError;
use crate::mask::PyMask;
use crate::parse::{DELIMITERS_FROM_HEADER, DelimitersArg, SPEC_FROM_FILE, SpecArg, copy_input};
use crate::spec::{HeldSpec, SpecError};
use crate::tables::{PyTableSet, PyTables};

/// What the walk borrows from: the spec choice, the input and the mask.
struct Source {
    spec: SpecChoice<HeldSpec>,
    bytes: Vec<u8>,
    mask: Option<Mask>,
}

/// The batches of a source, reading a given spec where the source holds it.
type HeldBatches<'a> = Batches<'a, HeldSpec>;

self_cell!(
    struct Walk {
        owner: Source,
        #[covariant]
        dependent: HeldBatches,
    }
);

/// The next batch of the walk and the spec that projected it, `None` once
/// the stream is over and nothing is left.
fn step(walk: &mut Walk) -> Option<(Batch, HeldSpec)> {
    walk.with_dependent_mut(|_, batches| {
        let spec = HeldSpec::from(batches.spec().clone());
        batches.next().map(|batch| (batch, spec))
    })
}

/// Iterates the batches of a file. Each step runs with the GIL released.
///
/// A stream must be advanced from one thread at a time: a `next()` that finds
/// another thread inside a step raises a `RuntimeError` naming the stream;
/// unlike a generator, it does not raise `ValueError`.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Stream", module = "oxedi", frozen)]
pub struct PyStream {
    walk: Mutex<Walk>,
    /// The columns the mask shows on purpose, the same in every batch.
    shown: Arc<[String]>,
}

/// The tables and diagnostics of one closed loop instance (or of the end
/// of the stream).
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Batch", module = "oxedi", frozen)]
pub struct PyBatch {
    tables: Py<PyTables>,
    diagnostics: Py<PyList>,
}

#[gen_stub_pymethods]
#[pymethods]
impl PyBatch {
    /// The rows appended since the previous batch, by table.
    #[getter]
    fn tables(&self, py: Python<'_>) -> Py<PyTables> {
        self.tables.clone_ref(py)
    }

    /// The diagnostics emitted since the previous batch, in stream order.
    #[getter]
    #[gen_stub(override_return_type(type_repr = "builtins.list[Diagnostic]", imports = ("builtins",)))]
    fn diagnostics(&self, py: Python<'_>) -> Py<PyList> {
        self.diagnostics.clone_ref(py)
    }

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "Batch(tables={}, diagnostics={})",
            self.tables.bind(py).repr()?,
            self.diagnostics.bind(py).len()
        ))
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyStream {
    fn __iter__(slf: PyRef<'_, Self>) -> PyRef<'_, Self> {
        slf
    }

    /// The columns a mask's lists showed that the spec masks, as sorted
    /// `"table.column"` names; empty without a mask or without lists.
    #[getter]
    fn shown(&self) -> Vec<String> {
        self.shown.to_vec()
    }

    // Returning `None` ends the iteration, so a call never yields `None`.
    #[gen_stub(override_return_type(type_repr = "Batch"))]
    fn __next__(&self, py: Python<'_>) -> PyResult<Option<PyBatch>> {
        let stepped = py.detach(|| match self.walk.try_lock() {
            Ok(mut walk) => Ok(step(&mut walk)),
            Err(TryLockError::WouldBlock) => Err(
                "Stream.__next__: this stream is already being advanced by another thread; \
                 a stream is advanced from one thread at a time",
            ),
            Err(TryLockError::Poisoned(_)) => Err(
                "Stream.__next__: a previous step of this stream panicked, so it cannot be advanced",
            ),
        });
        let Some((batch, spec)) = stepped.map_err(PyRuntimeError::new_err)? else {
            return Ok(None);
        };
        let diagnostics = diagnostic::to_list(py, batch.diagnostics)?;
        let tables = PyTables::projected(batch.tables, spec, Arc::clone(&self.shown));
        Ok(Some(PyBatch {
            tables: Py::new(py, tables)?,
            diagnostics: diagnostics.unbind(),
        }))
    }
}

/// The `by` parameter: a loop name, or the spec's innermost envelope loop.
pub type ByArg = Choice<String, PyByAuto>;

/// The default of `by`.
pub const BY_INNERMOST_ENVELOPE: ByArg = Choice::Auto(PyByAuto);

/// Walks a file and yields a batch each time an instance of loop `by`
/// closes, and one more at the end when anything is left. With
/// `SpecAuto.FROM_FILE`, the built-in spec of the version the file declares is
/// used, else the default one; `ByAuto.INNERMOST_ENVELOPE` is the spec's
/// innermost envelope loop (the transaction for the 835). With `mask`, the
/// patient data of every batch is hidden. `tables` is the set each batch
/// fills: `TableSet.DECLARED` by default, or `TableSet.ALL` for the automatic
/// tables too, derived when first asked for; a spec that cannot derive them
/// raises `SpecError`. A given spec checks `by` before the input is read; the
/// spec the file chooses checks it once the header is read. A file `parse`
/// refuses as another transaction set than the spec reads raises the same
/// `ParseError` here, before the first batch.
#[gen_stub_pyfunction]
#[pyfunction]
#[pyo3(signature = (data, spec = SPEC_FROM_FILE, by = BY_INNERMOST_ENVELOPE, delimiters = DELIMITERS_FROM_HEADER, mask = None, tables = PyTableSet::DECLARED))]
pub fn stream(
    py: Python<'_>,
    #[gen_stub(override_type(type_repr = "typing_extensions.Buffer", imports = ("typing_extensions",)))]
    data: &Bound<'_, PyAny>,
    spec: SpecArg,
    by: ByArg,
    delimiters: DelimitersArg,
    mask: Option<&Bound<'_, PyMask>>,
    tables: PyTableSet,
) -> PyResult<PyStream> {
    let bytes = copy_input("stream", data)?;
    let by = by.or(BatchBy::InnermostEnvelope, BatchBy::Loop);
    let spec = spec.or(SpecChoice::Declared, |given| SpecChoice::Given(given.inner));
    if let SpecChoice::Given(given) = &spec {
        by.resolve(given)
            .map_err(|error| start_error(BatchesError::Loop(error)))?;
    }
    let delimiters = delimiters.or(DelimiterChoice::FromHeader, |given| {
        DelimiterChoice::Given(given.inner)
    });
    let source = Source {
        spec,
        bytes,
        mask: mask.map(|mask| mask.get().inner.clone()),
    };
    let walk =
        py.detach(|| Walk::try_new(source, |source| start(source, delimiters, &by, tables.0)));
    let walk = walk.map_err(PyErr::from)?;
    let shown = walk.borrow_dependent().shown().into();
    Ok(PyStream {
        walk: Mutex::new(walk),
        shown,
    })
}

/// The batches of `source`, cut as `by` says and filling the tables of
/// `set`, once its file is known to be of the transaction set the spec
/// reads; no batch is read.
fn start<'a>(
    source: &'a Source,
    delimiters: DelimiterChoice,
    by: &BatchBy,
    set: TableSet,
) -> Result<HeldBatches<'a>, Refusal> {
    let options = ReadOptions {
        spec: source.spec.as_ref(),
        delimiters,
        mask: source.mask.as_ref(),
    };
    let batches = Batches::new(&source.bytes, options, by, set).map_err(Refusal::Start)?;
    batches.check_transaction().map_err(Refusal::Other)?;
    Ok(batches)
}

/// Why `stream` yields no batch: the batches cannot start, or the file is of
/// another transaction set than the spec reads, a `ParseError`.
enum Refusal {
    Start(BatchesError),
    Other(OtherTransaction),
}

impl From<Refusal> for PyErr {
    fn from(refusal: Refusal) -> PyErr {
        match refusal {
            Refusal::Start(error) => start_error(error),
            Refusal::Other(error) => ParseError::new_err(error.to_string()),
        }
    }
}

/// Why `stream` cannot start: no delimiters as a `ParseError`, a loop it
/// cannot cut at as a `ValueError`, tables the spec cannot derive as a
/// `SpecError`.
fn start_error(error: BatchesError) -> PyErr {
    match error {
        BatchesError::Delimiters(error) => ParseError::new_err(error.to_string()),
        BatchesError::Loop(error) => PyValueError::new_err(format!("stream {error}")),
        BatchesError::Automatic(error) => SpecError::new_err(error.to_string()),
    }
}
