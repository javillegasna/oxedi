//! The schema of the tables a spec projects: each table's columns, their
//! types and the tables their reference columns point at, known from the
//! spec alone.

use std::fmt;

use super::{
    ColumnSource, EdgeColumn, ElementDef, LOOP_COLUMN, PARTY_ID_COLUMNS, PartyColumn, ROW_COLUMN,
    SEGMENT_COLUMN, Spec, TableDef, TableKind, UnknownColumn,
};
use crate::column::NestedType;
use crate::value::{ColumnType, ElementType};

/// What a column reads, in the spec's own terms.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnKind {
    /// The index of a segment.
    SegmentIndex,
    /// An element or component; `None` when the spec does not define it.
    Element(Option<ElementType>),
}

impl fmt::Display for ColumnKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColumnKind::SegmentIndex => write!(f, "a segment index"),
            ColumnKind::Element(Some(kind)) => write!(f, "{kind}"),
            ColumnKind::Element(None) => write!(f, "an element the spec does not define"),
        }
    }
}

impl Spec {
    /// What `source` of a column of `table` reads: a segment index, or the
    /// element type the spec declares for the element (`None` when it
    /// declares none).
    pub(crate) fn column_kind(&self, table: &TableDef, source: &ColumnSource) -> ColumnKind {
        let def = match source {
            ColumnSource::Element {
                segment,
                element,
                component,
                ..
            } => self.element_def(segment, *element, *component),
            ColumnSource::SegmentIndex { .. } => return ColumnKind::SegmentIndex,
            ColumnSource::GroupElement { offset, component } => {
                match (&table.segment, table.repeat) {
                    (Some(segment), Some(repeat)) => repeat
                        .from
                        .checked_add(*offset)
                        .and_then(|position| self.element_def(segment, position, *component)),
                    _ => None,
                }
            }
        };
        ColumnKind::Element(def.map(|def| def.kind))
    }
}
/// One column of a projected table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnSchema {
    /// The column's name.
    pub name: String,
    /// The type of its values.
    pub kind: NestedType,
    /// For a reference column, the table whose `row`, the ancestor
    /// instance's ordinal, it holds; `None` for every other column.
    pub parent: Option<String>,
}

/// The columns of one projected table, in the order the projector fills
/// them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableSchema {
    /// The table's name.
    pub name: String,
    /// Every column, in order.
    pub columns: Vec<ColumnSchema>,
}

/// The column type of a declared column: its element's type, `Int64` for a
/// segment index, `Binary` for an element the spec does not define.
pub(crate) fn column_type(spec: &Spec, table: &TableDef, source: &ColumnSource) -> ColumnType {
    match spec.column_kind(table, source) {
        ColumnKind::SegmentIndex => ColumnType::Int64 { scale: 0 },
        ColumnKind::Element(kind) => ColumnType::of(kind),
    }
}

/// The type of a declared column's cells: [`column_type`], or a list of
/// [`repetition_type`] when the column reads an element that may repeat.
fn cell_type(spec: &Spec, table: &TableDef, source: &ColumnSource) -> NestedType {
    let repeated = match source {
        ColumnSource::Element {
            segment, element, ..
        } => (spec.element_def(segment, *element, None))
            .filter(|def| def.max_repetitions > 1)
            .map(|def| NestedType::list_of(repetition_type(segment, *element, def))),
        ColumnSource::GroupElement { .. } | ColumnSource::SegmentIndex { .. } => None,
    };
    repeated.unwrap_or_else(|| column_type(spec, table, source).into())
}

/// The type of one repetition of `element` of `segment`, defined by `def`:
/// its own, or a record with one field per component `def` declares.
pub(crate) fn repetition_type(segment: &[u8], element: usize, def: &ElementDef) -> NestedType {
    let column = |def: &ElementDef| NestedType::from(ColumnType::of(Some(def.kind)));
    if def.composite.is_empty() {
        return column(def);
    }
    let field = |(&component, def): (&usize, &ElementDef)| {
        (value_name(segment, element, Some(component)), column(def))
    };
    NestedType::Struct(def.composite.iter().map(field).collect())
}

/// `<segment id in lowercase><element>`, then `_<component>` for a component,
/// each position in at least two digits: `svc01_02`.
pub(crate) fn value_name(segment: &[u8], element: usize, component: Option<usize>) -> String {
    let segment = String::from_utf8_lossy(segment).to_ascii_lowercase();
    match component {
        Some(component) => format!("{segment}{element:02}_{component:02}"),
        None => format!("{segment}{element:02}"),
    }
}

/// The schema of one table of `spec`: for a declared or automatic table, the row number,
/// the anchor loop's name when the table is anchored on loops of several
/// names ([`Spec::anchors_several_names`]), the anchor segment's index, a
/// reference per table above (outermost first,
/// each naming that table as its parent), then the declared columns in name
/// order; for the `edges` table, the columns of [`EdgeColumn::ALL`]; for the
/// `parties` table, those of [`PartyColumn::ALL`]; for the `party_ids` table,
/// those of [`PARTY_ID_COLUMNS`].
/// `table` is one of `spec`'s, as [`Spec::tables_of`] gives it: its
/// `ancestors` index `spec`'s tables, and an index that names none panics.
pub fn table_schema(spec: &Spec, table: &TableDef) -> TableSchema {
    let columns = match table.kind {
        TableKind::Declared | TableKind::Automatic => declared_columns(spec, table),
        TableKind::Edges => EdgeColumn::ALL
            .iter()
            .map(|column| plain(column.name(), column.kind()))
            .collect(),
        TableKind::Parties => party_columns(&PartyColumn::ALL),
        TableKind::PartyIds => party_columns(&PARTY_ID_COLUMNS),
    };
    TableSchema {
        name: table.name.clone(),
        columns,
    }
}

/// The columns `columns` of a table the party block gives.
fn party_columns(columns: &[PartyColumn]) -> Vec<ColumnSchema> {
    (columns.iter())
        .map(|column| plain(column.name(), column.kind()))
        .collect()
}

/// A column that refers to no table.
fn plain(name: &str, kind: impl Into<NestedType>) -> ColumnSchema {
    ColumnSchema {
        name: name.to_string(),
        kind: kind.into(),
        parent: None,
    }
}

/// The columns of a declared table, in the order [`table_schema`] gives.
fn declared_columns(spec: &Spec, table: &TableDef) -> Vec<ColumnSchema> {
    let index_column = ColumnType::Int64 { scale: 0 };
    let mut columns = vec![plain(ROW_COLUMN, index_column)];
    if spec.anchors_several_names(table) {
        columns.push(plain(LOOP_COLUMN, ColumnType::Binary));
    }
    columns.push(plain(SEGMENT_COLUMN, index_column));
    for &above in &table.ancestors {
        let def = spec.table_def(above);
        columns.push(ColumnSchema {
            name: def.reference.clone(),
            kind: index_column.into(),
            parent: Some(def.name.clone()),
        });
    }
    columns.extend(
        table
            .columns
            .iter()
            .map(|(name, source)| plain(name, cell_type(spec, table, source))),
    );
    columns
}

/// The schema of every table of `spec`, in the spec's table order.
pub fn spec_schema(spec: &Spec) -> Vec<TableSchema> {
    spec.tables()
        .iter()
        .map(|table| table_schema(spec, table))
        .collect()
}

/// Every column of a table the projector fills, with its type, in order;
/// see [`table_schema`].
pub fn table_columns(spec: &Spec, table: &TableDef) -> Vec<(String, NestedType)> {
    table_schema(spec, table)
        .columns
        .into_iter()
        .map(|column| (column.name, column.kind))
        .collect()
}

/// The 0-based position and the type of column `name` in a table's schema,
/// as [`table_columns`] returns it; a name the schema does not hold is an
/// [`UnknownColumn`] that lists every column of `columns`, in order.
pub fn require_column(
    table: &str,
    columns: &[(String, NestedType)],
    name: &str,
) -> Result<(usize, NestedType), UnknownColumn> {
    columns
        .iter()
        .enumerate()
        .find_map(|(at, (column, kind))| (column == name).then(|| (at, kind.clone())))
        .ok_or_else(|| UnknownColumn {
            table: table.to_owned(),
            column: name.to_owned(),
            columns: columns.iter().map(|(column, _)| column.clone()).collect(),
        })
}
