//! The `parties` table: one row per segment an occurrence marked as a party
//! captures. What a row needs from the spec is planned once per projector, by
//! loop and occurrence, so a captured segment costs one `Option` test when
//! the table is not filled and one indexed lookup when it is.

use std::collections::BTreeMap;

use crate::column::{Cell, ColumnData, Table};
use crate::engine::Instance;
use crate::segment::Segment;
use crate::spec::{
    BlockPlace, CodeName, OccurrenceDef, OccurrenceId, PARTY_BLOCK, PartyColumn, Spec,
};

use super::Projector;

/// The concepts of the party block a row reads, in the order of
/// [`Places`]: the entity code, the name, the first name, the id qualifier
/// and the id.
const CONCEPTS: [&str; 5] = ["entity_code", "name", "first_name", "id_qualifier", "id"];

/// Where an occurrence's segment holds each of [`CONCEPTS`], if it does.
type Places = [Option<BlockPlace>; 5];

/// The empty `parties` table named `name`.
pub(super) fn parties_table(name: &str) -> Table {
    let column = |column: PartyColumn| (column.name().to_string(), ColumnData::new(column.kind()));
    Table::with_columns(name, PartyColumn::ALL.map(column))
}

/// The plan of each occurrence marked as a party, and the table they fill.
#[derive(Debug, Clone)]
pub(super) struct PartyPlans<'s> {
    /// The index of the `parties` table among the projector's tables.
    pub(super) table: usize,
    /// By loop id, then occurrence index: the plan of a marked occurrence.
    by_loop: Vec<Vec<Option<PartyPlan<'s>>>>,
    /// The names the party block gives the entity codes, by code.
    roles: Option<&'s BTreeMap<String, CodeName>>,
    /// The names the party block gives the id qualifiers, by qualifier.
    id_kinds: Option<&'s BTreeMap<String, CodeName>>,
}

#[derive(Debug, Clone, Copy)]
struct PartyPlan<'s> {
    function: &'s str,
    /// Where the occurrence's segment holds each of [`CONCEPTS`].
    places: Places,
    /// Whether the occurrence is the one its loop opens on, so the party
    /// belongs to the instance above.
    opens: bool,
}

impl<'s> PartyPlans<'s> {
    /// The plans of `spec`'s marked occurrences, filling table `table`.
    pub(super) fn new(spec: &'s Spec, table: usize) -> PartyPlans<'s> {
        let block = spec.block(PARTY_BLOCK);
        let by_loop = (spec.loops().iter())
            .map(|def| {
                let opens_on = def.trigger_occurrence();
                let plan = |(index, occurrence): (usize, &'s OccurrenceDef)| {
                    (occurrence.block.as_deref() == Some(PARTY_BLOCK)).then(|| PartyPlan {
                        function: &occurrence.name,
                        places: (block.and_then(|block| block.form(&occurrence.segment)))
                            .map_or([None; 5], |form| CONCEPTS.map(|name| form.place(name))),
                        opens: opens_on == Some(index),
                    })
                };
                def.occurrences.iter().enumerate().map(plan).collect()
            })
            .collect();
        PartyPlans {
            table,
            by_loop,
            roles: block.map(|block| &block.roles),
            id_kinds: block.map(|block| &block.id_kinds),
        }
    }

    fn plan(&self, instance: &Instance, found: OccurrenceId) -> Option<PartyPlan<'s>> {
        let plans = self.by_loop.get(instance.loop_id.index())?;
        plans.get(found.index()).copied().flatten()
    }
}

/// An ordinal as a cell; it counts instances held in memory, so it never
/// passes `i64::MAX`.
fn ordinal(ordinal: usize) -> Cell<'static> {
    i64::try_from(ordinal).map_or(Cell::Null, Cell::Int64)
}

/// The name `names` gives `code`, if it gives one.
fn named<'s>(names: Option<&'s BTreeMap<String, CodeName>>, code: &[u8]) -> Option<&'s CodeName> {
    names?.get(std::str::from_utf8(code).ok()?)
}

/// Text as a cell, null when empty.
fn text(value: &[u8]) -> Cell<'_> {
    if value.is_empty() {
        Cell::Null
    } else {
        Cell::Binary(value)
    }
}

impl Projector<'_> {
    /// Appends the row of `segment` to the `parties` table when the table is
    /// filled and the occurrence `found` the segment took in `instance` is
    /// marked as a party; a row the table refuses is reported as dropped.
    /// The block places no concept on a composite element whole, so each is
    /// read as one value: the first component when the file writes more.
    pub(super) fn party_captured(
        &mut self,
        instance: &Instance,
        segment: &Segment<'_>,
        found: Option<OccurrenceId>,
    ) {
        let Some(plans) = &self.parties else { return };
        let Some(plan) = found.and_then(|found| plans.plan(instance, found)) else {
            return;
        };
        let (spec, table) = (self.spec, plans.table);
        let own = Some((instance.loop_id, instance.ordinal_in_stream));
        let of = if plan.opens { self.open.parent() } else { own };
        let [code, name, first_name, qualifier, id] = plan.places.map(|at| {
            at.and_then(|at| segment.leaf(at.element, at.component))
                .unwrap_or_default()
        });
        let role = named(plans.roles, code);
        let kind = named(plans.id_kinds, qualifier);
        let cells = [
            text(spec.get(instance.loop_id).name.as_bytes()),
            ordinal(instance.ordinal_in_stream),
            text(plan.function.as_bytes()),
            of.map_or(Cell::Null, |(id, _)| text(spec.get(id).name.as_bytes())),
            of.map_or(Cell::Null, |(_, row)| ordinal(row)),
            text(code),
            text(role.map_or(&[][..], |role| role.name.as_bytes())),
            text(name),
            text(first_name),
            text(qualifier),
            text(kind.map_or(&[][..], |kind| kind.name.as_bytes())),
            text(id),
        ];
        if let Err(error) = self.tables[table].table.push_row(&cells) {
            self.report_row_dropped(error, segment.index);
        }
    }
}
