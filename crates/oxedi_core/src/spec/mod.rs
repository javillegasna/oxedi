//! Loop specifications: the data that tells the engine how a file is structured.
//!
//! A spec is plain JSON: a map of loops, each naming its parent, the segment
//! (and optional element conditions) that opens it, the occurrences of
//! segments it may hold (named, with position, usage, maximum repeat,
//! qualifier and own code lists) and an optional segment that closes it. An
//! optional `segments` section names and types the elements of each segment
//! id, wherever the segment appears. An optional `balancing` section lists
//! amounts that must add up inside each instance of a loop. An optional
//! `default_table` names the table a reader shows when none is
//! named. The compiled spec holds index-based definitions, so the engine
//! never compares strings, and keeps no JSON; [`crate::spec_load`] reads,
//! patches and compiles it.
//!
//! The schema is split by responsibility: `reserved` (the table names a binding gives a
//! meaning of its own), `loops`, `occurrences`, `edges`
//! (the automatic table that links each loop instance to its parent), `parties`
//! (the automatic tables of the occurrences marked as parties and their ids), `elements`
//! (an element, a segment, a hierarchical level, the automatic column names), `envelope_fields` (the
//! caller's fields an envelope loop's trigger carries), `tables` and
//! `balance_rule` (a balancing rule and its text) and `blocks` (a compiled block,
//! where each concept sits and what a mask hides of a party) hold the definitions;
//! `automatic` why the automatic tables cannot be derived;
//! `occurrence_index` the occurrence a segment takes in a loop; `places` where each
//! column reads, compiled once with the spec; `datum_places` how the columns
//! read each place a masked datum can sit at; `read_index` the tables, resets,
//! read elements and watchers (the columns each captured segment feeds) of
//! each loop and segment id, indexed from the places; `id_map` the
//! map keyed by segment id; `schema` the columns of each table, known from the
//! spec alone; `unknown` the errors for a table or a column the spec does not
//! define; `selector` what selects a loop, an occurrence or a column's segment, as a message names it;
//! `syntax` the rules on which elements of a segment are present; `rule` what an element
//! allows where a segment is read or written;
//! `version` the version a compiled spec declares and the choice of a spec by
//! it; `transaction` the refusal of a file of another transaction set; `test_support` (test builds only) the small specs and helpers the tests
//! of the spec, of its loading, of the projector, of the engine and of the
//! tree share.

mod automatic;
mod balance_rule;
mod blocks;
mod datum_places;
mod edges;
mod elements;
mod envelope_fields;
mod id_map;
mod loops;
mod occurrence_index;
mod occurrences;
mod parties;
mod places;
mod read_index;
mod reserved;
mod rule;
mod schema;
mod selector;
mod syntax;
mod tables;
#[cfg(test)]
pub(crate) mod test_support;
#[cfg(test)]
mod tests;
mod transaction;
mod unknown;
mod version;

pub use automatic::{AutomaticTablesError, DerivedFrom};
pub use balance_rule::{BalanceRule, BalanceTerm, NamedTerm, Sign, Terms};
pub use blocks::{
    BlockConcept, BlockDef, BlockForm, BlockIds, BlockPlace, CodeName, Hidden, hidden,
};
pub use edges::{EDGES_TABLE, EdgeColumn, EdgeKind};
pub use elements::{ElementDef, Hierarchy, LOOP_COLUMN, ROW_COLUMN, SEGMENT_COLUMN, SegmentDef};
pub use envelope_fields::{EnvelopeField, EnvelopeFields};
pub use loops::{Control, ControlCount, LoopDef, LoopId, Trigger};
pub use occurrence_index::OccurrenceId;
pub use occurrences::{ElementEntry, OccurrenceDef, Qualifier, Setting, Usage};
pub use parties::{PARTIES_TABLE, PARTY_BLOCK, PARTY_ID_COLUMNS, PARTY_IDS_TABLE, PartyColumn};
pub use reserved::{ReservedTable, TableSourceError, WholeRead};
pub use schema::{
    ColumnKind, ColumnSchema, TableSchema, require_column, spec_schema, table_columns, table_schema,
};
pub use selector::Selector;
pub use syntax::{PositionSet, SyntaxKind, SyntaxRule, SyntaxTest};
pub use tables::{ClassifiedBy, ColumnSource, Repeat, TableDef, TableKind, TableSet};
pub use transaction::OtherTransaction;
pub use unknown::{BatchLoopError, BatchesError, NamedTablesError, UnknownColumn, UnknownTable};
pub use version::DeclaredVersion;

pub use automatic::Derivation;
pub(crate) use datum_places::{DatumPlaces, Place, PlaceRead};
pub(crate) use edges::edges_table;
pub(crate) use elements::{AUTOMATIC_COLUMNS, holds_code, rejects_code};
pub(crate) use id_map::IdMap;
pub(crate) use occurrence_index::OccurrenceIndex;
pub(crate) use occurrences::element_def;
pub(crate) use parties::{parties_table, party_ids_table};
pub(crate) use places::{
    ColumnPlace, LoopRead, OccurrencePlace, Reading, Relation, Target, Unplaced,
};
pub(crate) use read_index::{ReadIndex, ReadTarget, Reads, Watcher};
pub(crate) use rule::ElementRule;
pub(crate) use schema::{column_type, repetition_type, value_name};
pub(crate) use tables::unclassified;
pub(crate) use version::chosen;

use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::segment::Segment;

/// Every table of a spec once the automatic ones are derived, with what
/// reading the automatic ones needs.
#[derive(Debug, Clone)]
pub(crate) struct Every {
    /// [`Spec::tables`], then the automatic tables. The declared tables are
    /// cloned here so that every table is one slice, which
    /// [`Spec::tables_of`] returns; once every table was asked for, the spec
    /// holds them twice.
    tables: Vec<TableDef>,
    /// What reading the automatic tables needs; the declared ones are read
    /// through [`Spec::reads`].
    reads: ReadIndex,
}

/// A loaded, validated loop structure.
#[derive(Debug, Clone)]
pub struct Spec {
    pub(crate) name: String,
    pub(crate) loops: Vec<LoopDef>,
    /// Per loop id, the first copy of its name: the copies of one name are
    /// contiguous ids, so a name's copies run from it while the name holds.
    pub(crate) first_copies: Vec<LoopId>,
    pub(crate) occurrence_index: OccurrenceIndex,
    pub(crate) roots: Vec<LoopId>,
    pub(crate) segments: BTreeMap<Vec<u8>, SegmentDef>,
    /// The segments that declare a hierarchy, by segment id.
    pub(crate) hierarchies: BTreeMap<Vec<u8>, Hierarchy>,
    /// The compiled blocks, in name order.
    pub(crate) blocks: Vec<BlockDef>,
    /// The declared tables in name order, then `edges`.
    pub(crate) tables: Vec<TableDef>,
    /// `tables` then the automatic tables, with what reading the automatic
    /// ones needs, derived the first time every table is asked for and kept.
    pub(crate) every: OnceLock<Result<Every, AutomaticTablesError>>,
    /// What reading the tables of `tables` needs per loop and per segment id.
    pub(crate) reads: ReadIndex,
    pub(crate) balancing: Vec<BalanceRule>,
    pub(crate) default_table: Option<String>,
    pub(crate) version: Option<DeclaredVersion>,
}

impl Spec {
    /// The spec's name.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Every loop, in spec order, every copy of a loop under several parents
    /// included. Spec order is alphabetical by loop name (the JSON map is read
    /// into a `BTreeMap`), and it breaks ties between equally specific
    /// triggers; the copies of one name are contiguous.
    pub fn loops(&self) -> &[LoopDef] {
        &self.loops
    }

    /// The first copy of the name of `id`: `id` itself for a loop with one
    /// parent or none.
    pub(crate) fn first_copy(&self, id: LoopId) -> LoopId {
        self.first_copies[id.0]
    }

    /// Every copy of the name of `id`, in id order, `id` among them.
    pub(crate) fn copies(&self, id: LoopId) -> impl Iterator<Item = LoopId> + '_ {
        let first = self.first_copy(id);
        (first.0..self.loops.len())
            .map(LoopId)
            .take_while(move |&copy| self.first_copy(copy) == first)
    }

    /// Whether `table` gets its rows from the instances of loops of several
    /// names: a table without a segment whose anchors are not all copies of
    /// one name. Its rows then carry a [`LOOP_COLUMN`].
    pub fn anchors_several_names(&self, table: &TableDef) -> bool {
        let mut firsts = table.loops.iter().map(|&id| self.first_copy(id));
        let first = firsts.next();
        table.segment.is_none() && firsts.any(|copy| Some(copy) != first)
    }

    /// The loop behind an id.
    pub fn get(&self, id: LoopId) -> &LoopDef {
        &self.loops[id.0]
    }

    /// The id of a loop by name: its first copy when it sits under several
    /// parents.
    pub fn loop_id(&self, name: &str) -> Option<LoopId> {
        self.loops
            .iter()
            .position(|def| def.name == name)
            .map(LoopId)
    }

    /// The name of a loop by id.
    pub fn loop_name(&self, id: LoopId) -> &str {
        &self.loops[id.0].name
    }

    /// Top-level loops (no parent), in spec order.
    pub fn roots(&self) -> &[LoopId] {
        &self.roots
    }

    /// The element definitions of a segment id, if the spec has any.
    pub fn segment(&self, id: &[u8]) -> Option<&SegmentDef> {
        self.segments.get(id)
    }

    /// Every defined segment id with its definition, ordered by id.
    pub fn segments(&self) -> impl Iterator<Item = (&[u8], &SegmentDef)> {
        self.segments.iter().map(|(id, def)| (id.as_slice(), def))
    }

    /// The hierarchy a segment id declares; `None` when it declares none.
    pub fn hierarchy(&self, segment: &[u8]) -> Option<Hierarchy> {
        self.hierarchies.get(segment).copied()
    }

    /// Every segment id that declares a hierarchy, with it, ordered by id.
    pub fn hierarchies(&self) -> impl Iterator<Item = (&[u8], Hierarchy)> {
        (self.hierarchies.iter()).map(|(id, hierarchy)| (id.as_slice(), *hierarchy))
    }

    /// Every block the spec defines, in name order.
    pub fn blocks(&self) -> &[BlockDef] {
        &self.blocks
    }

    /// The block called `name`; `None` when the spec defines none.
    pub fn block(&self, name: &str) -> Option<&BlockDef> {
        let at = (self.blocks).binary_search_by(|block| block.name.as_str().cmp(name));
        at.ok().map(|index| &self.blocks[index])
    }

    /// Whether some occurrence of some loop is marked as a party, which gives
    /// the spec the `parties` and `party_ids` tables among every table.
    pub fn marks_parties(&self) -> bool {
        (self.loops.iter().flat_map(|def| &def.occurrences))
            .any(|occurrence| occurrence.block.as_deref() == Some(PARTY_BLOCK))
    }

    /// The definition of an element, or of one of its components; `None`
    /// when the spec does not define it.
    pub fn element_def(
        &self,
        segment: &[u8],
        element: usize,
        component: Option<usize>,
    ) -> Option<&ElementDef> {
        occurrences::element_def(&self.segments, segment, element, component)
    }

    /// Whether `element` of `segment` may repeat in one segment.
    pub(crate) fn repeats(&self, segment: &[u8], element: usize) -> bool {
        (self.element_def(segment, element, None)).is_some_and(|def| def.max_repetitions > 1)
    }

    /// Whether a mask hides some column of a declared table: one that is not
    /// clear.
    pub fn masks_anything(&self) -> bool {
        self.tables
            .iter()
            .any(|table| table.phi.iter().any(Option::is_some))
    }

    /// The declared tables in name order, then the `edges` table.
    pub fn tables(&self) -> &[TableDef] {
        &self.tables
    }

    /// The tables of `set`, as [`Spec::tables_of`] gives them, the automatic
    /// ones derived by `derivation` the first time they are asked for.
    pub(crate) fn tables_with(
        &self,
        set: TableSet,
        derivation: Derivation,
    ) -> Result<&[TableDef], AutomaticTablesError> {
        let TableSet::All = set else {
            return Ok(&self.tables);
        };
        Ok(&self.every(derivation)?.tables)
    }

    /// Every table and the read index of the automatic ones, derived the
    /// first time they are asked for.
    fn every(&self, derivation: Derivation) -> Result<&Every, AutomaticTablesError> {
        let every = self.every.get_or_init(|| {
            let automatic = (derivation.0)(self)?;
            let tables: Vec<TableDef> = self.tables.iter().cloned().chain(automatic).collect();
            let reads = ReadIndex::build(self, &tables, self.tables.len());
            Ok(Every { tables, reads })
        });
        every.as_ref().map_err(Clone::clone)
    }

    /// What reading the tables of [`Spec::tables`] needs.
    pub(crate) fn declared_reads(&self) -> Reads<'_> {
        Reads::new(&self.reads, None)
    }

    /// What reading the tables of `set` needs, the automatic tables derived
    /// as [`Spec::tables_with`] derives them.
    pub(crate) fn reads_with(
        &self,
        set: TableSet,
        derivation: Derivation,
    ) -> Result<Reads<'_>, AutomaticTablesError> {
        let automatic = match set {
            TableSet::Declared => None,
            TableSet::All => Some(self.automatic_reads(derivation)?),
        };
        Ok(Reads::new(&self.reads, automatic))
    }

    /// What reading the automatic tables needs, derived as
    /// [`Spec::tables_with`] derives them.
    pub(crate) fn automatic_reads(
        &self,
        derivation: Derivation,
    ) -> Result<&ReadIndex, AutomaticTablesError> {
        Ok(&self.every(derivation)?.reads)
    }

    /// A table of either set by its 0-based index in [`Spec::tables_of`], an
    /// index the spec gave (a table's `ancestors` or `parent`). An automatic
    /// table and its index exist only once derived, and the derived list
    /// holds the declared tables at their own indices, so the index always
    /// names a table.
    pub(crate) fn table_def(&self, index: usize) -> &TableDef {
        match self.every.get() {
            Some(Ok(every)) => &every.tables[index],
            Some(Err(_)) | None => &self.tables[index],
        }
    }

    /// The names of the tables, in the order of [`Spec::tables`].
    pub(crate) fn table_names(&self) -> Vec<String> {
        self.tables.iter().map(|table| table.name.clone()).collect()
    }

    /// The tables and loops, editable past the loader's checks, to build
    /// specs the loader refuses. It edits the loader's output without
    /// updating anything derived from it (loop children and segment lists,
    /// table parents and ancestors, the occurrence order, the compiled column
    /// places): use it only for write plan tests, which read the edited parts
    /// directly.
    #[cfg(test)]
    pub(crate) fn parts_mut(&mut self) -> (&mut Vec<TableDef>, &mut Vec<LoopDef>) {
        (&mut self.tables, &mut self.loops)
    }

    /// A table by name.
    pub fn table(&self, name: &str) -> Option<&TableDef> {
        self.tables.iter().find(|table| table.name == name)
    }

    /// A table by name; a name the spec does not define is an
    /// [`UnknownTable`] that lists the spec's tables.
    pub fn require_table(&self, name: &str) -> Result<&TableDef, UnknownTable> {
        self.table(name).ok_or_else(|| UnknownTable {
            name: name.to_owned(),
            tables: self.table_names(),
        })
    }

    /// Every balancing rule, in name order.
    pub fn balancing(&self) -> &[BalanceRule] {
        &self.balancing
    }

    /// The table a reader shows when the caller names none, when the spec
    /// declares one (`default_table`); it is always a table of the spec,
    /// declared or automatic.
    pub fn default_table(&self) -> Option<&str> {
        self.default_table.as_deref()
    }

    /// Children of a loop, or the top-level loops for `None`.
    pub fn children(&self, parent: Option<LoopId>) -> &[LoopId] {
        match parent {
            Some(id) => &self.loops[id.0].children,
            None => &self.roots,
        }
    }

    /// Ancestors of a loop, root-most first, excluding the loop itself.
    pub fn ancestors(&self, id: LoopId) -> Vec<LoopId> {
        let mut chain = Vec::new();
        self.ancestors_into(id, &mut chain);
        chain
    }

    /// Like [`ancestors`](Spec::ancestors), writing the chain into `chain`
    /// after clearing it, so a caller can reuse one buffer.
    pub fn ancestors_into(&self, id: LoopId, chain: &mut Vec<LoopId>) {
        chain.clear();
        let mut current = self.loops[id.0].parent;
        while let Some(parent) = current {
            chain.push(parent);
            current = self.loops[parent.0].parent;
        }
        chain.reverse();
    }

    /// The child of `parent` that `segment` triggers, preferring the trigger
    /// that tests the most positions; ties go to spec order.
    pub fn matching_child(&self, parent: Option<LoopId>, segment: &Segment<'_>) -> Option<LoopId> {
        self.best_match(self.children(parent).iter().copied(), segment)
    }

    /// Any loop that `segment` triggers, wherever it sits in the structure.
    pub fn matching_any(&self, segment: &Segment<'_>) -> Option<LoopId> {
        self.best_match((0..self.loops.len()).map(LoopId), segment)
    }

    fn best_match(
        &self,
        candidates: impl Iterator<Item = LoopId>,
        segment: &Segment<'_>,
    ) -> Option<LoopId> {
        candidates
            .filter(|&id| self.loops[id.0].trigger.matches(segment))
            .min_by_key(|&id| Reverse(self.loops[id.0].trigger.tested()))
    }
}
