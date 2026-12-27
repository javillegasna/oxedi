//! The SQL schema of a spec: the built-ins' cache, and the schema of any spec.

use oxedi_core::api::{
    AutomaticTablesError, Builtin, ColumnType, Identity, NestedType, Spec, TableKind, TableSet,
    UnknownBuiltin, UnknownTable, builtin, table_schema,
};
use std::sync::{Arc, OnceLock};

use crate::options::BuiltinOption;

/// The columns of one projected table, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SchemaTable {
    /// The table's name.
    pub name: String,
    /// Each column's name and core type.
    pub columns: Vec<(String, ColumnType)>,
    /// Per column, in the same order: the table a reference column points
    /// at, `None` for every other column.
    pub parents: Vec<Option<String>>,
}

/// Where a spec of a schema comes from.
#[derive(Debug, Clone)]
pub enum Origin {
    /// One of the core's built-ins.
    Builtin(&'static Builtin),
    /// A stack of packages the caller gave.
    Packages,
}

impl Origin {
    /// The built-in the spec is, when it is one.
    pub fn builtin(&self) -> Option<&'static Builtin> {
        match self {
            Origin::Builtin(builtin) => Some(builtin),
            Origin::Packages => None,
        }
    }
}

/// A spec and the schema of the tables it projects.
#[derive(Debug, Clone)]
pub struct SpecSchema {
    origin: Origin,
    spec: Arc<Spec>,
    /// Every table the spec projects, in the spec's order.
    pub tables: Arc<[SchemaTable]>,
}

impl SpecSchema {
    fn of_builtin(builtin: &'static Builtin) -> SpecSchema {
        match SpecSchema::of_spec(Origin::Builtin(builtin), Arc::clone(&builtin.spec)) {
            Ok(schema) => schema,
            // The tests of this module derive the tables of every built-in.
            Err(error) => panic!("a built-in spec derives its tables: {error}"),
        }
    }

    /// Describes the tables of `spec`, which came from `origin`; a spec
    /// that declares none and cannot derive its own is refused.
    pub fn of_spec(origin: Origin, spec: Arc<Spec>) -> Result<SpecSchema, AutomaticTablesError> {
        let tables = schema_of(&spec)?.into();
        Ok(SpecSchema {
            origin,
            spec,
            tables,
        })
    }

    /// Where the spec comes from.
    pub fn origin(&self) -> &Origin {
        &self.origin
    }

    /// The spec.
    pub fn spec(&self) -> &Spec {
        &self.spec
    }

    /// The spec, shared.
    pub fn shared_spec(&self) -> Arc<Spec> {
        Arc::clone(&self.spec)
    }

    /// The version a built-in's spec covers, as `version :=` names it;
    /// `None` for a stack of packages.
    #[cfg(test)]
    pub fn version(&self) -> Option<&'static str> {
        match self.origin {
            Origin::Builtin(builtin) => Some(builtin.version.text()),
            Origin::Packages => None,
        }
    }

    /// The schema of the table `name`, if the spec projects it.
    pub fn table(&self, name: &str) -> Option<&SchemaTable> {
        self.tables.iter().find(|table| table.name == name)
    }

    /// The schema of the table `name`; a name no table has is an
    /// `UnknownTable` that lists the tables.
    pub fn require_table(&self, name: &str) -> Result<&SchemaTable, UnknownTable> {
        self.table(name).ok_or_else(|| UnknownTable {
            name: name.to_owned(),
            tables: self.tables.iter().map(|table| table.name.clone()).collect(),
        })
    }

    /// The type of the one column of `*`: every table, in order.
    pub fn every_type(&self) -> NestedType {
        let tables = self.tables.iter();
        NestedType::of_tables(
            tables
                .map(|table| (table.name.clone(), table.columns.clone()))
                .collect(),
        )
    }

    /// The names of every table the spec projects.
    #[cfg(test)]
    pub fn table_names(&self) -> Vec<String> {
        self.tables.iter().map(|table| table.name.clone()).collect()
    }
}

/// The tables a spec is read into: the ones it declares or, for a spec that
/// declares none of its own or whose default table is automatic, every table.
fn table_set(spec: &Spec) -> TableSet {
    let declares = (spec.tables().iter()).any(|table| table.kind == TableKind::Declared);
    let default = spec.default_table();
    if declares && default.is_none_or(|name| spec.table(name).is_some()) {
        TableSet::Declared
    } else {
        TableSet::All
    }
}

/// The tables a spec projects, as the core describes them.
fn schema_of(spec: &Spec) -> Result<Vec<SchemaTable>, AutomaticTablesError> {
    let tables = spec.tables_of(table_set(spec))?.iter();
    Ok(tables
        .map(|table| {
            let table = table_schema(spec, table);
            let (columns, parents) = table
                .columns
                .into_iter()
                .map(|column| ((column.name, column.kind), column.parent))
                .unzip();
            SchemaTable {
                name: table.name,
                columns,
                parents,
            }
        })
        .collect())
}

/// Why no schema was found for a built-in.
#[derive(Debug)]
pub enum LookupError {
    /// No built-in covers the set, version or guide.
    Unknown(UnknownBuiltin),
    /// The cache does not describe the built-in of this version's text.
    Undescribed(&'static str),
}

impl From<UnknownBuiltin> for LookupError {
    fn from(source: UnknownBuiltin) -> LookupError {
        LookupError::Unknown(source)
    }
}

impl LookupError {
    /// The core's error, or the text of an internal one.
    pub fn split(self) -> Result<UnknownBuiltin, String> {
        match self {
            LookupError::Unknown(source) => Ok(source),
            LookupError::Undescribed(version) => Err(format!(
                "the schema cache has no entry for the built-in of version {version}; it is \
                 built from every built-in of the core, so this is a bug: report it"
            )),
        }
    }
}

/// A built-in of the core and its schema, described when first asked for.
#[derive(Debug)]
struct Described {
    builtin: &'static Builtin,
    schema: OnceLock<SpecSchema>,
}

impl Described {
    fn schema(&self) -> &SpecSchema {
        self.schema
            .get_or_init(|| SpecSchema::of_builtin(self.builtin))
    }
}

/// The SQL schema of each built-in spec of the core.
#[derive(Debug)]
pub struct Builtins {
    described: Vec<Described>,
}

impl Builtins {
    /// Holds every built-in the core ships, none described yet.
    pub fn load() -> Builtins {
        let described = Builtin::all().iter().map(|builtin| Described {
            builtin,
            schema: OnceLock::new(),
        });
        Builtins {
            described: described.collect(),
        }
    }

    /// Every built-in's schema.
    #[cfg(test)]
    pub fn iter(&self) -> impl Iterator<Item = &SpecSchema> {
        self.described.iter().map(Described::schema)
    }

    /// The schema of every built-in of the default built-in's transaction
    /// set: the ones `read_x12` binds.
    #[cfg(test)]
    pub fn of_the_fallback_set(&self) -> impl Iterator<Item = &SpecSchema> {
        let set = Identity::fallback().transaction;
        self.described
            .iter()
            .filter(move |described| described.builtin.transaction.as_str() == set)
            .map(Described::schema)
    }

    /// The schema of the registry's default built-in.
    #[cfg(test)]
    pub fn fallback(&self) -> &SpecSchema {
        match self.by_identity(Identity::fallback()) {
            Ok(schema) => schema,
            Err(error) => panic!("the default built-in is described: {error:?}"),
        }
    }

    /// The schema of the core's built-in `builtin`, found by its identity.
    pub fn schema_of(&self, builtin: &'static Builtin) -> Option<&SpecSchema> {
        let wanted = Identity::of(builtin);
        self.described
            .iter()
            .find(|described| Identity::of(described.builtin) == wanted)
            .map(Described::schema)
    }

    /// The schema of the built-in `identity` names.
    pub fn by_identity(&self, identity: Identity<'_>) -> Result<&SpecSchema, LookupError> {
        let found = builtin(identity)?;
        self.schema_of(found)
            .ok_or_else(|| LookupError::Undescribed(found.version.text()))
    }

    /// The schema of the built-in the `transaction`, `version` and `guide`
    /// options name.
    pub fn by_option(&self, option: &BuiltinOption) -> Result<&SpecSchema, LookupError> {
        self.by_identity(option.identity()?)
    }
}

#[cfg(test)]
mod tests;
