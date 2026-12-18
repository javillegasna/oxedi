//! The automatic tables a spec derives the first time every table is asked
//! for: one per loop that repeats, with the loops that appear at most once
//! inside it flattened into its columns, and one per segment that repeats
//! inside a loop, then, when the spec marks a party, the `parties` and
//! `party_ids` tables.

use std::fmt::Write as _;

use super::compile::link_automatic;
use super::error::SpecError;
use super::exposure::{exposures, take_exposures};
use super::places::place_columns;
use super::table_error::{LoopNameClash, TableDefError};
use crate::spec::{
    AUTOMATIC_COLUMNS, AutomaticTablesError, ClassifiedBy, ColumnSource, DerivedFrom, EDGES_TABLE,
    ElementDef, LoopDef, LoopId, OccurrenceDef, PARTY_BLOCK, ReservedTable, Spec, TableDef,
    TableKind, parties_table, party_ids_table,
};
use crate::value::ElementType;
use crate::vocabulary::{Phi, Pick};

/// An occurrence that gives columns to an automatic table.
struct Part<'s> {
    /// The anchor of the table: the first copy of the loop that holds it.
    holder: LoopId,
    /// The loop it sits in, by its first copy.
    member: LoopId,
    occurrence: &'s OccurrenceDef,
}

/// The automatic tables of `spec`, in name order, each linked to the
/// automatic tables above it, with the places of their columns, then the
/// `parties` and `party_ids` tables when the spec marks a party;
/// `spec.tables()` holds the tables before them.
pub(super) fn automatic_tables(spec: &Spec) -> Result<Vec<TableDef>, AutomaticTablesError> {
    let holders = holders(spec);
    // The copies of a name share its occurrences, so each name gives its
    // parts and its segment tables once, through its first copy.
    let mut parts = Vec::new();
    let mut tables = Vec::new();
    for (index, def) in spec.loops().iter().enumerate() {
        let member = LoopId(index);
        let Some(holder) = holders[index].filter(|_| spec.first_copy(member) == member) else {
            continue;
        };
        let part = |occurrence| Part {
            holder,
            member,
            occurrence,
        };
        let (columns, repeating) = split_parts(def);
        parts.extend(columns.into_iter().map(part));
        let segment_table = |occurrence| segment_table(spec, member, occurrence);
        tables.extend(repeating.into_iter().map(segment_table));
    }
    tables.extend(
        (0..holders.len())
            .map(LoopId)
            .filter(|&id| holders[id.index()] == Some(id))
            .map(|anchor| table(spec, anchor, &parts)),
    );
    // A stable sort keeps a segment table before a loop table of its name.
    tables.sort_by(|a, b| a.name.cmp(&b.name));
    check_names(spec, &tables)?;
    link_automatic(spec, &mut tables, spec.tables().len())?;
    let places = place_columns(spec, &tables);
    for (table, places) in tables.iter_mut().zip(places) {
        table.places = places;
        let said = exposures(spec, table);
        take_exposures(table, said);
    }
    if spec.marks_parties() {
        let block_tables = [parties_table(), party_ids_table()];
        let check = |table: &TableDef| check_block_table(spec, &tables, &table.name);
        block_tables.iter().try_for_each(check)?;
        tables.extend(block_tables);
    }
    Ok(tables)
}

/// Refuses a declared table or an automatic table, `tables` in name order,
/// that takes the name `name` of a table the party block gives.
fn check_block_table(
    spec: &Spec,
    tables: &[TableDef],
    name: &str,
) -> Result<(), AutomaticTablesError> {
    if spec.table(name).is_some() {
        let (name, block) = (name.to_string(), PARTY_BLOCK.to_string());
        return Err(AutomaticTablesError::NameOfBlockTable { name, block });
    }
    let by_name = |table: &TableDef| table.name.as_str().cmp(name);
    match tables.binary_search_by(by_name) {
        Ok(at) => Err(AutomaticTablesError::TableNamedTwice {
            first: Box::new(table_origin(spec, &tables[at])),
            second: Box::new(DerivedFrom::Block {
                name: PARTY_BLOCK.to_string(),
            }),
            name: name.to_string(),
        }),
        Err(_) => Ok(()),
    }
}

/// What an automatic table or reference column named `name` would clash with.
fn name_clash(name: &str) -> Option<LoopNameClash> {
    if AUTOMATIC_COLUMNS.contains(&name) {
        return Some(LoopNameClash::AutomaticColumn);
    }
    if name == EDGES_TABLE {
        return Some(LoopNameClash::EdgesTable);
    }
    ReservedTable::of(name).map(LoopNameClash::ReservedTable)
}

/// Refuses, when the spec loads, a loop that gets an automatic table and is
/// named like an automatic column, `edges` or a reserved table: the table and its reference
/// column could not take the name.
pub(super) fn check_loop_names(spec: &Spec) -> Result<(), SpecError> {
    let holders = holders(spec);
    let reserved = (0..holders.len()).map(LoopId).find_map(|id| {
        let clash = name_clash(spec.loop_name(id))?;
        (holders[id.index()] == Some(id)).then_some((id, clash))
    });
    let Some((id, clash)) = reserved else {
        return Ok(());
    };
    let loop_name = spec.loop_name(id).to_string();
    Err(SpecError::BadTable {
        table: loop_name.clone(),
        column: None,
        reason: TableDefError::ReservedLoopName { loop_name, clash },
    })
}

/// Refuses two automatic tables of one name, a declared table named like an
/// automatic one and a column name derived twice in one automatic table.
/// `tables` is in name order, so a name taken twice is two neighbours and
/// each declared name is a binary search.
fn check_names(spec: &Spec, tables: &[TableDef]) -> Result<(), AutomaticTablesError> {
    if let Some([first, second]) = (tables.windows(2)).find(|pair| pair[0].name == pair[1].name) {
        return Err(AutomaticTablesError::TableNamedTwice {
            name: first.name.clone(),
            first: Box::new(table_origin(spec, first)),
            second: Box::new(table_origin(spec, second)),
        });
    }
    for table in tables {
        derived_twice(spec, table)?;
    }
    let by_name = |name: &str| tables.binary_search_by(|table| table.name.as_str().cmp(name));
    match (spec.tables().iter()).find(|declared| by_name(&declared.name).is_ok()) {
        Some(declared) => Err(AutomaticTablesError::NameOfAutomaticTable {
            name: declared.name.clone(),
        }),
        None => Ok(()),
    }
}

/// Where the name of an automatic table comes from: the occurrence a segment
/// table reads, or the loop a loop table is anchored on.
fn table_origin(spec: &Spec, table: &TableDef) -> DerivedFrom {
    match (&table.occurrence, table.loops.first()) {
        (Some(occurrence), Some(&id)) => DerivedFrom::Occurrence {
            loop_name: spec.loop_name(id).to_string(),
            occurrence: occurrence.clone(),
        },
        _ => DerivedFrom::Loop {
            name: table.name.clone(),
        },
    }
}

/// Refuses the first column name, in byte order, that `table` derives twice,
/// naming where each of its first two columns comes from.
fn derived_twice(spec: &Spec, table: &TableDef) -> Result<(), AutomaticTablesError> {
    // Owned names reuse the sort of `String` lists the loader already has.
    let mut names: Vec<String> = table.columns.iter().map(|(name, _)| name.clone()).collect();
    names.sort_unstable();
    let twice = names.windows(2).find_map(|pair| match pair {
        [a, b] if a == b => Some(a.as_str()),
        _ => None,
    });
    let Some(name) = twice else {
        return Ok(());
    };
    let mut origins = (table.columns.iter())
        .filter(|(column, _)| column == name)
        .map(|(_, source)| Box::new(origin(spec, table, source)));
    let (Some(first), Some(second)) = (origins.next(), origins.next()) else {
        return Ok(());
    };
    Err(AutomaticTablesError::DerivedTwice {
        table: table.name.clone(),
        name: name.to_string(),
        first,
        second,
    })
}

/// Where an automatic column comes from: the occurrence it reads, in the
/// loop it names or the table's own; a column that names no occurrence comes
/// from the table's loop.
fn origin(spec: &Spec, table: &TableDef, source: &ColumnSource) -> DerivedFrom {
    let ColumnSource::Element {
        loop_id,
        occurrence: Some(occurrence),
        ..
    } = source
    else {
        let name = table.name.clone();
        return DerivedFrom::Loop { name };
    };
    let loop_name = loop_id.map_or(table.name.as_str(), |id| spec.loop_name(id));
    DerivedFrom::Occurrence {
        loop_name: loop_name.to_string(),
        occurrence: occurrence.clone(),
    }
}

/// Per loop id, the first copy of the loop whose automatic table holds it;
/// every id gets one.
fn holders(spec: &Spec) -> Vec<Option<LoopId>> {
    let mut holders = vec![None; spec.loops().len()];
    for index in 0..holders.len() {
        holder(spec, LoopId(index), &mut holders);
    }
    holders
}

/// The holder of `id`, decided once for every copy of its name: the name's
/// first copy when the name gets a table (a root, a copy that may repeat, or
/// copies whose parents sit in tables of different names), else the holder
/// of its parents. The parents are decided first; the loops form a tree, so
/// the recursion ends at the roots.
fn holder(spec: &Spec, id: LoopId, holders: &mut [Option<LoopId>]) -> LoopId {
    if let Some(known) = holders[id.index()] {
        return known;
    }
    let held: Vec<Option<LoopId>> = (spec.copies(id))
        .map(|copy| (spec.get(copy).parent).map(|parent| holder(spec, parent, holders)))
        .collect();
    let repeats = spec.copies(id).any(|copy| spec.get(copy).max != Some(1));
    let found = match held.split_first() {
        Some((&Some(above), rest))
            if !repeats && rest.iter().all(|&other| other == Some(above)) =>
        {
            above
        }
        _ => spec.first_copy(id),
    };
    for copy in spec.copies(id) {
        holders[copy.index()] = Some(found);
    }
    found
}

/// The occurrences of `def`, split in one pass: those that give columns
/// (they appear at most once, or the trigger opens on them), then those that
/// get a segment table.
fn split_parts(def: &LoopDef) -> (Vec<&OccurrenceDef>, Vec<&OccurrenceDef>) {
    let trigger = def.trigger_occurrence();
    let mut split = (Vec::new(), Vec::new());
    for (at, occurrence) in def.occurrences.iter().enumerate() {
        let columns = occurrence.max == Some(1) || Some(at) == trigger;
        let side = if columns { &mut split.0 } else { &mut split.1 };
        side.push(occurrence);
    }
    split
}

/// The automatic table anchored on every copy of `anchor`, its columns read
/// from its parts ordered by position, then loop (the parts' order), then
/// element and component.
fn table(spec: &Spec, anchor: LoopId, parts: &[Part<'_>]) -> TableDef {
    let mine = || parts.iter().filter(move |part| part.holder == anchor);
    let mut positions: Vec<usize> = mine().map(|part| part.occurrence.pos).collect();
    positions.sort_unstable();
    positions.dedup();
    let name = spec.loop_name(anchor).to_string();
    let mut table = TableDef {
        reference: name.clone(),
        name,
        loops: spec.copies(anchor).collect(),
        segment: None,
        repeat: None,
        occurrence: None,
        columns: Vec::new(),
        parent: None,
        ancestors: Vec::new(),
        kind: TableKind::Automatic,
        phi: Vec::new(),
        classified_by: Vec::new(),
        phi_seed: None,
        places: Vec::new(),
    };
    for pos in positions {
        for part in mine().filter(|part| part.occurrence.pos == pos) {
            part.push_columns(spec, &mut table);
        }
    }
    table
}

/// The segment table of `occurrence`, which sits in `member` (its first
/// copy): one row per segment that takes it, in every copy of the loop.
fn segment_table(spec: &Spec, member: LoopId, occurrence: &OccurrenceDef) -> TableDef {
    let mut table = table(spec, member, &[]);
    table.name.push('_');
    table.name.push_str(&occurrence.name);
    table.reference.clone_from(&table.name);
    table.segment = Some(occurrence.segment.clone());
    table.occurrence = Some(occurrence.name.clone());
    let part = Part {
        holder: member,
        member,
        occurrence,
    };
    part.push_columns(spec, &mut table);
    table
}

impl Part<'_> {
    /// Adds to `table` a column per element the occurrence's segment
    /// defines, or per component of a composite one, in position order.
    fn push_columns(&self, spec: &Spec, table: &mut TableDef) {
        let Some(segment) = spec.segment(&self.occurrence.segment) else {
            return;
        };
        for (&element, def) in &segment.elements {
            if def.composite.is_empty() {
                self.push(table, def, element, None);
            }
            for (&component, def) in &def.composite {
                self.push(table, def, element, Some(component));
            }
        }
    }

    /// Adds the column that reads `def`, at `element` and `component`: of
    /// the occurrence in a loop table, of the anchor segment in a segment
    /// table, whose column names drop the occurrence.
    /// Each is masked, a date as a date and any other value as an id, until
    /// the party block says what it holds.
    fn push(
        &self,
        table: &mut TableDef,
        def: &ElementDef,
        element: usize,
        component: Option<usize>,
    ) {
        let occurrence = self.occurrence;
        let named = table.segment.is_none().then_some(occurrence.name.as_str());
        let source = ColumnSource::Element {
            loop_id: (self.member != self.holder).then_some(self.member),
            segment: occurrence.segment.clone(),
            conditions: Vec::new(),
            occurrence: named.map(str::to_string),
            pick: Pick::First,
            element,
            component,
        };
        let name = column_name(named, &occurrence.segment, element, component);
        table.columns.push((name, source));
        let phi = match def.kind {
            ElementType::Dt => Phi::Date,
            _ => Phi::Id,
        };
        table.phi.push(Some(phi));
        table.classified_by.push(ClassifiedBy::Nobody);
    }
}

/// `<occurrence>_<segment id in lowercase><element>`, then `_<component>`
/// for a component, each position in at least two digits; without the
/// occurrence and its `_` when `occurrence` is `None`.
fn column_name(
    occurrence: Option<&str>,
    segment: &[u8],
    element: usize,
    component: Option<usize>,
) -> String {
    let segment = String::from_utf8_lossy(segment);
    let prefix = occurrence.map_or(0, |name| name.len() + 1);
    let mut name = String::with_capacity(prefix + segment.len() + 6);
    if let Some(occurrence) = occurrence {
        name.push_str(occurrence);
        name.push('_');
    }
    name.extend(segment.chars().map(|c| c.to_ascii_lowercase()));
    // Writing into a `String` cannot fail.
    let _ = write!(name, "{element:02}");
    if let Some(component) = component {
        let _ = write!(name, "_{component:02}");
    }
    name
}
