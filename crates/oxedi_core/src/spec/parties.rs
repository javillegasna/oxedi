//! The automatic `parties` table: one row per segment that an occurrence
//! marked as a party captures, naming the loop instance the party belongs to
//! and the role its entity code takes in the `party` block.

use super::{TableDef, TableKind};
use crate::value::ColumnType;

/// Name of the automatic table of parties.
pub const PARTIES_TABLE: &str = "parties";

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
        match self {
            PartyColumn::Loop => "loop",
            PartyColumn::Row => "row",
            PartyColumn::Function => "function",
            PartyColumn::OfLoop => "of_loop",
            PartyColumn::OfRow => "of_row",
            PartyColumn::EntityCode => "entity_code",
            PartyColumn::Role => "role",
            PartyColumn::Name => "name",
            PartyColumn::FirstName => "first_name",
            PartyColumn::IdQualifier => "id_qualifier",
            PartyColumn::IdKind => "id_kind",
            PartyColumn::Id => "id",
        }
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

/// The definition of the `parties` table: like `edges`, it anchors on no
/// loop and declares no column, since its rows come from the marked
/// occurrences and its columns are [`PartyColumn::ALL`].
pub(crate) fn parties_table() -> TableDef {
    TableDef {
        name: PARTIES_TABLE.to_string(),
        reference: PARTIES_TABLE.to_string(),
        loops: Vec::new(),
        segment: None,
        repeat: None,
        occurrence: None,
        columns: Vec::new(),
        parent: None,
        ancestors: Vec::new(),
        kind: TableKind::Parties,
        phi: Vec::new(),
        phi_seed: None,
        places: Vec::new(),
    }
}
