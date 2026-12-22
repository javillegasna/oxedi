//! The columns a mask lists to show and to hide, checked against a spec.

use std::collections::BTreeMap;

use super::error::{ColumnListError, Unlistable};
use crate::spec::{ClassifiedBy, ColumnRead, Spec, TableDef, TableKind, TableSet, table_schema};

/// The list a column is in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Listed {
    /// Read as without a mask.
    Show,
    /// Masked by its type, whatever the spec says.
    Hide,
}

/// A listed column: its list and, for a column read from the file that
/// holds no structure, what it reads in the spec the lists were checked
/// against.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    listed: Listed,
    read: Option<ColumnRead>,
}

/// The columns a mask shows and hides, by table name, then column name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct ColumnLists {
    tables: BTreeMap<String, BTreeMap<String, Entry>>,
}

impl ColumnLists {
    /// The lists of `show` and `hide`, each name `table.column` of a declared
    /// or automatic table of `spec`; the first name that is not, or that is in
    /// both lists, is the error.
    pub(crate) fn checked(
        spec: &Spec,
        show: &[&str],
        hide: &[&str],
    ) -> Result<ColumnLists, ColumnListError> {
        let tables = every_table(spec);
        let mut lists = ColumnLists::default();
        let named = (show.iter().map(|name| (*name, Listed::Show)))
            .chain(hide.iter().map(|name| (*name, Listed::Hide)));
        for (name, listed) in named {
            let (def, column) = listable(spec, tables, name)?;
            let read = (def
                .columns
                .iter()
                .position(|(declared, _)| declared == column))
            .filter(|&at| def.classified_by(at) != ClassifiedBy::Structure)
            .and_then(|at| spec.read_of(def, at));
            let columns = lists.tables.entry(def.name.clone()).or_default();
            let entry = Entry { listed, read };
            if (columns.insert(column.to_owned(), entry)).is_some_and(|was| was.listed != listed) {
                let name = name.to_owned();
                return Err(ColumnListError::BothLists { name });
            }
        }
        Ok(lists)
    }

    /// The list column `column` of `def`, one of `spec`'s tables, is in,
    /// when the column reads what the listed column read in the spec the
    /// lists were checked against; `None` otherwise, and for a column that
    /// holds structure.
    pub(crate) fn get(&self, spec: &Spec, def: &TableDef, column: usize) -> Option<Listed> {
        let (name, _) = def.columns.get(column)?;
        let entry = self.tables.get(&def.name)?.get(name)?;
        let read = entry.read.as_ref()?;
        (spec.read_of(def, column).as_ref() == Some(read)).then_some(entry.listed)
    }

    /// How many columns are in `list`.
    pub(crate) fn count(&self, list: Listed) -> usize {
        let columns = self.tables.values().flat_map(BTreeMap::values);
        columns.filter(|entry| entry.listed == list).count()
    }
}

/// Every table `spec` can give. A spec that cannot derive its automatic
/// tables gives only its declared ones, so only those can be listed.
pub(crate) fn every_table(spec: &Spec) -> &[TableDef] {
    spec.tables_of(TableSet::All).unwrap_or(spec.tables())
}

/// Whether a list can name a column of `def`: one of a declared or
/// automatic table.
fn can_list(def: &TableDef) -> bool {
    matches!(def.kind, TableKind::Declared | TableKind::Automatic)
}

/// The table and column `name` lists, when it is `table.column` of a
/// declared or automatic table of `tables`, a column of its schema.
fn listable<'t, 'n>(
    spec: &Spec,
    tables: &'t [TableDef],
    name: &'n str,
) -> Result<(&'t TableDef, &'n str), ColumnListError> {
    let Some((table, column)) = name.split_once('.') else {
        let example = tables.iter().filter(|def| can_list(def)).find_map(|def| {
            let (column, _) = def.columns.first()?;
            Some(format!("{}.{column}", def.name))
        });
        let name = name.to_owned();
        return Err(ColumnListError::NoDot { name, example });
    };
    let def = listed_table(tables, name, table)?;
    let columns = table_schema(spec, def).columns;
    match columns.iter().any(|schema| schema.name == column) {
        true => Ok((def, column)),
        false => Err(ColumnListError::UnknownColumn {
            name: name.to_owned(),
            table: table.to_owned(),
            column: column.to_owned(),
            columns: columns.into_iter().map(|schema| schema.name).collect(),
        }),
    }
}

/// The table of `tables` named `table`, when a list can name its columns;
/// `name` is the listed name.
fn listed_table<'t>(
    tables: &'t [TableDef],
    name: &str,
    table: &str,
) -> Result<&'t TableDef, ColumnListError> {
    let (name, table_name) = (name.to_owned(), table.to_owned());
    let Some(def) = tables.iter().find(|def| def.name == table) else {
        let listable = tables.iter().filter(|def| can_list(def));
        let tables = listable.map(|def| def.name.clone()).collect();
        return Err(ColumnListError::UnknownTable {
            name,
            table: table_name,
            tables,
        });
    };
    let why = match def.kind {
        TableKind::Declared | TableKind::Automatic => return Ok(def),
        TableKind::Parties | TableKind::PartyIds => Unlistable::ByRowCodes,
        TableKind::Edges => Unlistable::Structure,
    };
    Err(ColumnListError::Unlistable {
        name,
        table: table_name,
        why,
    })
}
