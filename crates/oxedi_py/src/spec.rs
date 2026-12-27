//! `Spec`: the loop structure, element definitions and tables, as data.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::ops::Deref;
use std::sync::Arc;

use oxedi_core::api::{
    self, AutomaticTablesError, Builtin, ChosenSpec, LoadedSpec, Spec, SpecError as CoreSpecError,
    UnknownBuiltin, Validation, Version,
};
use pyo3::exceptions::{PyKeyError, PyRuntimeError, PyTypeError, PyValueError};
use pyo3::prelude::*;
use pyo3::types::{IntoPyDict, PyBytes, PyCapsule, PyDict, PyString};

use pyo3_stub_gen::derive::{gen_stub_pyclass, gen_stub_pymethods};
use pyo3_stub_gen::{PyStubType, TypeInfo};

use crate::arrow;
use crate::auto::{Choice, PyGuideAuto, PyVersionAuto};
use crate::element_source::{self, PyElementSource, PyGroupSource};
use crate::envelope_loop::{self, PyEnvelopeLoop};
use crate::json_arg::PatchArg;
use crate::tables::{PyTable, PyTableSet, extra};
use crate::validate::Pool;

native_exception!(
    SpecError,
    PyValueError,
    "A spec that cannot be loaded or patched; the message names the rule, the loop and key, and the datum."
);

/// One table's schema, offered to `pyarrow.schema` through the Arrow
/// PyCapsule interface; it is not part of the module's public names.
#[pyclass(frozen)]
struct SchemaExport {
    name: String,
    schema: arrow_schema::Schema,
}

#[pymethods]
impl SchemaExport {
    fn __arrow_c_schema__<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyCapsule>> {
        let schema = arrow::export_schema(&self.name, &self.schema)?;
        PyCapsule::new_with_value(py, schema, c"arrow_schema")
    }
}

/// Where a spec's model is read from: kept beside a spec loaded or patched
/// from JSON, or read from a built-in when asked for, so a built-in carries
/// no model while only its compiled spec is used.
#[derive(Clone)]
enum ModelOf {
    Kept(Arc<LoadedSpec>),
    Builtin(&'static Builtin),
}

/// A spec as the binding holds it: the compiled spec the engine runs and
/// where its model is read from. Cloning it copies two pointers.
#[derive(Clone)]
pub struct HeldSpec {
    spec: Arc<Spec>,
    model: ModelOf,
}

impl HeldSpec {
    fn builtin(builtin: &'static Builtin) -> HeldSpec {
        HeldSpec {
            spec: Arc::clone(&builtin.spec),
            model: ModelOf::Builtin(builtin),
        }
    }

    pub(crate) fn kept(loaded: LoadedSpec) -> HeldSpec {
        HeldSpec {
            spec: Arc::clone(&loaded.spec),
            model: ModelOf::Kept(Arc::new(loaded)),
        }
    }

    /// The compiled spec, shared.
    pub fn spec(&self) -> &Arc<Spec> {
        &self.spec
    }

    /// The built-in the spec is, when it is one.
    pub fn as_builtin(&self) -> Option<&'static Builtin> {
        match self.model {
            ModelOf::Builtin(builtin) => Some(builtin),
            ModelOf::Kept(_) => None,
        }
    }

    /// The spec with its model, for `call` to patch or write: the kept one, or
    /// the built-in's model read now. A read that fails is a `SpecError`
    /// naming `call`.
    fn loaded(&self, call: &str) -> PyResult<Cow<'_, LoadedSpec>> {
        match &self.model {
            ModelOf::Kept(loaded) => Ok(Cow::Borrowed(&**loaded)),
            ModelOf::Builtin(builtin) => builtin
                .loaded()
                .map(Cow::Owned)
                .map_err(|err| SpecError::new_err(format!("{call}: {err}"))),
        }
    }
}

impl Deref for HeldSpec {
    type Target = Spec;

    fn deref(&self) -> &Spec {
        &self.spec
    }
}

fn spec_error(err: CoreSpecError) -> PyErr {
    SpecError::new_err(err.to_string())
}

/// The `SpecError` for a spec whose automatic tables cannot be derived, with
/// the core's text.
pub(crate) fn automatic_error(err: &AutomaticTablesError) -> PyErr {
    SpecError::new_err(err.to_string())
}

impl From<&HeldSpec> for HeldSpec {
    fn from(held: &HeldSpec) -> HeldSpec {
        held.clone()
    }
}

impl<G: Into<HeldSpec>> From<ChosenSpec<G>> for HeldSpec {
    fn from(chosen: ChosenSpec<G>) -> HeldSpec {
        match chosen {
            ChosenSpec::Builtin(builtin) => HeldSpec::builtin(builtin),
            ChosenSpec::Given(given) => given.into(),
        }
    }
}

/// An X12 release a built-in spec covers.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Version", module = "oxedi", eq, frozen, hash, from_py_object)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PyVersion(Version);

impl From<Version> for PyVersion {
    fn from(version: Version) -> PyVersion {
        PyVersion(version)
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyVersion {
    /// Release 5010.
    #[classattr]
    #[pyo3(name = "V5010")]
    fn v5010() -> PyVersion {
        Version::V5010.into()
    }

    /// Release 4010.
    #[classattr]
    #[pyo3(name = "V4010")]
    fn v4010() -> PyVersion {
        Version::V4010.into()
    }

    /// The release number as text.
    #[getter]
    fn text(&self) -> &'static str {
        self.0.text()
    }

    fn __str__(&self) -> &'static str {
        self.text()
    }

    fn __repr__(&self) -> String {
        format!("Version.V{}", self.0.text())
    }

    /// Every version a built-in spec covers, the default first.
    #[staticmethod]
    fn all() -> Vec<PyVersion> {
        Version::ALL.into_iter().map(PyVersion::from).collect()
    }
}

/// A transaction set a built-in spec covers.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(
    name = "TransactionSet",
    module = "oxedi",
    eq,
    frozen,
    hash,
    from_py_object
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct PyTransactionSet(&'static str);

impl PyTransactionSet {
    /// The set `Spec.builtin` uses when none is given: the registry's first.
    fn fallback() -> PyTransactionSet {
        PyTransactionSet(Builtin::fallback().transaction.as_str())
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PyTransactionSet {
    /// The 270, an inquiry about eligibility for a benefit.
    #[classattr]
    #[pyo3(name = "T270")]
    fn t270() -> PyTransactionSet {
        PyTransactionSet("270")
    }

    /// The 271, the answer to a 270.
    #[classattr]
    #[pyo3(name = "T271")]
    fn t271() -> PyTransactionSet {
        PyTransactionSet("271")
    }

    /// The 276, an inquiry about the status of health care claims.
    #[classattr]
    #[pyo3(name = "T276")]
    fn t276() -> PyTransactionSet {
        PyTransactionSet("276")
    }

    /// The 277, the status of health care claims.
    #[classattr]
    #[pyo3(name = "T277")]
    fn t277() -> PyTransactionSet {
        PyTransactionSet("277")
    }

    /// The 820, a payment of premiums.
    #[classattr]
    #[pyo3(name = "T820")]
    fn t820() -> PyTransactionSet {
        PyTransactionSet("820")
    }

    /// The 834, an enrollment in a benefit plan.
    #[classattr]
    #[pyo3(name = "T834")]
    fn t834() -> PyTransactionSet {
        PyTransactionSet("834")
    }

    /// The 835, a payment and its remittance advice.
    #[classattr]
    #[pyo3(name = "T835")]
    fn t835() -> PyTransactionSet {
        PyTransactionSet("835")
    }

    /// The 837, a health care claim.
    #[classattr]
    #[pyo3(name = "T837")]
    fn t837() -> PyTransactionSet {
        PyTransactionSet("837")
    }

    /// The 999, the acknowledgment of the transactions received.
    #[classattr]
    #[pyo3(name = "T999")]
    fn t999() -> PyTransactionSet {
        PyTransactionSet("999")
    }

    /// The set's three digits as text.
    #[getter]
    fn text(&self) -> &'static str {
        self.0
    }

    fn __str__(&self) -> &'static str {
        self.0
    }

    fn __repr__(&self) -> String {
        format!("TransactionSet.T{}", self.0)
    }

    /// Every transaction set a built-in spec covers, the default first.
    #[staticmethod]
    fn all() -> Vec<PyTransactionSet> {
        let mut sets: Vec<PyTransactionSet> = Vec::new();
        for builtin in Builtin::all() {
            let set = PyTransactionSet(builtin.transaction.as_str());
            if !sets.contains(&set) {
                sets.push(set);
            }
        }
        sets
    }
}

/// A guide by name, or the first of the set and version.
type GuideArg = Choice<String, PyGuideAuto>;

/// The guide `Spec.builtin` uses when none is given.
const FIRST_GUIDE: GuideArg = Choice::Auto(PyGuideAuto);

/// The `ValueError` of a `call` whose arguments name no built-in, with the
/// core's text.
fn unknown_builtin(call: &str, error: &UnknownBuiltin) -> PyErr {
    let given = match error {
        UnknownBuiltin::Version(unknown) => format!(
            "version={:?}, transaction={:?}",
            unknown.version, unknown.transaction
        ),
        UnknownBuiltin::Guide(unknown) => format!(
            "transaction={:?}, guide={:?}",
            unknown.transaction, unknown.guide
        ),
    };
    PyValueError::new_err(format!("{call}({given}): {error}"))
}

/// A version argument: a `Version`, the first the other arguments allow, or
/// anything else (kept as its repr and type name, so the call that received it
/// can refuse it).
pub enum VersionArg {
    First(PyVersionAuto),
    Version(Version),
    Other { shown: String, kind: String },
}

impl VersionArg {
    /// The version `Spec.builtin` uses when none is given.
    const DEFAULT: VersionArg = VersionArg::First(PyVersionAuto);

    /// The text of the version named, `None` for the first, for the `call`
    /// that received it (e.g. `Spec.builtin`): `TypeError` for any other
    /// argument.
    fn text(&self, call: &str) -> PyResult<Option<&'static str>> {
        match self {
            VersionArg::First(_) => Ok(None),
            VersionArg::Version(version) => Ok(Some(version.text())),
            VersionArg::Other { shown, kind } => Err(PyTypeError::new_err(format!(
                "{call}(version={shown}): version must be an oxedi.Version, not {kind}"
            ))),
        }
    }
}

impl<'a, 'py> FromPyObject<'a, 'py> for VersionArg {
    type Error = PyErr;

    fn extract(object: Borrowed<'a, 'py, PyAny>) -> PyResult<VersionArg> {
        if let Ok(version) = object.extract::<PyVersion>() {
            return Ok(VersionArg::Version(version.0));
        }
        if let Ok(first) = object.extract::<PyVersionAuto>() {
            return Ok(VersionArg::First(first));
        }
        let shown = object.repr().map_or_else(
            |_| "an object whose repr failed".to_owned(),
            |text| text.to_string(),
        );
        let kind = object
            .get_type()
            .qualname()
            .map_or_else(|_| "an unknown type".to_owned(), |name| name.to_string());
        Ok(VersionArg::Other { shown, kind })
    }
}

impl<'py> IntoPyObject<'py> for VersionArg {
    type Target = PyAny;
    type Output = Bound<'py, PyAny>;
    type Error = PyErr;

    fn into_pyobject(self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            VersionArg::First(first) => Ok(first.into_pyobject(py)?.into_any()),
            VersionArg::Version(version) => {
                Ok(PyVersion::from(version).into_pyobject(py)?.into_any())
            }
            // This conversion only renders the default, `VersionAuto.FIRST`; this arm is never reached.
            VersionArg::Other { shown, .. } => Ok(PyString::new(py, &shown).into_any()),
        }
    }
}

impl PyStubType for VersionArg {
    fn type_output() -> TypeInfo {
        PyVersion::type_output() | PyVersionAuto::type_output()
    }

    fn type_input() -> TypeInfo {
        PyVersion::type_input() | PyVersionAuto::type_input()
    }
}

/// The loop structure, element definitions and tables of a file format.
#[gen_stub_pyclass(module = "oxedi._core")]
#[pyclass(name = "Spec", module = "oxedi", frozen, from_py_object)]
#[derive(Clone)]
pub struct PySpec {
    pub inner: HeldSpec,
}

impl From<HeldSpec> for PySpec {
    fn from(inner: HeldSpec) -> PySpec {
        PySpec { inner }
    }
}

#[gen_stub_pymethods]
#[pymethods]
impl PySpec {
    /// The version of the default built-in spec.
    #[classattr]
    #[pyo3(name = "DEFAULT_VERSION")]
    fn default_version() -> PyVersion {
        Builtin::DEFAULT_VERSION.into()
    }

    /// The first built-in spec of `transaction`, at `version` and of `guide`
    /// (its name, e.g. `"X222A1"`) when they are given. `transaction` defaults
    /// to the first of `TransactionSet.all()`; a guide alone finds its version.
    /// Raises `TypeError` for a `version` that is not a `Version`, its text
    /// included, and `ValueError` for a version no built-in of the set covers
    /// or a guide none of the set and version does.
    #[staticmethod]
    #[pyo3(signature = (version = VersionArg::DEFAULT, transaction = PyTransactionSet::fallback(), guide = FIRST_GUIDE))]
    fn builtin(
        version: VersionArg,
        transaction: PyTransactionSet,
        guide: GuideArg,
    ) -> PyResult<PySpec> {
        const CALL: &str = "Spec.builtin";
        let guide = guide.or(None, Some);
        Builtin::named(transaction.0, version.text(CALL)?, guide.as_deref())
            .map(|found| HeldSpec::builtin(found).into())
            .map_err(|error| unknown_builtin(CALL, &error))
    }

    /// The spec described by `json`; raises `SpecError` with the core message
    /// when it is not valid.
    #[staticmethod]
    fn from_json(json: &str) -> PyResult<PySpec> {
        LoadedSpec::from_json(json)
            .map(HeldSpec::kept)
            .map(PySpec::from)
            .map_err(spec_error)
    }

    /// The spec of the stack whose top package is the text `top`, with the
    /// package texts of `pool` as its bases; raises `SpecError` with the
    /// core's message when the stack does not load.
    #[staticmethod]
    #[pyo3(signature = (top, pool = Pool::default()), text_signature = "(top, pool=())")]
    fn from_packages(top: &str, pool: Pool) -> PyResult<PySpec> {
        match api::validate(top, &pool.texts()) {
            Validation::Yes(valid) => Ok(HeldSpec::kept(valid.loaded).into()),
            Validation::No(no) => Err(SpecError::new_err(no.to_string())),
        }
    }

    /// The package texts the library ships, each once: the stack of every
    /// built-in, bases first, starting with the 835's at 5010 and at 4010. They
    /// are the pool of `Spec.from_packages` and `validate_stack`.
    #[staticmethod]
    fn builtin_packages() -> Vec<&'static str> {
        Builtin::packages().to_vec()
    }

    /// A new spec with `patch` merged over this one; `patch` is JSON text or a
    /// JSON object (a dict of JSON values); raises `SpecError` when the
    /// result is not valid.
    fn patch(
        &self,
        // A JSON merge patch: JSON text, or an object of JSON values.
        #[gen_stub(override_type(type_repr = "builtins.str | _json.JsonObject", imports = ("builtins", "oxedi._json")))]
        patch: PatchArg,
    ) -> PyResult<PySpec> {
        let json = patch.into_json()?;
        self.inner
            .loaded("Spec.patch")?
            .merge_patch(&json)
            .map(|patched| HeldSpec::kept(patched).into())
            .map_err(spec_error)
    }

    /// The spec's model as canonical JSON text: no key equal to its default,
    /// no `null`, keys of maps in name order. Raises `SpecError` when the
    /// model cannot be read or written.
    fn to_json(&self) -> PyResult<String> {
        self.inner.loaded("Spec.to_json")?.to_json().map_err(|err| {
            SpecError::new_err(format!(
                "Spec.to_json: the model cannot be written as JSON: {err}"
            ))
        })
    }

    /// The schema of every table of `which`, by name, in table order: one
    /// `pyarrow.Schema` per table, with the column names and Arrow types the
    /// tables of a parse with this spec have. `which` defaults to
    /// `TableSet.DECLARED`; `TableSet.ALL` adds the automatic tables, derived
    /// when first asked for, and raises `SpecError` when the spec cannot
    /// derive them. A reference column (such as `claim` in `services`) holds
    /// the `row` of a row in another table, the 1-based ordinal of that row's
    /// loop instance, and its field metadata names that table under the key
    /// `oxedi.parent`.
    /// Needs pyarrow.
    #[gen_stub(override_return_type(type_repr = "builtins.dict[builtins.str, pyarrow.Schema]", imports = ("builtins", "pyarrow")))]
    #[pyo3(signature = (which = PyTableSet::DECLARED))]
    fn schema<'py>(&self, py: Python<'py>, which: PyTableSet) -> PyResult<Bound<'py, PyDict>> {
        let make = extra(py, "Spec", "schema", "pyarrow", "pandas")?.getattr("schema")?;
        arrow::spec_schemas(&self.inner, which.0)?
            .into_iter()
            .map(|(name, schema)| {
                let export = Bound::new(
                    py,
                    SchemaExport {
                        name: name.clone(),
                        schema,
                    },
                )?;
                Ok((name, make.call1((export,))?))
            })
            .collect::<PyResult<Vec<_>>>()?
            .into_py_dict(py)
    }

    /// What a mask does with each column of the tables of `which`: one row
    /// per column of their schema, in table and schema order, with its
    /// `table`, `column`, `type` (`text`, `integer`, `decimal`, `date` or
    /// `time`), `state` (`clear`, `masked` or `by_row`), `kind` (`name`,
    /// `id`, `date` or `empty` when masked, else null; under `DateMode.KEEP` a
    /// masked date stays as read) and `by` (`package`,
    /// `block`, `structure`, `nobody` or `row_codes`). `which` defaults to
    /// `TableSet.DECLARED`; raises `SpecError` when the spec cannot derive its
    /// automatic tables.
    #[pyo3(signature = (which = PyTableSet::DECLARED))]
    fn classification(&self, which: PyTableSet) -> PyResult<PyTable> {
        let rows = api::classification(&self.inner, which.0).map_err(|e| automatic_error(&e))?;
        let table =
            api::classification_table(&rows).map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
        Ok(PyTable::alone(table, Vec::new()))
    }

    /// The loop names, in spec order, each once: the copies of a loop under
    /// several parents are contiguous and share its name.
    fn loops(&self) -> Vec<String> {
        let defs = self.inner.loops().iter();
        let mut names: Vec<String> = defs.map(|def| def.name.clone()).collect();
        names.dedup();
        names
    }

    /// Where column `column` of table `table` reads its value, as the spec
    /// compiled it. Raises `KeyError` for a table or column the spec does not
    /// declare, and `ValueError` for a column that reads a segment index or an
    /// element of a repeated group, which has no single element.
    fn column_source(&self, table: &str, column: &str) -> PyResult<PyElementSource> {
        element_source::resolve(&self.inner, table, column)
    }

    /// The table names of `which`: the declared tables in name order, then
    /// `edges`, then for `TableSet.ALL` the automatic tables, derived when
    /// first asked for; `which` defaults to `TableSet.DECLARED`. Raises
    /// `SpecError` when the spec cannot derive its automatic tables.
    #[pyo3(signature = (which = PyTableSet::DECLARED))]
    fn tables(&self, which: PyTableSet) -> PyResult<Vec<String>> {
        let tables = self
            .inner
            .tables_of(which.0)
            .map_err(|e| automatic_error(&e))?;
        Ok(tables.iter().map(|table| table.name.clone()).collect())
    }

    /// The id of the segment that opens loop `name`, such as `b"CLP"`, without
    /// the element conditions the trigger may add; the copies of a loop under
    /// several parents share it, so the first is read. Raises `KeyError` for a
    /// loop the spec does not declare.
    fn trigger_segment<'py>(&self, py: Python<'py>, name: &str) -> PyResult<Bound<'py, PyBytes>> {
        let Some(id) = self.inner.loop_id(name) else {
            let known = self
                .loops()
                .iter()
                .map(|loop_name| format!("{loop_name:?}"))
                .collect::<Vec<_>>()
                .join(", ");
            return Err(PyKeyError::new_err(format!(
                "Spec.trigger_segment({name:?}): loop {name:?} is not a loop of the spec; its loops are {known}"
            )));
        };
        Ok(PyBytes::new(py, &self.inner.get(id).trigger.segment))
    }

    /// Every column of table `table` that reads one fixed element, by name, in
    /// name order; a column holding a segment index or reading a repeated group
    /// is not listed. Raises `KeyError` for a table the spec does not declare.
    fn element_sources(&self, table: &str) -> PyResult<BTreeMap<String, PyElementSource>> {
        element_source::element_sources(&self.inner, table)
    }

    /// Every column of table `table` that reads an element of each repeated
    /// group, by name, in name order; empty for a table without `repeat`.
    /// Raises `KeyError` for a table the spec does not declare.
    fn group_sources(&self, table: &str) -> PyResult<BTreeMap<String, PyGroupSource>> {
        element_source::group_sources(&self.inner, table)
    }

    /// The envelope loops, outermost first: each loop whose end segment checks
    /// it, with its trigger and end segment ids and its control positions.
    /// Empty for a spec with none.
    fn envelope(&self) -> Vec<PyEnvelopeLoop> {
        envelope_loop::envelope(&self.inner)
    }

    fn __repr__(&self) -> String {
        format!(
            "Spec(name='{}', loops={}, tables={})",
            self.inner.name(),
            self.loops().len(),
            self.inner.tables().len()
        )
    }
}
