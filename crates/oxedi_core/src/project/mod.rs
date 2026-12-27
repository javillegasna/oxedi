//! Projection of a segment stream into typed tables, with element checks.
//!
//! The projector follows the loops the engine opens and closes and fills the
//! tables of the spec. A table without a `segment` gets one row per instance
//! of its anchor loops: the row number is taken when the instance opens, each
//! column fills from the captured segment its pick chooses among those of the
//! occurrence its place reads that hold its conditions (the first by default;
//! see [`crate::vocabulary::Pick`]) while
//! the instance is open, and the row is appended when the instance closes. A
//! column that reads a loop above the anchor keeps the value it picks from
//! the enclosing instance of that loop, which starts over when an instance
//! of the loop opens, and each row copies it when it opens. A
//! table anchored on a segment gets its rows when that segment is captured,
//! one per element group when the segment repeats a group. Every row also
//! carries its number, the index of its anchor segment and, for each table
//! above it, the number of that table's open row (null when none is open).
//! A table anchored on loops of several names also carries, after its
//! number, the name of the row's anchor loop, coded by loop id: ordinals
//! count each name apart, so the number alone does not tell its rows apart.
//! A row's number is the ordinal of its anchor loop instance, the engine's
//! 1-based count of the instances of its loop name over the whole stream;
//! a table anchored on a segment, which has no instance of its own, counts
//! its rows from 1 across the stream. Either way a number keeps its meaning
//! when the tables are drained part way. A projector made with
//! [`Projector::with_tables`] fills only some tables: the others still
//! number their open rows, so the parent references of the kept ones do not
//! change, but read no column and store no row.
//!
//! The `edges` table gets one row each time an instance opens inside
//! another: the instance and the one it opens in, each named by its loop and
//! its ordinal among the instances of its loop name (the engine's count,
//! which runs over the whole stream), and the kind of the link. The
//! projector keeps a stack of the open instances, pushed when one opens and
//! popped when it closes, so the parent is the top of the stack when an
//! instance opens: one push, one look and one row per instance, in the same
//! pass as every other table. An instance at the root opens in nothing and
//! has no row.
//!
//! Every captured segment the spec defines is checked element by element as
//! it arrives: required elements, types, lengths, codes and composite
//! shapes, then the segment's syntax rules on which elements are present (an
//! element is present when it is non-empty, a composite when any of its
//! components is), one diagnostic per broken rule. Each value is checked
//! against one element rule: the element's definition, whose code list the
//! occurrence the segment takes in its loop replaces when that occurrence
//! lists its own (a segment that matches no occurrence takes the
//! definition's). An element defined without components is read as one text,
//! with any component separator it contains kept in place; components are
//! read only where the definition declares them. An element that may repeat
//! is cut at the interchange's repetition separator, each repetition is
//! checked as the element, and a column that reads it holds the list of them
//! (null when the element is absent or empty); in an element that may not
//! repeat that separator is text. A column reads the value
//! the check already parsed, so no element is parsed twice. In a text column an
//! element (or component) the segment does not have is null and one it has
//! but leaves empty is the empty text. In the other columns a value that is
//! missing, empty or does not parse as its type is null. A value whose
//! length is out of range is reported and kept.
//!
//! Allocation: appending a row collects its cells into a vector that is kept
//! from one row to the next and grows the table's buffers; each diagnostic
//! owns its text. A row being collected
//! copies the bytes of its text columns into a buffer that is reused from one
//! instance to the next, and the per-segment state (the checked values and
//! the text of a composite read as one) lives in buffers that are cleared and
//! reused. The `edges` table keeps each loop name and the kind as a code
//! into the names of the spec's loops and of the kinds, so an edge's row is
//! three codes and two integers, appended without per-cell type checks.
//!
//! Limit: a text column addresses its bytes with `i32` offsets, so it holds at
//! most `i32::MAX` bytes between two drains of the tables. A text value that
//! would go past it is not stored: its cell is null, the row is kept and a
//! level-2 diagnostic names the table, the column, the row's anchor segment
//! and the byte total. Draining the tables per transaction keeps columns far
//! below the limit.
//!
//! A projector given a [`Mask`] with [`Projector::with_mask`] masks the
//! columns the spec flags as patient data in every row it appends, and the
//! datums of its diagnostics that come from a place such a column reads; the
//! module notes of `mask.rs` say how. In the `parties` table it masks a
//! name and an id by the entity code and id qualifier the block names; in
//! the `party_ids` table, an id of the block's ids segment by the entity
//! code of the party that opened its loop instance and its own qualifier.
//!
//! The module is split by responsibility: `plan` holds the element checks
//! and syntax rule tests built from the spec; `check` the element check, the
//! syntax rule test and the parsed values it hands to the columns; `fill` the
//! row filling, the diagnostic helpers and the text read of an element;
//! `carry` the values read from loops above a table's anchor; `mask` what
//! the mask does with each column and the masking of rows and datums; `hidden`
//! the places the mask's lists hide; `quote`
//! the rewrite of another validator's message so it no longer quotes flagged
//! values; `row` the row and slot
//! state and the opening and closing of a row; `edges` the stack of open
//! instances and the rows of the `edges` table; `parties` the plans of the
//! occurrences marked as parties and the rows of the `parties` and
//! `party_ids` tables.
//! This file holds the projector and its event dispatch.

mod carry;
mod check;
mod edges;
mod fill;
mod hidden;
mod lists;
mod mask;
mod parties;
mod plan;
mod quote;
mod row;
#[cfg(test)]
mod tests;

pub use mask::MaskedAs;
pub(crate) use mask::masked_as;

use std::sync::Arc;

use crate::column::{Cell, Table, Tables};
use crate::delimiters::Delimiters;
use crate::diagnostic::{Diagnostic, locate};
use crate::engine::{Event, Instance, named_lineage};
use crate::mask::Mask;
use crate::segment::Segment;
use crate::spec::{
    AutomaticTablesError, Derivation, LoopDef, NamedTablesError, OccurrenceDef, OccurrenceId,
    PARTY_ID_COLUMNS, PartyColumn, Reads, Spec, TableDef, TableKind, TableSet, UnknownTable,
};

use carry::{Carried, carried};
use check::Checked;
use edges::{OpenInstances, declared_table, edges_table, loop_names};
use lists::Repeated;
use parties::{PartyPlans, party_table};
use plan::{Checks, SegmentCheck};
use row::{Row, TableState};

/// Turns the engine's events and the segments they name into table rows and
/// element diagnostics, one segment at a time.
#[derive(Debug, Clone)]
pub struct Projector<'s> {
    spec: &'s Spec,
    /// The tables the projector fills, those of a set of the spec; the
    /// states of `tables` are parallel to it.
    defs: &'s [TableDef],
    /// What reading `defs` needs per loop and per segment id.
    reads: Reads<'s>,
    delimiters: Delimiters,
    tables: Vec<TableState>,
    /// Per segment id: the element checks of the segment when it is captured.
    checks: Checks<'s>,
    checked: Vec<Checked>,
    /// The repetitions of the segment's elements that may repeat and a
    /// column reads.
    lists: Vec<Repeated>,
    /// The occurrence the segment being checked takes in its loop, when it
    /// narrows any of its elements.
    occurrence: Option<&'s OccurrenceDef>,
    /// The occurrence the latest captured segment matched in its loop's
    /// occurrences.
    matched: Option<OccurrenceId>,
    /// Cells of the row being appended, kept for their allocation.
    cells: Vec<Cell<'static>>,
    joined: Vec<u8>,
    diagnostics: Vec<Diagnostic>,
    /// The mask of the flagged columns, when one is given.
    mask: Option<&'s Mask>,
    /// How the spec reads each place, for masking diagnostic datums.
    datums: Option<mask::DatumMask<'s>>,
    /// The columns the mask shows on purpose, as `table.column`.
    shown: Vec<String>,
    /// The loop instances open at this point of the stream, outermost first,
    /// with the party that opened each when `party_ids` is filled.
    open: OpenInstances<'s>,
    /// The index of the `edges` table in `defs`, when the spec has one.
    edges: Option<usize>,
    /// The plans of the occurrences marked as parties, when the `parties` or
    /// the `party_ids` table is among the tables filled.
    parties: Option<PartyPlans<'s>>,
}

/// The empty table `def` gives, built the way its kind fills it; `loops` are
/// the loop names ([`loop_names`]) its coded loop columns use.
fn empty_table(spec: &Spec, def: &TableDef, loops: &Arc<[Box<[u8]>]>) -> Table {
    match def.kind {
        TableKind::Edges => edges_table(&def.name, loops),
        TableKind::Declared | TableKind::Automatic => declared_table(spec, def, loops),
        TableKind::Parties => party_table(&def.name, &PartyColumn::ALL),
        TableKind::PartyIds => party_table(&def.name, &PARTY_ID_COLUMNS),
    }
}

impl<'s> Projector<'s> {
    /// A projector at the root with empty tables: the declared tables and
    /// `edges`. `delimiters` gives the component separator, which an element
    /// read as one text keeps.
    pub fn new(spec: &'s Spec, delimiters: &Delimiters) -> Self {
        Self::build(spec, delimiters, spec.tables(), spec.declared_reads())
    }

    /// A projector that fills the tables of `set`, as [`Spec::tables_of`]
    /// gives them; [`TableSet::All`] derives the automatic tables the first
    /// time with `derivation`, and why they cannot be derived is an
    /// [`AutomaticTablesError`].
    pub fn with_set(
        spec: &'s Spec,
        delimiters: &Delimiters,
        set: TableSet,
        derivation: Derivation,
    ) -> Result<Self, AutomaticTablesError> {
        let defs = spec.tables_with(set, derivation)?;
        let reads = spec.reads_with(set, derivation)?;
        Ok(Self::build(spec, delimiters, defs, reads))
    }

    /// A projector over the tables `defs`, which `reads` indexes.
    fn build(
        spec: &'s Spec,
        delimiters: &Delimiters,
        defs: &'s [TableDef],
        reads: Reads<'s>,
    ) -> Self {
        // Only a segment some loop can capture is checked, so the checks are
        // those of the defined segments the loops capture, each once: a
        // dictionary shared by several transaction sets defines more.
        let mut checks = Checks::default();
        for id in spec.loops().iter().flat_map(LoopDef::captured_ids) {
            if let Some(def) = spec.segment(id) {
                checks.insert_with(id, || SegmentCheck::new(reads, id, def));
            }
        }
        let loops = loop_names(spec);
        let mut tables = Vec::with_capacity(defs.len());
        for def in defs {
            let carried = if def.segment.is_none() {
                carried(&def.places)
            } else {
                Vec::new()
            };
            let table = empty_table(spec, def, &loops);
            tables.push(TableState {
                taken: 0,
                loop_column: spec.anchors_several_names(def),
                open: false,
                row: Row::default(),
                carried,
                kept: true,
                collect: true,
                masked: Vec::new(),
                seed: None,
                table,
            });
        }
        let edges = defs.iter().position(|def| def.kind == TableKind::Edges);
        let at = |kind| defs.iter().position(|def| def.kind == kind);
        let parties = PartyPlans::new(spec, at(TableKind::Parties), at(TableKind::PartyIds));
        Self {
            spec,
            defs,
            reads,
            delimiters: *delimiters,
            tables,
            checks,
            checked: Vec::new(),
            lists: Vec::new(),
            occurrence: None,
            matched: None,
            cells: Vec::new(),
            joined: Vec::new(),
            diagnostics: Vec::new(),
            mask: None,
            datums: None,
            shown: Vec::new(),
            open: OpenInstances::default(),
            edges,
            parties,
        }
    }

    /// A projector that fills only the tables named in `names`, declared or
    /// automatic; a name no table has is an [`UnknownTable`] inside a
    /// [`NamedTablesError`]. Naming only declared tables derives nothing;
    /// naming another derives the automatic tables, and why they cannot be
    /// derived is the error. The rows of the kept
    /// tables, their numbers and their parent references are those
    /// [`Projector::with_set`] gives, and every element is still checked, so the
    /// diagnostics are the same except for a text value too large to store,
    /// which is reported only for a kept table. [`Projector::take_tables`]
    /// returns the kept tables only.
    pub fn with_tables(
        spec: &'s Spec,
        delimiters: &Delimiters,
        names: &[&str],
        derivation: Derivation,
    ) -> Result<Self, NamedTablesError> {
        let declared = names.iter().all(|name| spec.table(name).is_some());
        let set = if declared {
            TableSet::Declared
        } else {
            TableSet::All
        };
        let mut projector = Self::with_set(spec, delimiters, set, derivation)?;
        if let Some(name) = names
            .iter()
            .find(|name| !projector.defs.iter().any(|def| def.name == **name))
        {
            let tables = projector.defs.iter().map(|def| def.name.clone()).collect();
            let name = (*name).to_owned();
            return Err(NamedTablesError::Unknown(UnknownTable { name, tables }));
        }
        for (state, def) in projector.tables.iter_mut().zip(projector.defs) {
            state.kept = names.contains(&def.name.as_str());
            state.collect = state.kept;
        }
        let plans = projector.parties.take();
        let tables = &projector.tables;
        projector.parties = plans.and_then(|plans| plans.kept(|table| tables[table].kept));
        Ok(projector)
    }

    /// Consumes the events the engine returned for `segment` and returns the
    /// diagnostics its elements raise. `open` is `LoopEngine::path()` after the
    /// step; with the events it gives the loop path of each diagnostic. The
    /// slice is valid until the next call.
    pub fn on(
        &mut self,
        segment: &Segment<'_>,
        events: &[Event],
        open: &[Instance],
    ) -> &[Diagnostic] {
        self.diagnostics.clear();
        self.handle(Some(segment), events, open);
        if let Some(datums) = &self.datums {
            datums.apply(&mut self.diagnostics, Some(segment));
        }
        &self.diagnostics
    }

    /// Consumes the events `LoopEngine::finish` returned, which close every
    /// loop still open, appending the rows they were collecting. The projector
    /// is then back at the root and its row numbers start over, so the
    /// tables should be taken before it is fed a new stream.
    pub fn finish(&mut self, events: &[Event]) -> &[Diagnostic] {
        self.diagnostics.clear();
        self.handle(None, events, &[]);
        for state in &mut self.tables {
            state.taken = 0;
            state.carried.iter_mut().for_each(Carried::clear);
        }
        self.open.clear();
        if let Some(datums) = &self.datums {
            datums.apply(&mut self.diagnostics, None);
        }
        &self.diagnostics
    }

    /// Moves every appended row of the kept tables out, leaving them empty,
    /// and returns those tables only, in the spec's order. Rows still
    /// being collected stay, and keep their numbers. A text column holds at
    /// most `i32::MAX` bytes until it is drained; draining per transaction
    /// stays far below that (see the module notes for what happens past it).
    pub fn take_tables(&mut self) -> Tables {
        Tables::new(
            self.tables
                .iter_mut()
                .filter(|state| state.kept)
                .map(|state| state.table.take_rows())
                .collect(),
        )
    }

    /// Handles each event, then gives the diagnostics it raised the loop path
    /// of its instance. `segment` is the one the events were returned for,
    /// `None` at the end of the stream.
    fn handle(&mut self, segment: Option<&Segment<'_>>, events: &[Event], open: &[Instance]) {
        for event in events {
            let before = self.diagnostics.len();
            self.step(event, segment);
            if self.diagnostics.len() > before {
                self.locate(before, event, open, events);
            }
        }
    }

    fn step(&mut self, event: &Event, segment: Option<&Segment<'_>>) {
        match *event {
            Event::LoopOpened {
                instance,
                segment: trigger,
                ..
            } => self.opened(instance, trigger),
            Event::Captured {
                instance,
                occurrence,
                ..
            } => {
                // The engine's `finish` captures nothing, so only `on` has a segment.
                if let Some(segment) = segment {
                    self.captured(&instance, segment, occurrence);
                }
            }
            Event::LoopClosed { instance } => self.closed(instance),
            Event::Unmatched { .. } | Event::Empty { .. } => {}
        }
    }

    /// Writes the loop path of the event's instance on the diagnostics from
    /// `first` on.
    fn locate(&mut self, first: usize, event: &Event, open: &[Instance], events: &[Event]) {
        let path = named_lineage(self.spec, event, open, events);
        if !path.is_empty() {
            locate(&mut self.diagnostics[first..], path.into_iter());
        }
    }

    fn captured(&mut self, at: &Instance, segment: &Segment<'_>, found: Option<OccurrenceId>) {
        let id = at.loop_id;
        let mut joined = std::mem::take(&mut self.joined);
        let checks = std::mem::take(&mut self.checks);
        let spec = self.spec;
        self.matched = found;
        self.occurrence = found
            .map(|found| &spec.get(id).occurrences[found.index()])
            .filter(|occurrence| !occurrence.elements.is_empty());
        self.check(checks.get(segment.id), segment, &mut joined);
        for index in self.reads.each() {
            self.fill(index.watchers(id, segment.id), segment, &mut joined);
        }
        self.checks = checks;
        self.segment_rows(id, segment, &mut joined);
        self.party_captured(at, segment, found);
        self.joined = joined;
    }

    /// The diagnostics of the latest `on` or `finish`.
    pub(crate) fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}
