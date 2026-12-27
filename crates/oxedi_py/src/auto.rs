//! The defaults the core chooses: a parameter takes a value or the one member
//! of its own class, so another parameter's member is a type error.

use pyo3::IntoPyObjectExt;
use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};
use pyo3_stub_gen::{PyStubType, TypeInfo};

/// A parameter's choice class: its member and the type of a given value.
pub trait Auto:
    Copy + PyStubType + for<'a, 'py> FromPyObject<'a, 'py> + for<'py> IntoPyObject<'py>
{
    /// The member as Python spells it, for the refusal (`SpecAuto.FROM_FILE`).
    const MEMBER: &'static str;
    /// The type of a given value as Python spells it, for the refusal (`Spec`).
    const GIVEN: &'static str;
}

/// A parameter that takes a value of `T` or the default its class names.
#[derive(Debug)]
pub enum Choice<T, A> {
    Given(T),
    Auto(A),
}

impl<T, A> Choice<T, A> {
    /// The core's value: `auto` for the member, else `given` of the value.
    pub fn or<C>(self, auto: C, given: impl FnOnce(T) -> C) -> C {
        self.or_else(|| auto, given)
    }

    /// As [`Choice::or`], with `auto` made only for the member.
    pub fn or_else<C>(self, auto: impl FnOnce() -> C, given: impl FnOnce(T) -> C) -> C {
        match self {
            Choice::Given(value) => given(value),
            Choice::Auto(_) => auto(),
        }
    }
}

impl<'a, 'py, T, A> FromPyObject<'a, 'py> for Choice<T, A>
where
    T: FromPyObject<'a, 'py>,
    A: Auto,
{
    type Error = PyErr;

    fn extract(object: Borrowed<'a, 'py, PyAny>) -> PyResult<Self> {
        if let Ok(auto) = object.extract::<A>() {
            return Ok(Choice::Auto(auto));
        }
        object.extract::<T>().map(Choice::Given).map_err(|_| {
            let kind = object
                .get_type()
                .qualname()
                .map_or_else(|_| "an unknown type".to_owned(), |name| name.to_string());
            PyTypeError::new_err(format!(
                "must be a {} or {}, not {kind}",
                A::GIVEN,
                A::MEMBER
            ))
        })
    }
}

impl<'py, T, A> IntoPyObject<'py> for Choice<T, A>
where
    T: IntoPyObject<'py>,
    A: Auto,
{
    type Target = PyAny;
    type Output = Bound<'py, PyAny>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Choice::Given(given) => given.into_bound_py_any(py),
            Choice::Auto(auto) => auto.into_bound_py_any(py),
        }
    }
}

impl<T: PyStubType, A: Auto> PyStubType for Choice<T, A> {
    fn type_output() -> TypeInfo {
        T::type_output() | A::type_output()
    }

    fn type_input() -> TypeInfo {
        T::type_input() | A::type_input()
    }
}

/// Describes a choice class: a unit struct whose one member is the default
/// the core chooses.
macro_rules! auto_class {
    ($rust:ident, $name:literal, $member:literal, $given:literal, $doc:literal, $member_doc:literal) => {
        #[doc = $doc]
        #[gen_stub_pyclass(module = "oxedi._core")]
        #[pyclass(name = $name, module = "oxedi", eq, frozen, hash, from_py_object)]
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub struct $rust;

        #[gen_stub_pymethods]
        #[pymethods]
        impl $rust {
            #[doc = $member_doc]
            #[classattr]
            #[pyo3(name = $member)]
            fn the_member() -> $rust {
                $rust
            }

            fn __repr__(&self) -> &'static str {
                concat!($name, ".", $member)
            }
        }

        impl Auto for $rust {
            const MEMBER: &'static str = concat!($name, ".", $member);
            const GIVEN: &'static str = $given;
        }
    };
}

auto_class!(
    PySpecAuto,
    "SpecAuto",
    "FROM_FILE",
    "Spec",
    "The default of a `spec` parameter: the core chooses the spec.",
    "The built-in spec of the version the file declares, else the default built-in."
);

auto_class!(
    PyDelimitersAuto,
    "DelimitersAuto",
    "FROM_HEADER",
    "Delimiters",
    "The default of a `delimiters` parameter: the core reads them.",
    "The delimiters the file's ISA segment states."
);

auto_class!(
    PyByAuto,
    "ByAuto",
    "INNERMOST_ENVELOPE",
    "str",
    "The default of a `by` parameter: the core chooses the loop.",
    "The innermost envelope loop of the spec: the transaction for the 835."
);

auto_class!(
    PyGroupAuto,
    "GroupAuto",
    "FROM_INTERCHANGE",
    "str",
    "The default of a group code: the core takes it from the interchange.",
    "The interchange's sender or receiver id, trailing spaces trimmed."
);

auto_class!(
    PyTablesAuto,
    "TablesAuto",
    "FROM_TABLES",
    "Spec",
    "The default of `write`'s `spec`: the core takes the spec of the tables.",
    "The spec of the tables of a parse, else the default built-in."
);

auto_class!(
    PySegmentRangeAuto,
    "SegmentRangeAuto",
    "EVERY_SEGMENT",
    "SegmentRange",
    "The default of a `segment_range` parameter: the core reads every segment.",
    "Every segment of the file."
);

auto_class!(
    PyVersionAuto,
    "VersionAuto",
    "FIRST",
    "Version",
    "The default of `Spec.builtin`'s `version`: the core chooses it.",
    "The version of the first built-in of the set, or of its guide when one is named."
);

auto_class!(
    PyGuideAuto,
    "GuideAuto",
    "FIRST",
    "str",
    "The default of `Spec.builtin`'s `guide`: the core chooses it.",
    "The guide of the first built-in of the set and version."
);
