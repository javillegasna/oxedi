//! `Document`, `Segment` and `Delimiters`: the file held losslessly.

use std::num::NonZeroUsize;

use oxedi_core::api::{
    self, DelimiterRole, Delimiters, Document, Element, Envelope, Segment, SegmentIndex,
    SegmentOutOfRange,
};
use pyo3::exceptions::{PyIndexError, PyOverflowError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyInt, PyList};
use pyo3_stub_gen::derive::{gen_methods_from_python, gen_stub_pyclass, gen_stub_pymethods};
use pyo3_stub_gen::type_info::{
    MemberInfo, MethodInfo, MethodType, ParameterDefault, ParameterInfo, ParameterKind,
    PyMethodsInfo,
};
use pyo3_stub_gen::{PyStubType, TypeInfo};

use crate::spec::PySpec;

native_exception!(
    ParseError,
    PyValueError,
    "Input that cannot be indexed: its delimiters cannot be read or it exceeds the size limit; the message says what was found and where."
);

/// The five delimiters of an interchange.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Delimiters", module = "oxedi", frozen, eq, from_py_object)]
#[derive(Clone, PartialEq)]
pub struct PyDelimiters {
    pub inner: Delimiters,
}

/// A delimiter parameter of `Delimiters.__new__`: `bytes`, defaulting to
/// `default` written as a Python literal.
const fn delimiter(name: &'static str, default: fn() -> String) -> ParameterInfo {
    ParameterInfo {
        name,
        kind: ParameterKind::PositionalOrKeyword,
        type_info: <Py<PyBytes> as PyStubType>::type_input,
        default: ParameterDefault::Expr {
            value: default,
            source_module: None,
        },
    }
}

/// An optional delimiter parameter of `Delimiters.__new__`: `bytes` or
/// `None`, defaulting to `default` written as a Python literal.
const fn optional_delimiter(name: &'static str, default: fn() -> String) -> ParameterInfo {
    ParameterInfo {
        name,
        kind: ParameterKind::PositionalOrKeyword,
        type_info: <Option<Py<PyBytes>> as PyStubType>::type_input,
        default: ParameterDefault::Expr {
            value: default,
            source_module: None,
        },
    }
}

/// The repetition separator `Delimiters()` has, the one of the envelope's
/// default delimiters, as the one-byte string the constructor takes.
static DEFAULT_REPETITION: Option<[u8; 1]> = match Envelope::DEFAULT_DELIMITERS.repetition {
    Some(byte) => Some([byte]),
    None => None,
};

/// An optional delimiter's default as the stub writes it: `b"^"`, or `None`.
fn optional_literal(default: Option<[u8; 1]>) -> String {
    default.map_or_else(
        || "None".to_string(),
        |bytes| format!("b\"{}\"", bytes.escape_ascii()),
    )
}

// `Delimiters.__new__` is described by hand: its byte-string defaults have
// no Python form the derive macros can write. It mirrors `signature =` on
// `PyDelimiters::new`. `__hash__` is `None`: the class compares by value and
// is not hashable.
pyo3_stub_gen::inventory::submit! {
    PyMethodsInfo {
        struct_id: std::any::TypeId::of::<PyDelimiters>,
        attrs: &[MemberInfo {
            name: "__hash__",
            // Overriding `object.__hash__` with `None` is how typeshed spells an
            // unhashable class; the ignore keeps type checkers from flagging it.
            r#type: || {
                TypeInfo::with_module(
                    "typing.ClassVar[None]  # type: ignore[assignment]",
                    "typing".into(),
                )
            },
            doc: "",
            default: None,
            deprecated: None,
        }],
        getters: &[],
        setters: &[],
        methods: &[MethodInfo {
            name: "__new__",
            parameters: &[
                delimiter("element", || "b\"*\"".to_string()),
                delimiter("component", || "b\":\"".to_string()),
                delimiter("segment", || "b\"~\"".to_string()),
                optional_delimiter("repetition", || optional_literal(DEFAULT_REPETITION)),
                optional_delimiter("release", || optional_literal(None)),
            ],
            r#return: || TypeInfo::unqualified("Delimiters"),
            doc: "Each delimiter is one byte. `element`, `component`, `segment` and `repetition`\ndefault to `*`, `:`, `~` and `^`, the delimiters of `Envelope.DEFAULT_DELIMITERS`;\n`release` defaults to `None` (not in use), and a `repetition` of `None` is no\nrepetition separator. Raises `ValueError` for a value that is not exactly one byte.",
            r#type: MethodType::New,
            is_async: false,
            deprecated: None,
            type_ignored: None,
            is_overload: false,
        }],
        file: file!(),
        line: line!(),
        column: column!(),
    }
}

/// The bytes as Python writes them, e.g. `b'*'` or `b'\n'`.
fn bytes_repr(py: Python<'_>, bytes: &[u8]) -> PyResult<String> {
    Ok(PyBytes::new(py, bytes).repr()?.to_string())
}

/// The one byte `value` holds for `role`, or a `ValueError` with the core's text.
fn delimiter_byte(role: DelimiterRole, value: &[u8]) -> PyResult<u8> {
    Delimiters::byte(role, value).map_err(|error| PyValueError::new_err(error.to_string()))
}

fn optional_repr(py: Python<'_>, byte: Option<u8>) -> PyResult<String> {
    byte.map_or_else(|| Ok("None".to_string()), |b| bytes_repr(py, &[b]))
}

fn single<'py>(py: Python<'py>, byte: u8) -> Bound<'py, PyBytes> {
    PyBytes::new(py, &[byte])
}

#[gen_stub_pymethods]
#[pymethods]
impl PyDelimiters {
    #[new]
    #[gen_stub(skip)]
    // `text_signature` mirrors `signature =`, as the stub description above does.
    #[pyo3(
        signature = (element = [Envelope::DEFAULT_DELIMITERS.element].as_slice(), component = [Envelope::DEFAULT_DELIMITERS.component].as_slice(), segment = [Envelope::DEFAULT_DELIMITERS.segment].as_slice(), repetition = DEFAULT_REPETITION.as_ref().map(<[u8; 1]>::as_slice), release = None),
        text_signature = "(element=b'*', component=b':', segment=b'~', repetition=b'^', release=None)"
    )]
    fn new(
        element: &[u8],
        component: &[u8],
        segment: &[u8],
        repetition: Option<&[u8]>,
        release: Option<&[u8]>,
    ) -> PyResult<Self> {
        let mut inner = Delimiters::new(
            delimiter_byte(DelimiterRole::Element, element)?,
            delimiter_byte(DelimiterRole::Component, component)?,
            delimiter_byte(DelimiterRole::Segment, segment)?,
        );
        inner.repetition = repetition
            .map(|value| delimiter_byte(DelimiterRole::Repetition, value))
            .transpose()?;
        inner.release = release
            .map(|value| delimiter_byte(DelimiterRole::Release, value))
            .transpose()?;
        Ok(Self { inner })
    }

    /// The element separator, one byte.
    #[getter]
    fn element<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        single(py, self.inner.element)
    }

    /// The component separator, one byte.
    #[getter]
    fn component<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        single(py, self.inner.component)
    }

    /// The segment terminator, one byte.
    #[getter]
    fn segment<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        single(py, self.inner.segment)
    }

    /// The repetition separator, or `None` when the file has none.
    #[getter]
    fn repetition<'py>(&self, py: Python<'py>) -> Option<Bound<'py, PyBytes>> {
        self.inner.repetition.map(|byte| single(py, byte))
    }

    /// The release character, or `None` when it is not in use.
    #[getter]
    fn release<'py>(&self, py: Python<'py>) -> Option<Bound<'py, PyBytes>> {
        self.inner.release.map(|byte| single(py, byte))
    }

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        Ok(format!(
            "Delimiters(element={}, component={}, segment={}, repetition={}, release={})",
            bytes_repr(py, &[self.inner.element])?,
            bytes_repr(py, &[self.inner.component])?,
            bytes_repr(py, &[self.inner.segment])?,
            optional_repr(py, self.inner.repetition)?,
            optional_repr(py, self.inner.release)?
        ))
    }
}

/// The file, indexed into segments and held byte for byte.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Document", module = "oxedi", frozen)]
pub struct PyDocument {
    pub inner: Document<'static>,
}

#[gen_stub_pymethods]
#[pymethods]
impl PyDocument {
    fn __len__(&self) -> usize {
        self.inner.len()
    }

    #[gen_stub(skip)]
    fn __getitem__(slf: &Bound<'_, Self>, index: isize) -> PyResult<PySegment> {
        let asked = match NonZeroUsize::new(index.unsigned_abs()) {
            Some(back) if index < 0 => SegmentIndex::FromEnd(back),
            _ => SegmentIndex::FromStart(index.unsigned_abs()),
        };
        let index = slf
            .get()
            .inner
            .resolve(asked)
            .map_err(|error| PyIndexError::new_err(error.to_string()))?;
        Ok(PySegment {
            document: slf.clone().unbind(),
            index,
        })
    }

    /// The file, byte for byte.
    fn write<'py>(&self, py: Python<'py>) -> Bound<'py, PyBytes> {
        PyBytes::new(py, self.inner.as_bytes())
    }

    /// The open loops at each of `segments`, outermost first, as `(name,
    /// ordinal)` pairs, as `parse` names them in a diagnostic's `path`, for
    /// adapters to external validators. Raises `ValueError` past the last segment.
    pub fn loop_paths(
        &self,
        spec: &Bound<'_, PySpec>,
        segments: Vec<usize>,
    ) -> PyResult<Vec<Vec<(String, usize)>>> {
        if segments.is_empty() {
            return Ok(Vec::new());
        }
        let document = &self.inner;
        segments
            .iter()
            .try_for_each(|&index| document.resolve(SegmentIndex::FromStart(index)).map(drop))
            .map_err(|error| PyValueError::new_err(format!("Document.loop_paths: {error}")))?;
        let spec = &spec.get().inner;
        let paths = api::loop_paths(spec, document.segments(), &segments);
        Ok(paths
            .into_iter()
            .map(|path| {
                path.into_iter()
                    .map(|open| {
                        (
                            spec.loop_name(open.loop_id).to_string(),
                            open.ordinal_in_stream,
                        )
                    })
                    .collect()
            })
            .collect())
    }

    /// The delimiters the file was indexed with.
    #[getter]
    fn delimiters(&self) -> PyDelimiters {
        PyDelimiters {
            inner: *self.inner.delimiters(),
        }
    }

    fn __repr__(&self) -> String {
        format!(
            "Document(segments={}, bytes={})",
            self.inner.len(),
            self.inner.as_bytes().len()
        )
    }
}

// Slot methods take their argument by position only.
pyo3_stub_gen::inventory::submit! {
    gen_methods_from_python! {
        r#"
        class PyDocument:
            def __getitem__(self, index: builtins.int, /) -> Segment: ...
        "#
    }
}

/// One segment of a document, read from the document on access.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Segment", module = "oxedi", frozen)]
pub struct PySegment {
    document: Py<PyDocument>,
    index: usize,
}

impl PySegment {
    fn with<T>(&self, py: Python<'_>, read: impl FnOnce(&Segment<'_>) -> T) -> PyResult<T> {
        let document = self.document.bind(py).get();
        document
            .inner
            .segment(self.index)
            .map(|segment| read(&segment))
            .ok_or_else(|| out_of_range(self.index, document.inner.len()))
    }
}

/// A simple element as `bytes`, a composite one as a list of `bytes`.
fn element_object<'py>(py: Python<'py>, element: &Element<'_>) -> PyResult<Bound<'py, PyAny>> {
    match element {
        Element::Simple(value) => Ok(PyBytes::new(py, value).into_any()),
        Element::Composite(values) => {
            let parts = PyList::empty(py);
            for value in values {
                parts.append(PyBytes::new(py, value))?;
            }
            Ok(parts.into_any())
        }
    }
}

/// A 1-based index argument as `usize`. Below 1 is refused with `refusal`
/// naming the value; an integer beyond `i64` is refused when negative and
/// otherwise lies past every place, so it reads as the largest index.
fn one_based(
    value: &Bound<'_, PyInt>,
    refusal: impl Fn(&Bound<'_, PyInt>) -> String,
) -> PyResult<usize> {
    match value.extract::<i64>() {
        Ok(number) => usize::try_from(number)
            .ok()
            .filter(|at| *at >= 1)
            .ok_or_else(|| PyValueError::new_err(refusal(value))),
        Err(error) if error.is_instance_of::<PyOverflowError>(value.py()) => {
            if value.lt(0)? {
                Err(PyValueError::new_err(refusal(value)))
            } else {
                Ok(usize::MAX)
            }
        }
        Err(error) => Err(error),
    }
}

/// The 1-based `position` and `component` of `method` as indexes, refusing
/// one below 1 with the value it got.
fn places(
    method: &str,
    position: &Bound<'_, PyInt>,
    component: Option<&Bound<'_, PyInt>>,
) -> PyResult<(usize, Option<usize>)> {
    let position = one_based(position, |got| {
        format!("{method}: position must be 1 or more (XX01 is 1), got {got}")
    })?;
    let component = component
        .map(|value| {
            one_based(value, |got| {
                format!("{method}: component must be 1 or more, got {got}")
            })
        })
        .transpose()?;
    Ok((position, component))
}

/// A segment that is gone from its document, as an `IndexError` with the core's text.
fn out_of_range(index: usize, len: usize) -> PyErr {
    let index = SegmentIndex::FromStart(index);
    PyIndexError::new_err(SegmentOutOfRange { index, len }.to_string())
}

#[gen_stub_pymethods]
#[pymethods]
impl PySegment {
    /// The 0-based position of the segment in the document.
    #[getter]
    fn index(&self) -> usize {
        self.index
    }

    /// The segment identifier; empty for an empty frame.
    #[getter]
    fn id<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let document = self.document.bind(py).get();
        document
            .inner
            .segment_id(self.index)
            .map(|id| PyBytes::new(py, id))
            .ok_or_else(|| out_of_range(self.index, document.inner.len()))
    }

    /// The elements in X12 order (`elements[0]` is `XX01`): `bytes` for a
    /// simple element, a list of `bytes` for a composite one.
    #[getter]
    #[gen_stub(override_return_type(type_repr = "builtins.list[builtins.bytes | builtins.list[builtins.bytes]]", imports = ("builtins",)))]
    fn elements<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyList>> {
        self.with(py, |segment| -> PyResult<Bound<'py, PyList>> {
            let list = PyList::empty(py);
            for element in &segment.elements {
                list.append(element_object(py, element)?)?;
            }
            Ok(list)
        })?
    }

    /// The element at the 1-based `position` (`XX01` is 1), or one of its
    /// components: as `elements` holds it without `component` (`bytes` for
    /// a simple element, a list of `bytes` for a composite one), and the
    /// bytes of that 1-based component with it (component 1 of a simple
    /// element is the element). `None` when the segment has no such place.
    #[pyo3(signature = (position, component=None))]
    #[gen_stub(override_return_type(type_repr = "builtins.bytes | builtins.list[builtins.bytes] | None", imports = ("builtins",)))]
    fn element<'py>(
        &self,
        py: Python<'py>,
        position: &Bound<'_, PyInt>,
        component: Option<&Bound<'_, PyInt>>,
    ) -> PyResult<Option<Bound<'py, PyAny>>> {
        let (position, component) = places("Segment.element", position, component)?;
        self.with(py, |segment| -> PyResult<Option<Bound<'py, PyAny>>> {
            let Some(component) = component else {
                return segment
                    .element(position)
                    .map(|e| element_object(py, e))
                    .transpose();
            };
            Ok(segment
                .component(position, component)
                .map(|bytes| PyBytes::new(py, bytes).into_any()))
        })?
    }

    /// Whether the segment has the element at the 1-based `position`, or
    /// that 1-based `component` of it, even when it is empty: `element(...)`
    /// is not `None`.
    #[pyo3(signature = (position, component=None))]
    fn has(
        &self,
        py: Python<'_>,
        position: &Bound<'_, PyInt>,
        component: Option<&Bound<'_, PyInt>>,
    ) -> PyResult<bool> {
        let (position, component) = places("Segment.has", position, component)?;
        self.with(py, |segment| match component {
            None => segment.element(position).is_some(),
            Some(component) => segment.component(position, component).is_some(),
        })
    }

    /// The exact bytes of the segment: leading trivia, body and terminator.
    #[getter]
    fn raw<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyBytes>> {
        let document = self.document.bind(py).get();
        document
            .inner
            .raw(self.index)
            .map(|raw| PyBytes::new(py, raw))
            .ok_or_else(|| out_of_range(self.index, document.inner.len()))
    }

    /// The segment's byte range in the input, `(start, end)` with `end`
    /// exclusive: leading trivia, body and terminator, as `raw` holds them.
    #[getter]
    fn span(&self, py: Python<'_>) -> PyResult<(usize, usize)> {
        let document = self.document.bind(py).get();
        document
            .inner
            .span(self.index)
            .map(|span| (span.raw.start, span.raw.end))
            .ok_or_else(|| out_of_range(self.index, document.inner.len()))
    }

    fn __repr__(&self, py: Python<'_>) -> PyResult<String> {
        self.with(py, |segment| -> PyResult<String> {
            Ok(format!(
                "Segment(index={}, id={})",
                segment.index,
                bytes_repr(py, segment.id)?
            ))
        })?
    }
}
