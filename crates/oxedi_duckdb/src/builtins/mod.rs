//! The SQL schema of a spec: the built-ins' cache, and the schema of any spec.

use oxedi_core::api::{Builtin, ColumnType, Identity, Spec, UnknownVersion, builtin, spec_schema};
use std::sync::Arc;

use crate::options::VersionOption;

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
    /// A stack of packages the caller gave, named by its top package.
    Packages {
        /// The id of the top package.
        top: String,
    },
}

impl Origin {
    /// The built-in the spec is, when it is one.
    pub fn builtin(&self) -> Option<&'static Builtin> {
        match self {
            Origin::Builtin(builtin) => Some(builtin),
            Origin::Packages { .. } => None,
        }
    }

    /// Names the origin in the text of an internal error.
    pub fn describe(&self) -> String {
        match self {
            Origin::Builtin(builtin) => {
                format!("the built-in of version {}", builtin.version.text())
            }
            Origin::Packages { top } => format!("the packages topped by {top:?}"),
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
        SpecSchema::of_spec(Origin::Builtin(builtin), Arc::clone(&builtin.spec))
    }

    /// Describes the tables of `spec`, which came from `origin`.
    pub fn of_spec(origin: Origin, spec: Arc<Spec>) -> SpecSchema {
        let tables = schema_of(&spec).into();
        SpecSchema {
            origin,
            spec,
            tables,
        }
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
            Origin::Packages { .. } => None,
        }
    }

    /// The schema of the table `name`, if the spec projects it.
    pub fn table(&self, name: &str) -> Option<&SchemaTable> {
        self.tables.iter().find(|table| table.name == name)
    }

    /// The names of every table the spec projects.
    #[cfg(test)]
    pub fn table_names(&self) -> Vec<String> {
        self.tables.iter().map(|table| table.name.clone()).collect()
    }
}

/// The tables a spec projects, as the core describes them.
fn schema_of(spec: &Spec) -> Vec<SchemaTable> {
    spec_schema(spec)
        .into_iter()
        .map(|table| {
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
        .collect()
}

/// Why no schema was found for a version.
#[derive(Debug)]
pub enum LookupError {
    /// No built-in covers the version.
    Unknown(UnknownVersion),
    /// The cache does not describe the built-in of this version's text.
    Undescribed(&'static str),
}

impl From<UnknownVersion> for LookupError {
    fn from(source: UnknownVersion) -> LookupError {
        LookupError::Unknown(source)
    }
}

impl LookupError {
    /// The core's error, or the text of an internal one.
    pub fn split(self) -> Result<UnknownVersion, String> {
        match self {
            LookupError::Unknown(source) => Ok(source),
            LookupError::Undescribed(version) => Err(format!(
                "the schema cache has no entry for the built-in of version {version}; it is \
                 built from every built-in of the core, so this is a bug: report it"
            )),
        }
    }
}

/// The SQL schema of each built-in spec of the core.
#[derive(Debug)]
pub struct Builtins {
    schemas: Vec<SpecSchema>,
}

impl Builtins {
    /// Describes every built-in the core ships.
    pub fn load() -> Builtins {
        Builtins {
            schemas: Builtin::all().iter().map(SpecSchema::of_builtin).collect(),
        }
    }

    /// Every built-in's schema.
    #[cfg(test)]
    pub fn iter(&self) -> impl Iterator<Item = &SpecSchema> {
        self.schemas.iter()
    }

    /// The schema of every built-in of the default built-in's transaction
    /// set: the ones `read_835` binds.
    #[cfg(test)]
    pub fn of_the_fallback_set(&self) -> impl Iterator<Item = &SpecSchema> {
        let set = Identity::fallback().transaction;
        self.schemas
            .iter()
            .filter(move |schema| match schema.origin {
                Origin::Builtin(builtin) => builtin.transaction.as_str() == set,
                Origin::Packages { .. } => false,
            })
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
        self.schemas.iter().find(|schema| match schema.origin {
            Origin::Builtin(known) => Identity::of(known) == wanted,
            Origin::Packages { .. } => false,
        })
    }

    /// The schema of the built-in `identity` names.
    pub fn by_identity(&self, identity: Identity<'_>) -> Result<&SpecSchema, LookupError> {
        let found = builtin(identity)?;
        self.schema_of(found)
            .ok_or_else(|| LookupError::Undescribed(found.version.text()))
    }

    /// The schema of the built-in a `version` option names.
    pub fn by_option(&self, version: &VersionOption) -> Result<&SpecSchema, LookupError> {
        self.by_identity(version.identity()?)
    }
}

#[cfg(test)]
mod tests;
