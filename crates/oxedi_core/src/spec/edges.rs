//! The automatic `edges` table: one row per loop instance that has a parent,
//! linking it to the instance it sits in (a root instance has no row), each
//! instance named by its loop and its 1-based ordinal among the instances of
//! that loop name in the file.

use super::{TableDef, TableKind};
use crate::value::ColumnType;

/// Name of the automatic table of edges; it is reserved as a table name and
/// as a `ref`.
pub const EDGES_TABLE: &str = "edges";

/// One column of the `edges` table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EdgeColumn {
    /// The loop name of the instance the edge starts at.
    ChildLoop,
    /// The 1-based ordinal of that instance among its loop name's instances.
    ChildOrdinal,
    /// The loop name of the instance it sits in.
    ParentLoop,
    /// The 1-based ordinal of that instance among its loop name's instances.
    ParentOrdinal,
    /// What links the two instances, as [`EdgeKind::name`] spells it.
    Kind,
}

impl EdgeColumn {
    /// Every column, in the table's order.
    pub const ALL: [EdgeColumn; 5] = [
        EdgeColumn::ChildLoop,
        EdgeColumn::ChildOrdinal,
        EdgeColumn::ParentLoop,
        EdgeColumn::ParentOrdinal,
        EdgeColumn::Kind,
    ];

    /// The column's name.
    pub fn name(self) -> &'static str {
        match self {
            EdgeColumn::ChildLoop => "child_loop",
            EdgeColumn::ChildOrdinal => "child_ordinal",
            EdgeColumn::ParentLoop => "parent_loop",
            EdgeColumn::ParentOrdinal => "parent_ordinal",
            EdgeColumn::Kind => "kind",
        }
    }

    /// The column's type: text for the loop names and the kind, an integer
    /// for the ordinals.
    pub fn kind(self) -> ColumnType {
        match self {
            EdgeColumn::ChildLoop | EdgeColumn::ParentLoop | EdgeColumn::Kind => ColumnType::Binary,
            EdgeColumn::ChildOrdinal | EdgeColumn::ParentOrdinal => ColumnType::Int64 { scale: 0 },
        }
    }
}

/// What an edge says about the two instances it links.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum EdgeKind {
    /// The child instance sits directly inside the parent instance.
    Nesting,
}

impl EdgeKind {
    /// Every kind, in declaration order; [`EdgeKind::from_name`] searches it.
    pub const ALL: [EdgeKind; 1] = [EdgeKind::Nesting];

    /// The kind's position in [`EdgeKind::ALL`]: the code a column that codes
    /// the kinds by their names keeps for it.
    pub fn code(self) -> u32 {
        match self {
            EdgeKind::Nesting => 0,
        }
    }

    /// The kind as the `kind` column spells it.
    pub fn name(self) -> &'static str {
        match self {
            EdgeKind::Nesting => "nesting",
        }
    }

    /// The kind spelled `name`, exactly as [`EdgeKind::name`] spells it;
    /// `None` for any other bytes.
    pub fn from_name(name: &[u8]) -> Option<EdgeKind> {
        Self::ALL
            .into_iter()
            .find(|kind| kind.name().as_bytes() == name)
    }
}

/// The definition of the `edges` table: it anchors on no loop and declares no
/// column, since its rows come from the loop instances themselves and its
/// columns are [`EdgeColumn::ALL`]. The compiler appends it to the tables of
/// every spec.
pub(crate) fn edges_table() -> TableDef {
    TableDef {
        name: EDGES_TABLE.to_string(),
        reference: EDGES_TABLE.to_string(),
        loops: Vec::new(),
        segment: None,
        repeat: None,
        occurrence: None,
        columns: Vec::new(),
        parent: None,
        ancestors: Vec::new(),
        kind: TableKind::Edges,
        phi: Vec::new(),
        classified_by: Vec::new(),
        phi_seed: None,
        places: Vec::new(),
    }
}
