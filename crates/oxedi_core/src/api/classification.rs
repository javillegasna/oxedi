//! What a mask does with each column of a spec's tables, and who decided.

use crate::column::{Cell, RowError, Table};
use crate::spec::{
    AutomaticTablesError, ClassifiedBy, PARTY_ID_COLUMNS, PartyColumn, Spec, TableDef, TableKind,
    TableSet, table_schema,
};
use crate::value::ColumnType;
use crate::vocabulary::Phi;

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

/// What a masked column holds under a mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskedAs {
    /// The keyed token of a name.
    Name,
    /// The keyed token of an id.
    Id,
    /// The date the mask's date mode gives.
    Date,
    /// Null.
    Empty,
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
    pub kind: ColumnType,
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

impl MaskedAs {
    /// `name`, `id`, `date` or `empty`.
    pub fn word(self) -> &'static str {
        match self {
            MaskedAs::Name => "name",
            MaskedAs::Id => "id",
            MaskedAs::Date => "date",
            MaskedAs::Empty => "empty",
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

/// `text`, `integer`, `decimal`, `date` or `time`.
fn type_word(kind: ColumnType) -> &'static str {
    match kind {
        ColumnType::Binary => "text",
        ColumnType::Int64 { .. } => "integer",
        ColumnType::Decimal128 { .. } => "decimal",
        ColumnType::Date32 => "date",
        ColumnType::Time32 => "time",
    }
}

/// A column that holds structure: shown as read.
const STRUCTURE: (ColumnState, Decider) =
    (ColumnState::Clear, Decider::Column(ClassifiedBy::Structure));

/// What a mask does with a column of `kind` flagged `phi`, as its rewrite
/// of a cell does.
fn state(phi: Option<Phi>, kind: ColumnType) -> ColumnState {
    match (phi, kind) {
        (None, _) | (Some(Phi::Date), ColumnType::Binary) => ColumnState::Clear,
        (Some(Phi::Name), ColumnType::Binary) => ColumnState::Masked(MaskedAs::Name),
        (Some(Phi::Id), ColumnType::Binary) => ColumnState::Masked(MaskedAs::Id),
        (Some(Phi::Date), ColumnType::Date32) => ColumnState::Masked(MaskedAs::Date),
        (Some(_), _) => ColumnState::Masked(MaskedAs::Empty),
    }
}

/// The party columns a mask decides per row; the others hold structure.
const BY_ROW: [PartyColumn; 3] = [PartyColumn::Name, PartyColumn::FirstName, PartyColumn::Id];

/// A column of `parties` or `party_ids`.
fn party(column: Option<&PartyColumn>) -> (ColumnState, Decider) {
    match column.is_some_and(|column| BY_ROW.contains(column)) {
        true => (ColumnState::ByRow, Decider::RowCodes),
        false => STRUCTURE,
    }
}

/// The column at 0-based `at` of `table`'s schema, after `structural` columns.
fn class(
    table: &TableDef,
    at: usize,
    structural: usize,
    kind: ColumnType,
) -> (ColumnState, Decider) {
    match table.kind {
        TableKind::Declared | TableKind::Automatic => match at.checked_sub(structural) {
            Some(column) => (
                state(table.phi(column), kind),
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
            let (state, by) = class(table, at, structural, column.kind);
            ColumnClass {
                table: table.name.clone(),
                column: column.name,
                kind: column.kind,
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
            word(type_word(row.kind)),
            word(row.state.word()),
            kind,
            word(row.by.word()),
        ])?;
    }
    Ok(table)
}
