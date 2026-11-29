//! The built-in 835 specs `read_835` chooses from, each with the columns of
//! every table it projects.

use oxedi_core::api::{Builtin, ColumnType, Identity, Spec, UnknownVersion, builtin, spec_schema};

use crate::options::VersionOption;

/// The columns of one projected table, in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinTable {
    /// The table's name.
    pub name: String,
    /// Each column's name and core type.
    pub columns: Vec<(String, ColumnType)>,
    /// Per column, in the same order: the table a reference column points
    /// at, `None` for every other column.
    pub parents: Vec<Option<String>>,
}

/// One built-in spec of the core and the schema of its tables.
#[derive(Debug)]
pub struct BuiltinSchema {
    /// The core's built-in.
    builtin: &'static Builtin,
    /// Every table the spec projects, in the spec's order.
    pub tables: Vec<BuiltinTable>,
}

impl BuiltinSchema {
    fn new(builtin: &'static Builtin) -> BuiltinSchema {
        BuiltinSchema {
            builtin,
            tables: schema_of(&builtin.spec),
        }
    }

    /// The version the spec covers, as `version :=` names it.
    pub fn version(&self) -> &'static str {
        self.builtin.version.text()
    }

    /// The transaction set and version the schema describes.
    pub fn identity(&self) -> Identity<'static> {
        Identity::of(self.builtin)
    }

    /// The spec.
    pub fn spec(&self) -> &'static Spec {
        &self.builtin.spec
    }

    /// The schema of the table `name`, if the spec projects it.
    pub fn table(&self, name: &str) -> Option<&BuiltinTable> {
        self.tables.iter().find(|table| table.name == name)
    }

    /// The names of every table the spec projects.
    #[cfg(test)]
    pub fn table_names(&self) -> Vec<String> {
        self.tables.iter().map(|table| table.name.clone()).collect()
    }
}

/// The tables a spec projects, as the core describes them.
fn schema_of(spec: &Spec) -> Vec<BuiltinTable> {
    spec_schema(spec)
        .into_iter()
        .map(|table| {
            let (columns, parents) = table
                .columns
                .into_iter()
                .map(|column| ((column.name, column.kind), column.parent))
                .unzip();
            BuiltinTable {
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
    schemas: Vec<BuiltinSchema>,
}

impl Builtins {
    /// Describes every built-in the core ships.
    pub fn load() -> Builtins {
        Builtins {
            schemas: Builtin::all().iter().map(BuiltinSchema::new).collect(),
        }
    }

    /// Every built-in's schema.
    #[cfg(test)]
    pub fn iter(&self) -> impl Iterator<Item = &BuiltinSchema> {
        self.schemas.iter()
    }

    /// The schema of the registry's default built-in.
    #[cfg(test)]
    pub fn fallback(&self) -> &BuiltinSchema {
        match self.by_identity(Identity::fallback()) {
            Ok(schema) => schema,
            Err(error) => panic!("the default built-in is described: {error:?}"),
        }
    }

    /// The schema of the core's built-in `builtin`, found by its identity.
    pub fn schema_of(&self, builtin: &'static Builtin) -> Option<&BuiltinSchema> {
        let wanted = Identity::of(builtin);
        self.schemas
            .iter()
            .find(|schema| Identity::of(schema.builtin) == wanted)
    }

    /// The schema of the built-in `identity` names.
    pub fn by_identity(&self, identity: Identity<'_>) -> Result<&BuiltinSchema, LookupError> {
        let found = builtin(identity)?;
        self.schema_of(found)
            .ok_or_else(|| LookupError::Undescribed(found.version.text()))
    }

    /// The schema of the built-in a `version` option names.
    pub fn by_option(&self, version: &VersionOption) -> Result<&BuiltinSchema, LookupError> {
        self.by_identity(version.identity()?)
    }

    /// The schema of the built-in the version `text` names, in the
    /// registry's default transaction set.
    pub fn by_version(&self, text: &str) -> Result<&BuiltinSchema, LookupError> {
        self.by_identity(Identity::at_text(text)?)
    }
}

#[cfg(test)]
mod tests;
