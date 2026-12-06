//! The automatic tables a spec derives the first time every table is asked
//! for: one per loop that repeats, with the loops that appear at most once
//! inside it flattened into its columns.

use std::fmt::Write as _;

use super::compile::link_automatic;
use super::places::place_columns;
use crate::spec::{
    AutomaticTablesError, ColumnSource, ElementDef, LoopDef, LoopId, OccurrenceDef, Spec, TableDef,
    TableKind,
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
/// automatic tables above it, with the places of their columns;
/// `spec.tables()` holds the tables before them.
pub(super) fn automatic_tables(spec: &Spec) -> Result<Vec<TableDef>, AutomaticTablesError> {
    let holders = holders(spec);
    // The copies of a name share its occurrences, so each name gives its
    // parts once, through its first copy.
    let mut parts = Vec::new();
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
        parts.extend(column_parts(def).map(part));
    }
    // Spec order is name order, so the tables come in name order.
    let mut tables: Vec<TableDef> = (0..holders.len())
        .map(LoopId)
        .filter(|&id| holders[id.index()] == Some(id))
        .map(|anchor| table(spec, anchor, &parts))
        .collect();
    link_automatic(spec, &mut tables, spec.tables().len())?;
    let places = place_columns(spec, &tables);
    for (table, places) in tables.iter_mut().zip(places) {
        table.places = places;
    }
    Ok(tables)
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

/// The occurrences of `def` that give columns: those that appear at most
/// once, and the one its trigger opens on.
fn column_parts(def: &LoopDef) -> impl Iterator<Item = &OccurrenceDef> {
    let trigger = def.trigger_occurrence();
    (def.occurrences.iter().enumerate())
        .filter(move |&(at, occurrence)| occurrence.max == Some(1) || Some(at) == trigger)
        .map(|(_, occurrence)| occurrence)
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
        columns: Vec::new(),
        parent: None,
        ancestors: Vec::new(),
        kind: TableKind::Automatic,
        phi: Vec::new(),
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

    /// Adds the column that reads `def`, at `element` and `component`.
    /// Nothing classifies an automatic column yet, so each is masked: a date
    /// as a date, any other value as an id.
    fn push(
        &self,
        table: &mut TableDef,
        def: &ElementDef,
        element: usize,
        component: Option<usize>,
    ) {
        let occurrence = self.occurrence;
        let source = ColumnSource::Element {
            loop_id: (self.member != self.holder).then_some(self.member),
            segment: occurrence.segment.clone(),
            conditions: Vec::new(),
            occurrence: Some(occurrence.name.clone()),
            pick: Pick::First,
            element,
            component,
        };
        let name = column_name(occurrence, element, component);
        table.columns.push((name, source));
        let phi = match def.kind {
            ElementType::Dt => Phi::Date,
            _ => Phi::Id,
        };
        table.phi.push(Some(phi));
    }
}

/// `<occurrence>_<segment id in lowercase><element>`, then `_<component>`
/// for a component, each position in at least two digits.
fn column_name(occurrence: &OccurrenceDef, element: usize, component: Option<usize>) -> String {
    let segment = String::from_utf8_lossy(&occurrence.segment);
    let mut name = String::with_capacity(occurrence.name.len() + segment.len() + 6);
    name.push_str(&occurrence.name);
    name.push('_');
    name.extend(segment.chars().map(|c| c.to_ascii_lowercase()));
    // Writing into a `String` cannot fail.
    let _ = write!(name, "{element:02}");
    if let Some(component) = component {
        let _ = write!(name, "_{component:02}");
    }
    name
}
