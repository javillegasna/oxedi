//! The automatic `parties` table: one row per segment that an occurrence
//! marked as a party captures, naming the loop instance the party belongs to
//! and the role its entity code takes in the `party` block; and the
//! `party_ids` table: one row per such segment that holds an id.

use super::{TableDef, TableKind};
use crate::value::ColumnType;

/// Name of the automatic table of parties.
pub const PARTIES_TABLE: &str = "parties";

/// Name of the automatic table of the parties' ids.
pub const PARTY_IDS_TABLE: &str = "party_ids";

/// Name of the block an occurrence takes to be read as a party.
pub const PARTY_BLOCK: &str = "party";

/// One column of the `parties` table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyColumn {
    /// The name of the loop whose instance captured the segment.
    Loop,
    /// The 1-based ordinal of that instance among its loop name's instances.
    Row,
    /// The name of the occurrence the segment took.
    Function,
    /// The loop of the instance the party belongs to: the one above when the
    /// party opens its loop, its own loop otherwise; null at the root.
    OfLoop,
    /// The 1-based ordinal of that instance; null at the root.
    OfRow,
    /// The entity code the segment holds where the block places it.
    EntityCode,
    /// The name the block gives that entity code; null when it names none.
    Role,
    /// The party's name, or its last name for a person, where the block
    /// places it.
    Name,
    /// A person's first name where the block places it; null in a segment
    /// that holds none.
    FirstName,
    /// The qualifier of the party's id, as read.
    IdQualifier,
    /// The name the block gives that qualifier; null when it names none.
    IdKind,
    /// The party's id where the block places it.
    Id,
}

impl PartyColumn {
    /// Every column, in the table's order.
    pub const ALL: [PartyColumn; 12] = [
        PartyColumn::Loop,
        PartyColumn::Row,
        PartyColumn::Function,
        PartyColumn::OfLoop,
        PartyColumn::OfRow,
        PartyColumn::EntityCode,
        PartyColumn::Role,
        PartyColumn::Name,
        PartyColumn::FirstName,
        PartyColumn::IdQualifier,
        PartyColumn::IdKind,
        PartyColumn::Id,
    ];

    /// The column's name.
    pub fn name(self) -> &'static str {
        // The names in the order the variants are declared, so a variant's
        // discriminant is its index.
        const NAMES: [&str; 12] = [
            "loop",
            "row",
            "function",
            "of_loop",
            "of_row",
            "entity_code",
            "role",
            "name",
            "first_name",
            "id_qualifier",
            "id_kind",
            "id",
        ];
        NAMES[self as usize]
    }

    /// The column's type: an integer for the ordinals, text for the rest.
    pub fn kind(self) -> ColumnType {
        match self {
            PartyColumn::Row | PartyColumn::OfRow => ColumnType::Int64 { scale: 0 },
            PartyColumn::Loop
            | PartyColumn::Function
            | PartyColumn::OfLoop
            | PartyColumn::EntityCode
            | PartyColumn::Role
            | PartyColumn::Name
            | PartyColumn::FirstName
            | PartyColumn::IdQualifier
            | PartyColumn::IdKind
            | PartyColumn::Id => ColumnType::Binary,
        }
    }
}

/// One column of the `party_ids` table: each equals the column of the same
/// name in the party's row of `parties`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartyIdColumn {
    /// As [`PartyColumn::Loop`].
    Loop,
    /// As [`PartyColumn::Row`].
    Row,
    /// As [`PartyColumn::Function`].
    Function,
    /// As [`PartyColumn::IdQualifier`].
    IdQualifier,
    /// As [`PartyColumn::IdKind`].
    IdKind,
    /// As [`PartyColumn::Id`].
    Id,
}

impl PartyIdColumn {
    /// Every column, in the table's order.
    pub const ALL: [PartyIdColumn; 6] = [
        PartyIdColumn::Loop,
        PartyIdColumn::Row,
        PartyIdColumn::Function,
        PartyIdColumn::IdQualifier,
        PartyIdColumn::IdKind,
        PartyIdColumn::Id,
    ];

    /// The column of `parties` this column equals.
    pub fn party(self) -> PartyColumn {
        match self {
            PartyIdColumn::Loop => PartyColumn::Loop,
            PartyIdColumn::Row => PartyColumn::Row,
            PartyIdColumn::Function => PartyColumn::Function,
            PartyIdColumn::IdQualifier => PartyColumn::IdQualifier,
            PartyIdColumn::IdKind => PartyColumn::IdKind,
            PartyIdColumn::Id => PartyColumn::Id,
        }
    }

    /// The column's name, that of [`Self::party`].
    pub fn name(self) -> &'static str {
        self.party().name()
    }

    /// The column's type, that of [`Self::party`].
    pub fn kind(self) -> ColumnType {
        self.party().kind()
    }
}

/// The definition of the `parties` table: like `edges`, it anchors on no
/// loop and declares no column, since its rows come from the marked
/// occurrences and its columns are [`PartyColumn::ALL`].
pub(crate) fn parties_table() -> TableDef {
    block_table(PARTIES_TABLE, TableKind::Parties)
}

/// The definition of the `party_ids` table, built as [`parties_table`]; its
/// columns are [`PartyIdColumn::ALL`].
pub(crate) fn party_ids_table() -> TableDef {
    block_table(PARTY_IDS_TABLE, TableKind::PartyIds)
}

/// A table named `name` of kind `kind` that anchors on no loop and declares
/// no column.
fn block_table(name: &str, kind: TableKind) -> TableDef {
    TableDef {
        name: name.to_string(),
        reference: name.to_string(),
        loops: Vec::new(),
        segment: None,
        repeat: None,
        occurrence: None,
        columns: Vec::new(),
        parent: None,
        ancestors: Vec::new(),
        kind,
        phi: Vec::new(),
        phi_seed: None,
        places: Vec::new(),
    }
}
