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
use super::fill::leaf_text;

/// The concept of the party block that holds the entity code.
const ENTITY_CODE: &str = "entity_code";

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
}

#[derive(Debug, Clone, Copy)]
struct PartyPlan<'s> {
    function: &'s str,
    /// Where the occurrence's segment holds the entity code, if it does.
    entity_code: Option<BlockPlace>,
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
                        entity_code: (block.and_then(|block| block.form(&occurrence.segment)))
                            .and_then(|form| form.place(ENTITY_CODE)),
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
    pub(super) fn party_captured(
        &mut self,
        instance: &Instance,
        segment: &Segment<'_>,
        found: Option<OccurrenceId>,
        joined: &mut Vec<u8>,
    ) {
        let Some(plans) = &self.parties else { return };
        let Some(plan) = found.and_then(|found| plans.plan(instance, found)) else {
            return;
        };
        let (spec, table, roles) = (self.spec, plans.table, plans.roles);
        let own = Some((instance.loop_id, instance.ordinal_in_stream));
        let of = if plan.opens { self.open.parent() } else { own };
        let code = plan.entity_code.map_or(&[][..], |at| {
            leaf_text(segment, at.element, at.component, self.separator, joined)
        });
        let role = (std::str::from_utf8(code).ok())
            .and_then(|code| roles?.get(code))
            .map_or(&[][..], |role| role.name.as_bytes());
        let cells = [
            text(spec.get(instance.loop_id).name.as_bytes()),
            ordinal(instance.ordinal_in_stream),
            text(plan.function.as_bytes()),
            of.map_or(Cell::Null, |(id, _)| text(spec.get(id).name.as_bytes())),
            of.map_or(Cell::Null, |(_, row)| ordinal(row)),
            text(code),
            text(role),
        ];
        if let Err(error) = self.tables[table].table.push_row(&cells) {
            self.report_row_dropped(error, segment.index);
        }
    }
}
