//! `Mask`: the key and date mode that hide patient data in tables and
//! diagnostics.

use oxedi_core::api::mask_diagnostics;
use oxedi_core::api::{DateMode, Diagnostic, Mask};
use pyo3::exceptions::{PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyString};
use pyo3_stub_gen::derive::{gen_methods_from_python, gen_stub_pyclass, gen_stub_pymethods};

use crate::diagnostic::PyDiagnostic;
use crate::document::PyDocument;
use crate::spec::PySpec;

/// How a mask treats dates: `YEAR` moves each date to January 1 of its year,
/// `SHIFT` moves every date of a row by the same number of days, `KEEP` leaves
/// dates as they are.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "DateMode", module = "oxedi", eq, frozen, hash, from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PyDateMode(DateMode);

impl From<DateMode> for PyDateMode {
    fn from(mode: DateMode) -> PyDateMode {
        PyDateMode(mode)
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyDateMode {
    /// Each date moves to January 1 of its year.
    #[classattr]
    #[pyo3(name = "YEAR")]
    fn year() -> PyDateMode {
        PyDateMode(DateMode::Year)
    }

    /// Every date of a row moves by the same number of days.
    #[classattr]
    #[pyo3(name = "SHIFT")]
    fn shift() -> PyDateMode {
        PyDateMode(DateMode::Shift)
    }

    /// Dates stay as they are.
    #[classattr]
    #[pyo3(name = "KEEP")]
    fn keep() -> PyDateMode {
        PyDateMode(DateMode::Keep)
    }

    fn __repr__(&self) -> String {
        format!("DateMode.{}", self.0.word().to_ascii_uppercase())
    }
}

/// Hides the patient data of a parse: the columns that are not clear are
/// replaced by keyed tokens, shifted dates or nulls, and the
/// diagnostics that quote them are masked the same way. With a spec that
/// flags no column (one with no tables), every value a diagnostic quotes is
/// masked as a token. The same key always gives the same token, so rows still
/// join on it; without the key the originals cannot be recovered.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Mask", module = "oxedi", frozen)]
pub struct PyMask {
    pub inner: Mask,
}

#[gen_stub_pymethods]
#[pymethods]
impl PyMask {
    /// A mask from `key` (at least 16 bytes; a `str` is encoded as UTF-8)
    /// and `dates`, a `DateMode` that defaults to `DateMode.YEAR`. Raises
    /// `ValueError` for a short key and `TypeError` for a `dates` that is not
    /// a `DateMode`.
    #[new]
    #[pyo3(
        signature = (key, dates = PyDateMode(DateMode::Year)),
        text_signature = "(key, dates=DateMode.YEAR)"
    )]
    #[gen_stub(skip)]
    fn new(key: &Bound<'_, PyAny>, dates: PyDateMode) -> PyResult<Self> {
        let bytes: Vec<u8> = if let Ok(text) = key.cast::<PyString>() {
            text.to_cow()?.as_bytes().to_vec()
        } else if let Ok(bytes) = key.cast::<PyBytes>() {
            bytes.as_bytes().to_vec()
        } else {
            return Err(PyTypeError::new_err(format!(
                "Mask: the key must be bytes or str, not {}",
                key.get_type().name()?
            )));
        };
        let inner =
            Mask::new(&bytes, dates.0).map_err(|err| PyValueError::new_err(err.to_string()))?;
        Ok(PyMask { inner })
    }

    /// Copies of `diagnostics`, findings an external validator raised about
    /// `document`, masked as `parse` masks its own. A finding whose position in
    /// `own_text` is true was written by the adapter: its datum is masked but
    /// its message, which holds no value of the file, is kept.
    #[pyo3(
        signature = (diagnostics, document, spec, own_text=Vec::new()),
        text_signature = "($self, diagnostics, document, spec, own_text=())"
    )]
    #[gen_stub(skip)]
    pub fn diagnostics(
        &self,
        diagnostics: Vec<PyRef<'_, PyDiagnostic>>,
        document: &Bound<'_, PyDocument>,
        spec: &Bound<'_, PySpec>,
        own_text: Vec<bool>,
    ) -> Vec<PyDiagnostic> {
        let mut found: Vec<Diagnostic> = diagnostics.iter().map(|d| d.inner.clone()).collect();
        mask_diagnostics(
            &mut found,
            &document.get().inner,
            &spec.get().inner,
            &self.inner,
            &own_text,
        );
        found.into_iter().map(PyDiagnostic::from).collect()
    }

    /// A copy of this mask that also shows the columns `show` names and hides
    /// the columns `hide` names, each `"table.column"` of a declared or
    /// automatic table of `spec`. A shown column reads as without a mask; a
    /// hidden one is masked by its type (text a token, a date by the date
    /// mode, any other value null), and so is every column that reads the same
    /// element, in the tables and in the diagnostics. A column that holds
    /// structure is accepted and changes nothing. A name that is not such a
    /// column, or that is in both lists, raises `ValueError`. A list applies
    /// only where a column reads what it read in `spec`: read with another
    /// spec, a name it lacks or reads elsewhere changes nothing.
    #[pyo3(
        signature = (spec, show = Vec::new(), hide = Vec::new()),
        text_signature = "($self, spec, show=(), hide=())"
    )]
    #[gen_stub(skip)]
    fn with_columns(
        &self,
        spec: &Bound<'_, PySpec>,
        show: Vec<String>,
        hide: Vec<String>,
    ) -> PyResult<PyMask> {
        let [show, hide] =
            [&show, &hide].map(|names| names.iter().map(String::as_str).collect::<Vec<_>>());
        let inner = (self
            .inner
            .clone()
            .with_columns(&spec.get().inner, &show, &hide))
        .map_err(|err| PyValueError::new_err(err.to_string()))?;
        Ok(PyMask { inner })
    }

    fn __repr__(&self) -> String {
        let dates = PyDateMode::from(self.inner.dates()).__repr__();
        match (self.inner.show_count(), self.inner.hide_count()) {
            (0, 0) => format!("Mask(key=<hidden>, dates={dates})"),
            (show, hide) => format!("Mask(key=<hidden>, dates={dates}, show={show}, hide={hide})"),
        }
    }
}

pyo3_stub_gen::inventory::submit! {
    gen_methods_from_python! {
        r#"
        class PyMask:
            def __new__(cls, key: builtins.bytes | builtins.str, dates: DateMode = DateMode.YEAR) -> Mask: ...
            def with_columns(
                self,
                spec: Spec,
                show: typing.Sequence[builtins.str] = (),
                hide: typing.Sequence[builtins.str] = (),
            ) -> Mask:
                """A copy of this mask that also shows the columns `show` names and hides
                the columns `hide` names, each `"table.column"` of a declared or
                automatic table of `spec`. A shown column reads as without a mask; a
                hidden one is masked by its type (text a token, a date by the date
                mode, any other value null), and so is every column that reads the same
                element, in the tables and in the diagnostics. A column that holds
                structure is accepted and changes nothing. A name that is not such a
                column, or that is in both lists, raises `ValueError`. A list applies
                only where a column reads what it read in `spec`: read with another
                spec, a name it lacks or reads elsewhere changes nothing."""
            def diagnostics(
                self,
                diagnostics: typing.Sequence[Diagnostic],
                document: Document,
                spec: Spec,
                own_text: typing.Sequence[builtins.bool] = (),
            ) -> builtins.list[Diagnostic]:
                """Copies of `diagnostics`, findings an external validator raised about
                `document`, masked as `parse` masks its own. A finding whose position in
                `own_text` is true was written by the adapter: its datum is masked but
                its message, which holds no value of the file, is kept."""
        "#
    }
}
