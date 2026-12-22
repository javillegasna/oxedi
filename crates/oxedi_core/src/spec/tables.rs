//! Table definitions: repeats and column sources.

use super::Spec;
use super::UnknownColumn;
use super::loops::LoopId;
use super::places::ColumnPlace;
use crate::value::ColumnType;
use crate::vocabulary::{Phi, Pick};

/// How a table's segment repeats a group of elements: one row per group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Repeat {
    /// 1-based position of the first group's first element.
    pub from: usize,
    /// Elements per group.
    pub step: usize,
}

impl Repeat {
    /// Whether 1-based element `position` is the element at 0-based `offset`
    /// inside some group: `from + offset + k * step` for a group `k`. With a
    /// `step` of 0, only the first group's.
    pub fn holds(&self, offset: usize, position: usize) -> bool {
        self.from
            .checked_add(offset)
            .and_then(|first| position.checked_sub(first))
            .is_some_and(|gap| gap.checked_rem(self.step).unwrap_or(gap) == 0)
    }

    /// How many groups fit when the segment defines 1-based elements up to
    /// `last`: `(last - from) / step + 1`. A segment holds at least its first
    /// group (further rows go into further segments), so the count is 1 when
    /// no element is defined at or after `from` (`last` is `None` or before
    /// it).
    pub(crate) fn capacity(&self, last: Option<usize>) -> usize {
        last.and_then(|last| last.checked_sub(self.from))
            .and_then(|span| span.checked_div(self.step))
            .map_or(1, |groups| groups.saturating_add(1))
    }
}

/// Where a column takes its value from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ColumnSource {
    /// An element (or one of its components) of the segment that `pick`
    /// chooses among those that match `segment` and `conditions` (or the
    /// named `occurrence`), read in the anchor loop instance, in the loops
    /// `loop_id` names inside it, or in the instance of `loop_id` above it;
    /// see [`Pick`]. In a table anchored on a segment, the anchor segment
    /// itself.
    Element {
        /// The loop to read from: one inside the anchor loop, or one above
        /// it; `None` for the anchor loop. The first copy of a loop under
        /// several parents: the column reads every copy in line with an anchor.
        loop_id: Option<LoopId>,
        /// The segment id; for an occurrence, the occurrence's segment.
        segment: Vec<u8>,
        /// `(1-based element position, required value)`, sorted by position;
        /// empty for an occurrence.
        conditions: Vec<(usize, Vec<u8>)>,
        /// The occurrence of the reading loop the segment must match, by
        /// name, instead of `segment` and `conditions`.
        occurrence: Option<String>,
        /// Which matching segment gives the value.
        pick: Pick,
        /// 1-based element position.
        element: usize,
        /// 1-based component position, to read one component of a composite.
        component: Option<usize>,
    },
    /// The index of the segment chosen as for `Element`.
    SegmentIndex {
        /// The loop to read from: one inside the anchor loop, or one above
        /// it; `None` for the anchor loop. The first copy of a loop under
        /// several parents: the column reads every copy in line with an anchor.
        loop_id: Option<LoopId>,
        /// The segment id; for an occurrence, the occurrence's segment.
        segment: Vec<u8>,
        /// `(1-based element position, required value)`, sorted by position;
        /// empty for an occurrence.
        conditions: Vec<(usize, Vec<u8>)>,
        /// The occurrence of the reading loop the segment must match, by
        /// name, instead of `segment` and `conditions`.
        occurrence: Option<String>,
        /// Which matching segment gives the index.
        pick: Pick,
    },
    /// An element of the row's group, in a table whose segment repeats a
    /// group: position `from + k * step + offset` for group `k`.
    GroupElement {
        /// 0-based position inside the group.
        offset: usize,
        /// 1-based component position, to read one component of a composite.
        component: Option<usize>,
    },
}

/// Where a table's rows and columns come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TableKind {
    /// A table the spec declares: its rows come from its anchor loops or
    /// segment, its columns from its declared sources.
    Declared,
    /// The automatic `edges` table: one row per loop instance that has a
    /// parent (a root instance has none), with the columns of
    /// [`super::EdgeColumn::ALL`].
    Edges,
    /// A table the core derives the first time every table is asked for:
    /// one per loop that repeats, with the loops that appear at most once
    /// inside it flattened into its columns.
    Automatic,
    /// The automatic `parties` table: one row per segment an occurrence
    /// marked as a party captures, with the columns of
    /// [`super::PartyColumn::ALL`].
    Parties,
    /// The automatic `party_ids` table: the ids of the parties, one row per
    /// id a party carries, with the columns of [`super::PARTY_ID_COLUMNS`].
    PartyIds,
}

/// Who decided whether a column holds patient data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClassifiedBy {
    /// The package wrote a word on the column: `clear` or a kind.
    Package,
    /// A block the column reads classified it.
    Block,
    /// The column holds structure: a segment index or an envelope control
    /// number or count.
    Structure,
    /// No one: no word was written and the column holds no structure.
    Nobody,
}

/// The kind of patient data a column of type `kind` holds when nobody
/// classified it: a date as a date, any other value as an id.
pub(crate) fn unclassified(kind: ColumnType) -> Phi {
    match kind {
        ColumnType::Date32 => Phi::Date,
        ColumnType::Binary
        | ColumnType::Int64 { .. }
        | ColumnType::Decimal128 { .. }
        | ColumnType::Time32 => Phi::Id,
    }
}

/// Which tables a reading fills.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableSet {
    /// The declared tables and `edges`, what a reading fills by default.
    #[default]
    Declared,
    /// The declared tables and `edges`, then the automatic tables, then
    /// `parties` and `party_ids` when the spec marks a party.
    All,
}

/// One table of the projection.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableDef {
    /// Name used in the JSON, e.g. `claims`.
    pub name: String,
    /// Name of the column that refers to a row of this table from the
    /// tables below it, e.g. `claim`; the table's name unless the spec says.
    pub reference: String,
    /// The loops whose instances (or whose segments) give rows: every copy
    /// of a loop under several parents.
    pub loops: Vec<LoopId>,
    /// With a segment, one row per occurrence of it in an anchor loop
    /// instead of one row per loop instance.
    pub segment: Option<Vec<u8>>,
    /// With a repeat, one row per element group of the segment.
    pub repeat: Option<Repeat>,
    /// With `segment`, the occurrence of the anchor loop the segment must
    /// take to give a row; `None` takes every segment with that id. Only an
    /// automatic table sets it.
    pub occurrence: Option<String>,
    /// The declared columns by name, in name order.
    pub columns: Vec<(String, ColumnSource)>,
    /// The last of `ancestors`: the nearest table above this one when its
    /// anchors sit under one chain of tables, as an index into
    /// [`Spec::tables_of`] with [`TableSet::All`].
    pub parent: Option<usize>,
    /// Every table above any of its anchors, each once, outermost first by
    /// its largest distance from an anchor counted in tables met on the way,
    /// ties by index; the last is `parent`. A row that does not sit under one
    /// of them holds null there.
    /// Each one gets an automatic column named after its `reference`, which
    /// holds the `row` of that table's open row: the ordinal of the open
    /// instance of its anchor loop.
    pub ancestors: Vec<usize>,
    /// Whether the spec declares the table, it is the automatic `edges` or
    /// the core derives it.
    pub kind: TableKind,
    /// The kind of patient data each column of `columns` holds, parallel to
    /// it; read through [`TableDef::phi`].
    pub(crate) phi: Vec<Option<Phi>>,
    /// Who classified each column of `columns`, parallel to it; read through
    /// [`TableDef::classified_by`].
    pub(crate) classified_by: Vec<ClassifiedBy>,
    /// The index in `columns` of the column whose value seeds the row's date
    /// shift; read through [`TableDef::phi_seed`].
    pub(crate) phi_seed: Option<usize>,
    /// Where each column of `columns` reads, parallel to it; read through
    /// [`Spec::places`].
    pub(crate) places: Vec<ColumnPlace>,
}

impl TableDef {
    /// The source of the declared column `name`; `None` for a name the table
    /// does not declare, including the automatic `row`, `segment` and
    /// reference columns.
    pub fn column(&self, name: &str) -> Option<&ColumnSource> {
        self.columns
            .iter()
            .find_map(|(column, source)| (column == name).then_some(source))
    }

    /// The source of the declared column `name`; a name the table does not
    /// declare is an [`UnknownColumn`] that lists the declared columns, in the
    /// order [`Self::columns`] holds them.
    pub fn require_column(&self, name: &str) -> Result<&ColumnSource, UnknownColumn> {
        self.column(name).ok_or_else(|| UnknownColumn {
            table: self.name.clone(),
            column: name.to_owned(),
            columns: self
                .columns
                .iter()
                .map(|(column, _)| column.clone())
                .collect(),
        })
    }

    /// The kind of patient data column `column_index` of [`Self::columns`]
    /// holds, or `None` when it holds none.
    pub fn phi(&self, column_index: usize) -> Option<Phi> {
        self.phi.get(column_index).copied().flatten()
    }

    /// Who classified column `column_index` of [`Self::columns`];
    /// [`ClassifiedBy::Nobody`] for an index past the columns.
    pub fn classified_by(&self, column_index: usize) -> ClassifiedBy {
        self.classified_by
            .get(column_index)
            .copied()
            .unwrap_or(ClassifiedBy::Nobody)
    }

    /// The index in [`Self::columns`] of the column whose value seeds the
    /// date shift of the table's rows.
    pub fn phi_seed(&self) -> Option<usize> {
        self.phi_seed
    }
}

/// What a column reads, by value, so the same read can be found in another
/// spec: the names of its table's anchor loops, the table's anchor segment,
/// repeat and occurrence, the name of the loop the column reads from, and its
/// source (segment id, conditions, occurrence, pick, element and component,
/// or group offset and component) without that loop's id. It leaves out the
/// element definitions (type, codes, lengths), the column's class and where
/// the loops sit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ColumnRead {
    anchors: Vec<String>,
    segment: Option<Vec<u8>>,
    repeat: Option<Repeat>,
    occurrence: Option<String>,
    from: Option<String>,
    source: ColumnSource,
}

impl Spec {
    /// What column `column` of `table` (one of this spec's) reads; `None`
    /// for an index past its columns.
    pub(crate) fn read_of(&self, table: &TableDef, column: usize) -> Option<ColumnRead> {
        let (_, source) = table.columns.get(column)?;
        let mut source = source.clone();
        let from = match &mut source {
            ColumnSource::Element { loop_id, .. } | ColumnSource::SegmentIndex { loop_id, .. } => {
                loop_id.take()
            }
            ColumnSource::GroupElement { .. } => None,
        };
        let name = |id: LoopId| self.get(id).name.clone();
        Some(ColumnRead {
            anchors: table.loops.iter().map(|&id| name(id)).collect(),
            segment: table.segment.clone(),
            repeat: table.repeat,
            occurrence: table.occurrence.clone(),
            from: from.map(name),
            source,
        })
    }
}
