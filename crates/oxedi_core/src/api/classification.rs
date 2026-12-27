//! What a mask does with each column of a spec's tables, and who decided.

use crate::column::{Cell, NestedType, RowError, Table};
use crate::project::{MaskedAs, masked_as};
use crate::spec::{
    AutomaticTablesError, ClassifiedBy, PARTY_ID_COLUMNS, PartyColumn, Spec, TableDef, TableKind,
    TableSet, table_schema,
};
use crate::value::ColumnType;

/// The name of the classification table.
pub const CLASSIFICATION_TABLE: &str = "classification";

/// The classification table's columns, in order; each is text.
const COLUMNS: [&str; 6] = ["table", "column", "type", "state", "kind", "by"];

/// What a mask does with a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnState {
    /// Shown as read.
    Clear,
    /// Hidden as the kind.
    Masked(MaskedAs),
    /// Decided per row by its codes: a party's name and id.
    ByRow,
}

/// Who decided what a mask does with a column.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decider {
    /// The column's compiled class.
    Column(ClassifiedBy),
    /// The party block, by each row's codes.
    RowCodes,
}

/// One column of the classification.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ColumnClass {
    /// The table's name.
    pub table: String,
    /// The column's name.
    pub column: String,
    /// The type of its values.
    pub column_type: NestedType,
    /// What a mask does with it.
    pub state: ColumnState,
    /// Who decided.
    pub by: Decider,
}

impl ColumnState {
    /// `clear`, `masked` or `by_row`.
    pub fn word(self) -> &'static str {
        match self {
            ColumnState::Clear => "clear",
            ColumnState::Masked(_) => "masked",
            ColumnState::ByRow => "by_row",
        }
    }

    /// What a masked column holds; `None` when clear or by row.
    pub fn masked_as(self) -> Option<MaskedAs> {
        match self {
            ColumnState::Masked(kind) => Some(kind),
            ColumnState::Clear | ColumnState::ByRow => None,
        }
    }
}

impl Decider {
    /// `package`, `block`, `structure`, `nobody` or `row_codes`.
    pub fn word(self) -> &'static str {
        match self {
            Decider::Column(ClassifiedBy::Package) => "package",
            Decider::Column(ClassifiedBy::Block) => "block",
            Decider::Column(ClassifiedBy::Structure) => "structure",
            Decider::Column(ClassifiedBy::Nobody) => "nobody",
            Decider::RowCodes => "row_codes",
        }
    }
}

/// `text`, `integer`, `decimal`, `date` or `time`; `list` or `struct`.
fn type_word(kind: &NestedType) -> &'static str {
    match kind {
        NestedType::Column(ColumnType::Binary) => "text",
        NestedType::Column(ColumnType::Int64 { .. }) => "integer",
        NestedType::Column(ColumnType::Decimal128 { .. }) => "decimal",
        NestedType::Column(ColumnType::Date32) => "date",
        NestedType::Column(ColumnType::Time32) => "time",
        NestedType::List(_) => "list",
        NestedType::Struct(_) => "struct",
    }
}

/// A column that holds structure: shown as read.
const STRUCTURE: (ColumnState, Decider) =
    (ColumnState::Clear, Decider::Column(ClassifiedBy::Structure));

/// A column of `parties` or `party_ids`: by row where the party block hides
/// it, else structure.
fn party(column: Option<&PartyColumn>) -> (ColumnState, Decider) {
    match column.and_then(|column| column.hidden_as()) {
        Some(_) => (ColumnState::ByRow, Decider::RowCodes),
        None => STRUCTURE,
    }
}

/// The column at 0-based `at` of `table`'s schema, after `structural` columns.
fn class(
    table: &TableDef,
    at: usize,
    structural: usize,
    kind: &NestedType,
) -> (ColumnState, Decider) {
    match table.kind {
        TableKind::Declared | TableKind::Automatic => match at.checked_sub(structural) {
            Some(column) => (
                masked_as(table.phi(column), kind).map_or(ColumnState::Clear, ColumnState::Masked),
                Decider::Column(table.classified_by(column)),
            ),
            None => STRUCTURE,
        },
        TableKind::Edges => STRUCTURE,
        TableKind::Parties => party(PartyColumn::ALL.get(at)),
        TableKind::PartyIds => party(PARTY_ID_COLUMNS.get(at)),
    }
}

/// Every schema column of the tables of `which`, in order, with its class.
pub fn classification(
    spec: &Spec,
    which: TableSet,
) -> Result<Vec<ColumnClass>, AutomaticTablesError> {
    let tables = spec.tables_of(which)?;
    let mut rows = Vec::new();
    for table in tables {
        let schema = table_schema(spec, table).columns;
        let structural = schema.len().saturating_sub(table.columns.len());
        rows.extend(schema.into_iter().enumerate().map(|(at, column)| {
            let (state, by) = class(table, at, structural, &column.kind);
            ColumnClass {
                table: table.name.clone(),
                column: column.name,
                column_type: column.kind,
                state,
                by,
            }
        }));
    }
    Ok(rows)
}

/// `rows` as the `classification` table of words; `kind` is null unless masked.
pub fn classification_table(rows: &[ColumnClass]) -> Result<Table, RowError> {
    let columns = COLUMNS.map(|name| (name.to_owned(), ColumnType::Binary));
    let mut table = Table::new(CLASSIFICATION_TABLE, columns);
    let word = |text: &'static str| Cell::Binary(text.as_bytes());
    for row in rows {
        let kind = row
            .state
            .masked_as()
            .map_or(Cell::Null, |kind| word(kind.word()));
        table.push_row(&[
            Cell::Binary(row.table.as_bytes()),
            Cell::Binary(row.column.as_bytes()),
            word(type_word(&row.column_type)),
            word(row.state.word()),
            kind,
            word(row.by.word()),
        ])?;
    }
    Ok(table)
}
