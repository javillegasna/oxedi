//! The arguments of `read_x12`, read from the bind info.
//!
//! - `mod.rs`: the named parameters and the options a call gives.
//! - `mask.rs`: the mask a call asks for and the columns it lists.
//! - `segment_range.rs`: the segments `segment_range` names.

mod mask;
mod segment_range;

use std::ffi::CString;

use libduckdb_sys as ffi;
use oxedi_core::api::{DelimiterChoice, Identity, SegmentChoice, UnknownBuiltin};

use crate::builtins::{Builtins, LookupError, SpecSchema};
use crate::copy::{OptionValue, delimiters, option_value};
use crate::error::ReadError;
use crate::files::FileSystem;
use crate::packages::{self, ListFault, PackagesError};
use crate::scan::BoundSpec;
use crate::types::{self, LogicalType};
use crate::value::Value;

pub use mask::MaskOption;

/// The SQL type of a named parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamType {
    /// A VARCHAR.
    Varchar,
    /// A BOOLEAN.
    Boolean,
    /// A list of VARCHAR.
    VarcharList,
    /// Any type, checked at bind, such as a STRUCT of some of its fields.
    Any,
}

impl ParamType {
    /// A new logical type handle for this type.
    pub fn logical_type(self) -> LogicalType {
        match self {
            ParamType::Varchar => types::varchar_type(),
            ParamType::Boolean => types::boolean_type(),
            ParamType::VarcharList => types::list_type(types::varchar_type()),
            ParamType::Any => types::any_type(),
        }
    }
}

/// The named parameters, in registration order, with their types.
pub const NAMED: [(&str, ParamType); 14] = [
    ("table_name", ParamType::Varchar),
    ("filename", ParamType::Boolean),
    ("version", ParamType::Varchar),
    ("transaction", ParamType::Varchar),
    ("guide", ParamType::Varchar),
    ("binary", ParamType::Boolean),
    ("ignore_errors", ParamType::Boolean),
    ("mask_key", ParamType::Varchar),
    ("mask_dates", ParamType::Varchar),
    ("mask_show", ParamType::VarcharList),
    ("mask_hide", ParamType::VarcharList),
    ("packages", ParamType::VarcharList),
    ("delimiters", ParamType::Any),
    ("segment_range", ParamType::Any),
];

/// What one call of `read_x12` asked for.
#[derive(Debug, Clone)]
pub struct Options {
    /// The paths as given: plain paths or glob patterns.
    pub paths: Vec<String>,
    /// The table to return.
    pub table_name: TableChoice,
    /// Whether to add a `filename` column.
    pub filename: bool,
    /// Which spec the call reads with.
    pub spec: SpecOption,
    /// Whether text columns are `BLOB` instead of `VARCHAR`.
    pub binary: bool,
    /// Whether a file that cannot be parsed is reported instead of failing.
    pub ignore_errors: bool,
    /// The mask that hides patient data, when `mask_key` was given.
    pub mask: Option<MaskOption>,
    /// Where each file's delimiters come from: its ISA, or `delimiters`.
    pub delimiters: DelimiterChoice,
    /// The segments whose rows to build: every one, or those `segment_range`
    /// names.
    pub segments: SegmentChoice,
}

/// Which table `read_x12` returns.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TableChoice {
    /// `table_name` was not given: the default table of the chosen spec.
    SpecDefault,
    /// The table `table_name` names.
    Named(String),
}

/// Which transaction set a call names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SetOption {
    /// `transaction` was not given (for `read_x12`, also NULL): the set of
    /// the registry's default built-in.
    #[default]
    Fallback,
    /// The set `transaction` names, as text.
    Named(String),
}

/// Which spec version a call names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum VersionOption {
    /// `version` was not given (for `read_x12`, also NULL): `read_x12` reads
    /// each file with the version it declares, `COPY` writes the default
    /// built-in. With a guide named, both use the guide's own version.
    #[default]
    FromFile,
    /// The version `version` names, as text.
    Named(String),
}

/// Which guide a call names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum GuideOption {
    /// `guide` was not given (for `read_x12`, also NULL): the first one of the
    /// set and version.
    #[default]
    First,
    /// The guide `guide` names, as text.
    Named(String),
}

/// The built-in a call names by its set, version and guide.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct BuiltinOption {
    /// The transaction set.
    pub set: SetOption,
    /// The version.
    pub version: VersionOption,
    /// The guide.
    pub guide: GuideOption,
}

impl BuiltinOption {
    /// The first built-in the options name; texts no built-in covers are the
    /// core's `UnknownBuiltin`.
    pub fn identity(&self) -> Result<Identity<'static>, UnknownBuiltin> {
        let transaction = match &self.set {
            SetOption::Fallback => None,
            SetOption::Named(text) => Some(text.as_str()),
        };
        let version = match &self.version {
            VersionOption::FromFile => None,
            VersionOption::Named(text) => Some(text.as_str()),
        };
        let guide = match &self.guide {
            GuideOption::First => None,
            GuideOption::Named(text) => Some(text.as_str()),
        };
        Identity::of_texts(transaction, version, guide)
    }

    /// The spec a bind reads with over `schema`: `Given` when a version or a
    /// guide was named, so every file uses it; else each file's declared
    /// version, with the identity of the schema's built-in bound.
    pub fn bound_spec(&self, schema: &SpecSchema) -> BoundSpec {
        match (&self.version, &self.guide, schema.origin().builtin()) {
            (VersionOption::FromFile, GuideOption::First, Some(builtin)) => BoundSpec::Declared {
                bound: Identity::of(builtin),
            },
            (.., named) => BoundSpec::Given(schema.shared_spec(), named),
        }
    }
}

#[cfg(test)]
impl BuiltinOption {
    /// The options of a call that gives these texts and leaves out each `None`.
    pub fn of(set: Option<&str>, version: Option<&str>, guide: Option<&str>) -> BuiltinOption {
        let text = |text: Option<&str>| text.map(str::to_owned);
        BuiltinOption {
            set: text(set).map_or(SetOption::Fallback, SetOption::Named),
            version: text(version).map_or(VersionOption::FromFile, VersionOption::Named),
            guide: text(guide).map_or(GuideOption::First, GuideOption::Named),
        }
    }
}

/// The spec a call names: a built-in by set, version and guide, or a stack of
/// package files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpecOption {
    /// A built-in of the set, or the file's own version of it.
    Builtin(BuiltinOption),
    /// The package files, bases first and the top last.
    Packages(Vec<String>),
}

impl SpecOption {
    /// The schema of the spec: a built-in's from the cache, or the stack
    /// read through the file system `file_system` gives, which is asked for
    /// only when the call names packages.
    pub fn schema<E: From<LookupError> + From<PackagesError>>(
        &self,
        builtins: &Builtins,
        file_system: impl FnOnce() -> Result<FileSystem, E>,
    ) -> Result<SpecSchema, E> {
        match self {
            SpecOption::Builtin(builtin) => Ok(builtins.by_option(builtin)?.clone()),
            SpecOption::Packages(files) => {
                Ok(packages::load(files.clone(), &file_system()?)?.schema()?)
            }
        }
    }

    /// The spec a bind reads with over `schema`, the one `self` gave.
    pub fn bound_spec(&self, schema: &SpecSchema) -> BoundSpec {
        match self {
            SpecOption::Builtin(builtin) => builtin.bound_spec(schema),
            SpecOption::Packages(_) => BoundSpec::Given(schema.shared_spec(), None),
        }
    }

    /// The spec the call names: `packages` is `None` when the option was
    /// left out, and it cannot be given with a set, a version or a guide.
    pub fn of(
        builtin: BuiltinOption,
        packages: Option<Vec<String>>,
    ) -> Result<SpecOption, PackagesError> {
        let Some(files) = packages else {
            return Ok(SpecOption::Builtin(builtin));
        };
        match (builtin.version, builtin.set, builtin.guide) {
            (VersionOption::Named(version), ..) => Err(PackagesError::WithVersion { version }),
            (_, SetOption::Named(transaction), _) => {
                Err(PackagesError::WithTransaction { transaction })
            }
            (.., GuideOption::Named(guide)) => Err(PackagesError::WithGuide { guide }),
            (VersionOption::FromFile, SetOption::Fallback, GuideOption::First) => {
                Ok(SpecOption::Packages(files))
            }
        }
    }
}

/// The `packages` parameter: `None` when left out, `null` when it is NULL.
pub(crate) fn packages_option<E: From<PackagesError>>(
    packages: Named,
    null: E,
) -> Result<Option<Vec<String>>, E> {
    match packages {
        Named::Absent => Ok(None),
        Named::Null => Err(null),
        Named::Given(value) => texts_of(&value)
            .map(Some)
            .map_err(|fault| PackagesError::from(fault).into()),
    }
}

/// A named parameter as the call gave it.
pub(crate) enum Named {
    /// Not given.
    Absent,
    /// Given as SQL NULL.
    Null,
    /// Given with a value.
    Given(Value),
}

impl Options {
    /// Reads the arguments of the bind in progress.
    ///
    /// # Safety
    ///
    /// `info` must be the bind info DuckDB passed to the running bind
    /// callback of a function registered with one positional parameter and
    /// the named parameters of [`NAMED`].
    pub unsafe fn of_bind(info: ffi::duckdb_bind_info) -> Result<Options, ReadError> {
        let bind = Bind { info };
        let paths = bind.paths()?;
        let (table_name, segments) = bind.rows()?;
        let [filename, binary, ignore_errors] =
            bind.flags(["filename", "binary", "ignore_errors"])?;
        Ok(Options {
            paths,
            table_name,
            filename,
            spec: bind.spec()?,
            binary,
            ignore_errors,
            mask: bind.mask()?,
            delimiters: bind.delimiters()?,
            segments,
        })
    }
}

/// The bind in progress, read one parameter at a time.
struct Bind {
    /// The bind info of a running bind of a function registered with one
    /// positional parameter and the named parameters of [`NAMED`]; the
    /// contract of [`Options::of_bind`].
    info: ffi::duckdb_bind_info,
}

impl Bind {
    fn named(&self, name: &str) -> Named {
        // SAFETY: `info` is a live bind info and every name read is one of
        // NAMED (the contract of `Options::of_bind`).
        unsafe { named(self.info, name) }
    }

    /// The paths of the one positional parameter.
    fn paths(&self) -> Result<Vec<String>, ReadError> {
        // SAFETY: index 0 is the one positional parameter (the contract of
        // `Options::of_bind`); the value is owned by the caller and taken by
        // `owned`.
        let path = unsafe { Value::owned(ffi::duckdb_bind_get_parameter(self.info, 0)) };
        match path {
            Some(path) => paths_of(&path),
            None => Err(ReadError::NullPath { position: None }),
        }
    }

    /// A text parameter: `None` when not given, refused when NULL.
    fn text(&self, name: &'static str) -> Result<Option<String>, ReadError> {
        match self.named(name) {
            Named::Absent => Ok(None),
            Named::Null => Err(ReadError::NullOption { name }),
            Named::Given(value) => constant(name, value.text()).map(Some),
        }
    }

    /// The spec `transaction`, `version`, `guide` and `packages` name.
    fn spec(&self) -> Result<SpecOption, ReadError> {
        let packages = packages_option(
            self.named("packages"),
            ReadError::NullOption { name: "packages" },
        )?;
        let refuse = |name, parameter, value| ReadError::MacroParameter {
            name,
            parameter,
            value,
        };
        let builtin = builtin_option(|name| self.named(name), refuse)?;
        Ok(SpecOption::of(builtin, packages)?)
    }

    /// The mask `mask_key` and `mask_dates` ask for, with the columns
    /// `mask_show` and `mask_hide` list.
    fn mask(&self) -> Result<Option<MaskOption>, ReadError> {
        let mask = mask::mask_of(self.text("mask_key")?, self.text("mask_dates")?)?;
        mask::listing(mask, self.columns("mask_show")?, self.columns("mask_hide")?)
    }

    /// The columns a mask list names: `None` when not given, refused when
    /// NULL or when one of them is.
    fn columns(&self, name: &'static str) -> Result<Option<Vec<String>>, ReadError> {
        let value = match self.named(name) {
            Named::Absent => return Ok(None),
            Named::Null => return Err(ReadError::NullOption { name }),
            Named::Given(value) => value,
        };
        let columns = value.list().into_iter().enumerate();
        columns
            .map(|(index, column)| match column {
                Some(column) => Ok(column.text()),
                None => Err(ReadError::NullMaskColumn {
                    name,
                    position: index + 1,
                }),
            })
            .collect::<Result<_, _>>()
            .map(Some)
    }

    /// A parameter of any type, checked by its reader: `None` when not
    /// given, refused when NULL.
    fn any(&self, name: &'static str) -> Result<Option<OptionValue>, ReadError> {
        match self.named(name) {
            Named::Absent => Ok(None),
            Named::Null => Err(ReadError::NullOption { name }),
            // SAFETY: `value` is a live value owned here.
            Named::Given(value) => Ok(Some(unsafe { option_value(&value) })),
        }
    }

    /// The `delimiters`: the file's ISA when not given, refused when NULL.
    fn delimiters(&self) -> Result<DelimiterChoice, ReadError> {
        let Some(given) = self.any("delimiters")? else {
            return Ok(DelimiterChoice::FromHeader);
        };
        delimiters(&given)
            .map(DelimiterChoice::Given)
            .map_err(ReadError::Delimiters)
    }

    /// The rows the call returns: the table `table_name` names, the spec's
    /// default when not given, and of it the segments `segment_range` names,
    /// every one when not given; either is refused when NULL, and the second
    /// when it is not a range.
    fn rows(&self) -> Result<(TableChoice, SegmentChoice), ReadError> {
        let table = self
            .text("table_name")?
            .map_or(TableChoice::SpecDefault, TableChoice::Named);
        let Some(given) = self.any("segment_range")? else {
            return Ok((table, SegmentChoice::Every));
        };
        match segment_range::of(&given) {
            Some(range) => Ok((table, range)),
            None => Err(ReadError::SegmentRange { given: given.shown }),
        }
    }

    /// Boolean parameters, `false` when not given, refused when NULL.
    fn flags<const N: usize>(&self, names: [&'static str; N]) -> Result<[bool; N], ReadError> {
        let mut flags = [false; N];
        for (flag, name) in flags.iter_mut().zip(names) {
            *flag = match self.named(name) {
                Named::Absent => false,
                Named::Null => return Err(ReadError::NullOption { name }),
                Named::Given(value) => value.boolean(),
            };
        }
        Ok(flags)
    }
}

/// The named parameter `name` of the bind.
///
/// # Safety
///
/// `info` must be a live bind info.
pub(crate) unsafe fn named(info: ffi::duckdb_bind_info, name: &str) -> Named {
    let Ok(name) = CString::new(name) else {
        return Named::Absent;
    };
    // SAFETY: `info` is live (caller contract) and `name` is a C string; the
    // value returned (null when the parameter was not given) is owned here.
    let raw = unsafe { ffi::duckdb_bind_get_named_parameter(info, name.as_ptr()) };
    if raw.is_null() {
        return Named::Absent;
    }
    // SAFETY: `raw` is a live value handle owned here.
    match unsafe { Value::owned(raw) } {
        Some(value) => Named::Given(value),
        None => Named::Null,
    }
}

/// The prefix of the name DuckDB gives a table macro's parameters while it
/// binds the macro's body.
const MACRO_PARAMETERS: &str = "0_macro_parameters";

/// The text of the named parameter `name`, refused when it is a table
/// macro's parameter rather than a value.
///
/// When a table macro is created, DuckDB binds its body once. A table
/// function argument that refers to a macro parameter normally defers that
/// bind to the macro's call, but a bare parameter given to a named parameter
/// with `:=` or `=>` is not recognized: DuckDB passes its qualified name,
/// `0_macro_parameters<macro>.<parameter>`, as a string constant. The C API
/// hands the bind only that string, and a bind error cannot ask DuckDB to
/// defer, so the prefix is the only sign that the value is not a constant.
/// A real table name or version never starts with it.
fn constant(name: &'static str, text: String) -> Result<String, ReadError> {
    match macro_parameter(&text) {
        Some(parameter) => Err(ReadError::MacroParameter {
            name,
            parameter,
            value: text,
        }),
        None => Ok(text),
    }
}

/// Whether `text` stands for a table macro parameter (see [`constant`]): `None`
/// when it is a value, `Some(Some(name))` with the parameter's name when
/// exactly one dot separates the macro from the parameter, and `Some(None)`
/// when more dots make the split ambiguous (the macro's name may contain a
/// dot too).
fn macro_parameter(text: &str) -> Option<Option<String>> {
    let qualified = text.strip_prefix(MACRO_PARAMETERS)?;
    let (_, parameter) = qualified.split_once('.')?;
    Some((!parameter.contains('.')).then(|| parameter.to_owned()))
}

/// The text of `transaction`, `version` or `guide`, the parameter `name`: `None` when
/// not given or NULL; a table macro's parameter is refused as `refuse`
/// builds it.
fn builtin_text<E>(
    name: &'static str,
    given: Named,
    refuse: &impl Fn(&'static str, Option<String>, String) -> E,
) -> Result<Option<String>, E> {
    let Named::Given(value) = given else {
        return Ok(None);
    };
    let text = value.text();
    match macro_parameter(&text) {
        Some(parameter) => Err(refuse(name, parameter, text)),
        None => Ok(Some(text)),
    }
}

/// The built-in the parameters `transaction`, `version` and `guide` name,
/// each read by `named`; `refuse` is as in [`builtin_text`].
pub(crate) fn builtin_option<E>(
    named: impl Fn(&'static str) -> Named,
    refuse: impl Fn(&'static str, Option<String>, String) -> E,
) -> Result<BuiltinOption, E> {
    let text = |name| builtin_text(name, named(name), &refuse);
    Ok(BuiltinOption {
        set: text("transaction")?.map_or(SetOption::Fallback, SetOption::Named),
        version: text("version")?.map_or(VersionOption::FromFile, VersionOption::Named),
        guide: text("guide")?.map_or(GuideOption::First, GuideOption::Named),
    })
}

impl From<ListFault> for ReadError {
    fn from(fault: ListFault) -> ReadError {
        match fault {
            ListFault::Empty => ReadError::EmptyPathList,
            ListFault::Null { position } => ReadError::NullPath {
                position: Some(position),
            },
            ListFault::Type { found } => ReadError::PathType { found },
        }
    }
}

/// The texts of a non-empty list of VARCHAR.
pub(crate) fn texts_of(value: &Value) -> Result<Vec<String>, ListFault> {
    if value.type_id() != ffi::DUCKDB_TYPE_DUCKDB_TYPE_LIST {
        return Err(ListFault::Type {
            found: value.type_name(),
        });
    }
    let items = value.list();
    if items.is_empty() {
        return Err(ListFault::Empty);
    }
    items
        .iter()
        .enumerate()
        .map(|(index, item)| match item {
            None => Err(ListFault::Null {
                position: index + 1,
            }),
            Some(item) if item.type_id() == ffi::DUCKDB_TYPE_DUCKDB_TYPE_VARCHAR => Ok(item.text()),
            Some(_) => Err(ListFault::Type {
                found: value.type_name(),
            }),
        })
        .collect()
}

/// The paths of a VARCHAR or a list of VARCHAR.
fn paths_of(value: &Value) -> Result<Vec<String>, ReadError> {
    if value.type_id() == ffi::DUCKDB_TYPE_DUCKDB_TYPE_VARCHAR {
        return Ok(vec![value.text()]);
    }
    Ok(texts_of(value)?)
}

#[cfg(test)]
mod tests;
