//! The specs the core ships, found by transaction set, version and guide or by package identity.

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::{Arc, LazyLock};

use serde::Deserialize;
use serde_json::Value;

use super::build::compile_version;
use super::model::{SegmentModel, SpecModel, VersionModel};
use super::package::{Guide, Package, PackageId, Release, Stack, TransactionSet};
use super::{LoadedSpec, SpecError, merge_patch};
use crate::segment::Segment;
use crate::spec::{DeclaredVersion, Spec, chosen};

/// An X12 release a built-in spec covers. It is not specific to one
/// transaction set: other sets share the releases.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Version {
    /// 5010.
    V5010,
    /// 4010.
    V4010,
}

impl Version {
    /// Every version, in the order of the registry.
    pub const ALL: [Version; 2] = [Version::V5010, Version::V4010];

    /// The release as `version` options write it, e.g. `"5010"`.
    pub const fn text(self) -> &'static str {
        match self {
            Version::V5010 => "5010",
            Version::V4010 => "4010",
        }
    }

    /// The release word of the id's release this version covers, e.g. `"005010"`.
    pub const fn release(self) -> &'static str {
        match self {
            Version::V5010 => "005010",
            Version::V4010 => "004010",
        }
    }

    /// The version whose release word is `release`, if there is one.
    pub fn of_release(release: &Release) -> Option<Version> {
        Version::ALL
            .into_iter()
            .find(|version| version.release() == release.as_str())
    }

    /// The version `text` names, if there is one.
    pub fn parse(text: &str) -> Option<Version> {
        Version::ALL
            .into_iter()
            .find(|version| version.text() == text)
    }
}

/// A built-in's spec, compiled the first time it is read.
pub type LazySpec = LazyLock<Arc<Spec>, Box<dyn FnOnce() -> Arc<Spec> + Send>>;

/// One spec the core ships, found by the identity of its top package, or by the
/// transaction set, version and guide that identity names.
#[derive(Debug)]
pub struct Builtin {
    /// The identity of the built-in's top package.
    pub id: PackageId,
    /// The transaction set the id names, e.g. `835`, read from it once.
    pub transaction: TransactionSet,
    /// The version of the id's release, read from it once.
    pub version: Version,
    /// The guide the id names, e.g. `X222A1`, read from it once.
    pub guide: Guide,
    /// The spec.
    pub spec: LazySpec,
    /// The version the spec declares.
    pub(in crate::spec_load) declared: Option<DeclaredVersion>,
    pub(in crate::spec_load) stack: Stack<'static>,
}

impl Builtin {
    /// The built-in's JSON: its package stack composed into one value.
    #[cfg(test)]
    pub(in crate::spec_load) fn json(&self) -> Value {
        named_value(&self.stack)
    }

    /// The spec's model, composed now from the packages the built-in ships;
    /// the registry holds no model itself.
    pub fn model(&self) -> Result<SpecModel, SpecError> {
        composed(&self.stack)
    }

    /// The built-in as a loader keeps it: its model, read now, beside its compiled spec.
    pub fn loaded(&self) -> Result<LoadedSpec, SpecError> {
        self.model().map(|model| LoadedSpec {
            model,
            spec: Arc::clone(&self.spec),
        })
    }
}

impl Builtin {
    /// Every package text the crate ships, each once: the built-ins' stacks in
    /// registry order, bases first.
    pub fn packages() -> &'static [&'static str] {
        &TEXTS
    }
}

impl Spec {
    /// The built-in 835 structure.
    pub fn builtin_835() -> Spec {
        Spec::clone(&Builtin::fallback().spec)
    }

    /// The built-in 835 for version 4010: its edition packages composed over the
    /// 5010 stack.
    pub fn builtin_835_4010() -> Spec {
        Builtin::find(Builtin::fallback().transaction.as_str(), Version::V4010)
            .map(|builtin| Spec::clone(&builtin.spec))
            .expect(
                "the registry holds the 835 at 4010; spec_load::tests::builtin::find_835_4010_gives_the_4010_editions checks it",
            )
    }
}

/// Every package under `specs/`, in path order. A `static`, so the texts are embedded once: a
/// `const` is copied into every crate that uses it.
pub(in crate::spec_load) static PACKAGES: &[&str] =
    &include!(concat!(env!("OUT_DIR"), "/packages.rs"));

const VALID: &str = "a shipped package loads and a built-in's id names a transaction set, a guide \
    and a known release; the tests of spec_load::tests::builtin check it";

/// What a shipped package gives. A static text: formatting the error would
/// link its `Debug` into every build.
fn valid<T>(given: Result<T, SpecError>) -> T {
    given.unwrap_or_else(|_| panic!("{VALID}"))
}

/// The packages of `texts`, read without the strict reader: tests prove the
/// shipped ones load through it, so the browser module carries no path-tracking reader.
pub(in crate::spec_load) fn pool(texts: &[&str]) -> Vec<Package> {
    texts
        .iter()
        .map(|text| valid(Package::trusted(text)))
        .collect()
}

/// The packages of `pool` that top a built-in: of each guide, the one no
/// other package of the same guide builds on. Another guide may build on it.
fn tops(pool: &[Package]) -> impl Iterator<Item = &Package> {
    let same_guide = |one: &PackageId, other: &PackageId| {
        one.release() == other.release() && one.scope() == other.scope()
    };
    pool.iter().filter(move |top| {
        let id = top.id();
        let mut over = pool.iter().filter(|other| same_guide(other.id(), id));
        id.guide().is_some() && !over.any(|other| other.header().bases.contains(id))
    })
}

/// The order of the built-ins: the default set, then by set; the newest
/// release first; a guide with views before one without, then the latest
/// guide name, so an addendum (`X231A1`) comes before what it amends (`X231`).
fn rank(id: &PackageId) -> impl Ord + use<'_> {
    let set = id.transaction_set().map(TransactionSet::as_str);
    (
        set != Some(DEFAULT_SET),
        set,
        Reverse(id.release().as_str()),
        Reverse(id.layer()),
        Reverse(id.guide().map(Guide::as_str)),
    )
}

/// The values the packages of `stack` write at `path`, merged in order.
fn merged(stack: &Stack<'_>, path: &str) -> Value {
    let mut value = Value::Null;
    for written in stack
        .steps()
        .filter_map(|step| step.package.body().pointer(path))
    {
        merge_patch(&mut value, written);
    }
    value
}

// The version the spec of `stack` declares, read from the two values it is
// compiled from, so choosing a built-in for a file compiles none.
fn declared(stack: &Stack<'_>) -> Result<Option<DeclaredVersion>, SpecError> {
    let Some(version) =
        Option::<VersionModel>::deserialize(&merged(stack, "/version")).map_err(SpecError::Json)?
    else {
        return Ok(None);
    };
    let segment = merged(stack, &format!("/segments/{}", version.segment));
    let segment = SegmentModel::deserialize(&segment).map_err(SpecError::Json)?;
    let segments = BTreeMap::from([(version.segment.clone(), segment)]);
    compile_version(&version, &segments).map(Some)
}

// The built-in's model, its packages merged by value under the name the top
// package's id gives. The headers are not checked here;
// `spec_load::tests::builtin::the_lean_read_equals_the_checked_composition`
// proves this read gives what the checked composer gives.
fn composed(stack: &Stack<'_>) -> Result<SpecModel, SpecError> {
    SpecModel::deserialize(&named_value(stack)).map_err(SpecError::Json)
}

fn named_value(stack: &Stack<'_>) -> Value {
    let mut value = merged(stack, "");
    value["name"] = stack.top().id().spec_name().into();
    value
}

fn compiled(stack: &Stack<'_>) -> Arc<Spec> {
    Arc::new(valid(composed(stack).and_then(|model| model.compile())))
}

impl Builtin {
    fn of(top: &'static Package, pool: &'static [Package]) -> Builtin {
        let id = top.id().clone();
        let stack = valid(Stack::resolve(top, pool));
        let of_spec = stack.clone();
        Builtin {
            transaction: id.transaction_set().cloned().expect(VALID),
            version: Version::of_release(id.release()).expect(VALID),
            guide: id.guide().cloned().expect(VALID),
            declared: valid(declared(&stack)),
            spec: LazyLock::new(Box::new(move || compiled(&of_spec))),
            id,
            stack,
        }
    }
}

/// The built-ins the packages of `pool` give, in registry order; none is
/// compiled until its spec is asked for.
pub(in crate::spec_load) fn registry(pool: &'static [Package]) -> Vec<Builtin> {
    let mut tops: Vec<&Package> = tops(pool).collect();
    tops.sort_by(|one, other| rank(one.id()).cmp(&rank(other.id())));
    tops.into_iter().map(|top| Builtin::of(top, pool)).collect()
}

/// The text of each shipped package, in the order the stacks of `builtins`
/// first name it.
fn texts(builtins: &[Builtin], pool: &[Package]) -> Vec<&'static str> {
    let named = builtins.iter().flat_map(|builtin| builtin.stack.steps());
    distinct(named.map(|step| step.package.id()))
        .into_iter()
        .filter_map(|id| pool.iter().position(|package| package.id() == id))
        .filter_map(|at| PACKAGES.get(at).copied())
        .collect()
}

static POOL: LazyLock<Vec<Package>> = LazyLock::new(|| pool(PACKAGES));
static ALL: LazyLock<Vec<Builtin>> = LazyLock::new(|| registry(&POOL));
static TEXTS: LazyLock<Vec<&'static str>> = LazyLock::new(|| texts(&ALL, &POOL));

/// `items` with each value once, where it comes first.
fn distinct<T: PartialEq>(items: impl Iterator<Item = T>) -> Vec<T> {
    let mut seen = Vec::new();
    for item in items {
        if !seen.contains(&item) {
            seen.push(item);
        }
    }
    seen
}

/// The first of `builtins` of `transaction` that `version` and `guide` name;
/// `None` for either takes any.
pub(in crate::spec_load) fn first_named<'b>(
    builtins: &'b [Builtin],
    transaction: &str,
    version: Option<&str>,
    guide: Option<&str>,
) -> Result<&'b Builtin, UnknownBuiltin> {
    let at_version: Vec<&Builtin> = builtins
        .iter()
        .filter(|b| b.transaction.as_str() == transaction)
        .filter(|b| version.is_none_or(|text| b.version.text() == text))
        .collect();
    let Some(first) = at_version.first() else {
        let version = version.unwrap_or(Builtin::DEFAULT_VERSION.text());
        return Err(UnknownVersion::new(transaction, version).into());
    };
    let Some(guide) = guide else {
        return Ok(first);
    };
    let found = at_version.iter().find(|b| b.guide.as_str() == guide);
    found.copied().ok_or_else(|| {
        UnknownBuiltin::Guide(UnknownGuide {
            transaction: transaction.to_owned(),
            version: version.map(str::to_owned),
            guide: guide.to_owned(),
            known: distinct(at_version.iter().map(|b| b.guide.as_str().to_owned())),
        })
    })
}

/// The transaction header and the element that names its set. X12 fixes both,
/// so they are read before any spec is chosen.
pub(in crate::spec_load) const SET_HEADER: (&[u8], usize) = (b"ST", 1);

/// The one of `builtins` that [`Builtin::select`] chooses by its declared
/// version, if any. Segments past that version are read only when several
/// built-ins declare it: a request and its response can share a guide.
pub(in crate::spec_load) fn declared_in<'b, 's>(
    builtins: &'b [Builtin],
    segments: impl IntoIterator<Item = Segment<'s>>,
) -> Option<&'b Builtin> {
    let mut segments = segments.into_iter();
    let declared: Vec<_> = builtins.iter().map(|b| b.declared.as_ref()).collect();
    let first = builtins.get(chosen(&declared, &mut segments)?)?;
    let same: Vec<&Builtin> = builtins
        .iter()
        .filter(|b| b.declared == first.declared)
        .collect();
    if same.len() == 1 {
        return Some(first);
    }
    let (id, element) = SET_HEADER;
    let header = segments.find(|segment| segment.id == id);
    let named = |b: &&Builtin| {
        let set = b.transaction.as_str().as_bytes().to_vec();
        header
            .as_ref()
            .is_some_and(|header| header.holds(&[(element, set)]))
    };
    Some(same.into_iter().find(named).unwrap_or(first))
}

/// The transaction set of the built-in [`Builtin::fallback`] returns.
const DEFAULT_SET: &str = "835";

impl Builtin {
    /// The version of the built-in [`Builtin::fallback`] returns.
    pub const DEFAULT_VERSION: Version = Version::V5010;

    /// Every built-in, found once per process and compiled when its spec is
    /// first read; the first is the fallback.
    pub fn all() -> &'static [Builtin] {
        &ALL
    }

    /// The built-in used when a file declares no version a built-in covers.
    pub fn fallback() -> &'static Builtin {
        &Builtin::all()[0]
    }

    /// The built-in whose top package is `id`.
    pub fn get(id: &PackageId) -> Option<&'static Builtin> {
        Builtin::all().iter().find(|b| &b.id == id)
    }

    /// The built-in of `transaction` at `version`.
    pub fn find(transaction: &str, version: Version) -> Result<&'static Builtin, UnknownVersion> {
        Builtin::all()
            .iter()
            .find(|b| b.transaction.as_str() == transaction && b.version == version)
            .ok_or_else(|| UnknownVersion::new(transaction, version.text()))
    }

    /// The built-in of `transaction` at the version `text` names.
    pub fn find_text(transaction: &str, text: &str) -> Result<&'static Builtin, UnknownVersion> {
        Version::parse(text)
            .ok_or_else(|| UnknownVersion::new(transaction, text))
            .and_then(|version| Builtin::find(transaction, version))
    }

    /// The first built-in of `transaction`, in registry order, at the version
    /// and of the guide the texts name; `None` for either takes any.
    pub fn named(
        transaction: &str,
        version: Option<&str>,
        guide: Option<&str>,
    ) -> Result<&'static Builtin, UnknownBuiltin> {
        first_named(Builtin::all(), transaction, version, guide)
    }

    /// The transaction sets the built-ins cover, in registry order.
    pub fn transactions() -> Vec<&'static str> {
        distinct(Builtin::all().iter().map(|b| b.transaction.as_str()))
    }

    /// The versions of `transaction`'s built-ins, in registry order, each once.
    pub fn versions(transaction: &str) -> Vec<Version> {
        let of_set = Builtin::all()
            .iter()
            .filter(|b| b.transaction.as_str() == transaction);
        distinct(of_set.map(|b| b.version))
    }

    /// Whether a built-in of `transaction` declares `version`.
    pub fn declares(transaction: &str, version: &DeclaredVersion) -> bool {
        let mut all = Builtin::all().iter();
        all.any(|b| b.transaction.as_str() == transaction && b.declared.as_ref() == Some(version))
    }

    /// The built-in whose declared version `segments` carry, else the
    /// fallback; the rule of [`Spec::select`], sharing its code. Of several
    /// that declare that version, it is the one of the set the transaction
    /// header names, else the first.
    pub fn select<'s>(segments: impl IntoIterator<Item = Segment<'s>>) -> &'static Builtin {
        declared_in(Builtin::all(), segments).unwrap_or_else(|| Builtin::fallback())
    }
}

/// A version no built-in covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownVersion {
    /// The transaction set asked for.
    pub transaction: String,
    /// The version asked for.
    pub version: String,
    /// The versions the transaction's built-ins cover, as text; empty when
    /// no built-in covers the transaction.
    pub known: Vec<&'static str>,
}

impl UnknownVersion {
    fn new(transaction: &str, version: &str) -> UnknownVersion {
        UnknownVersion {
            transaction: transaction.to_owned(),
            version: version.to_owned(),
            known: Builtin::versions(transaction)
                .into_iter()
                .map(Version::text)
                .collect(),
        }
    }
}

impl std::error::Error for UnknownVersion {}

/// A guide no built-in of the set, at the version when one is named, covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnknownGuide {
    /// The transaction set asked for.
    pub transaction: String,
    /// The version asked for; `None` when the call named none.
    pub version: Option<String>,
    /// The guide asked for.
    pub guide: String,
    /// The guides the built-ins of that set and version cover.
    pub known: Vec<String>,
}

impl std::error::Error for UnknownGuide {}

/// Why a transaction set, a version and a guide name no built-in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UnknownBuiltin {
    /// No built-in covers the set, or the version of it.
    Version(UnknownVersion),
    /// No built-in of the set and version covers the guide.
    Guide(UnknownGuide),
}

impl From<UnknownVersion> for UnknownBuiltin {
    fn from(error: UnknownVersion) -> UnknownBuiltin {
        UnknownBuiltin::Version(error)
    }
}

/// `Display` prints the inner error in full, so there is no `source`.
impl std::error::Error for UnknownBuiltin {}
