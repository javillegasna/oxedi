//! The `parties` table: one row per segment an occurrence marked as a party
//! captures; and the `party_ids` table: one row per such segment that holds an
//! id, and one per ids segment of the block with an id kind as qualifier that
//! a loop instance a party opened captures (the open instances keep it).
//! What a row needs from the spec is planned once per projector, by loop
//! and occurrence, so a captured segment costs one `Option` test when neither
//! table is filled and one indexed lookup when one is, plus one compare with
//! the ids segment when `party_ids` is.

use std::collections::BTreeMap;

use crate::column::{Cell, ColumnData, Table};
use crate::engine::Instance;
use crate::mask::Mask;
use crate::segment::Segment;
use crate::spec::{
    BlockIds, BlockPlace, CodeName, OccurrenceDef, OccurrenceId, PARTY_BLOCK, PARTY_ID_COLUMNS,
    PartyColumn, Spec,
};
use crate::vocabulary::Phi;

use super::Projector;

/// The concepts of the party block a row reads, in the order of
/// [`Places`]: the entity code, the name, the first name, the id qualifier
/// and the id.
const CONCEPTS: [&str; 5] = ["entity_code", "name", "first_name", "id_qualifier", "id"];

/// Where an occurrence's segment holds each of [`CONCEPTS`], if it does.
type Places = [Option<BlockPlace>; 5];

/// The empty table named `name` with the party columns `columns`.
pub(super) fn party_table(name: &str, columns: &[PartyColumn]) -> Table {
    let column =
        |&column: &PartyColumn| (column.name().to_string(), ColumnData::new(column.kind()));
    Table::with_columns(name, columns.iter().map(column))
}

/// The plan of each occurrence marked as a party, and the tables they fill.
#[derive(Debug, Clone)]
pub(super) struct PartyPlans<'s> {
    /// The index of the `parties` table among the projector's tables, when
    /// it is filled.
    pub(super) parties: Option<usize>,
    /// The index of the `party_ids` table, when it is filled.
    pub(super) ids: Option<usize>,
    /// By loop id, then occurrence index: the plan of a marked occurrence.
    by_loop: Vec<Vec<Option<PartyPlan<'s>>>>,
    /// The names the party block gives the entity codes, by code.
    roles: Option<&'s BTreeMap<String, CodeName>>,
    /// The names the party block gives the id qualifiers, by qualifier.
    id_kinds: Option<&'s BTreeMap<String, CodeName>>,
    /// The party block's ids segment, when it has one and `party_ids` is filled.
    pub(super) ids_segment: Option<&'s BlockIds>,
}

/// The party whose segment opened a loop instance: the ids segments the
/// instance captures are its ids.
#[derive(Debug, Clone, Copy)]
pub(super) struct Opener<'s> {
    function: &'s str,
    /// The name the block gives the party's entity code, if it gives one.
    role: Option<&'s CodeName>,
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
    /// The plans of `spec`'s marked occurrences, filling the `parties` table
    /// at `parties` and the `party_ids` table at `ids`; none when neither is
    /// filled.
    pub(super) fn new(
        spec: &'s Spec,
        parties: Option<usize>,
        ids: Option<usize>,
    ) -> Option<PartyPlans<'s>> {
        parties.or(ids)?;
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
        Some(PartyPlans {
            parties,
            ids,
            by_loop,
            roles: block.map(|block| &block.roles),
            id_kinds: block.map(|block| &block.id_kinds),
            ids_segment: ids.and(block.and_then(|block| block.ids.as_ref())),
        })
    }

    /// The plans filling only the tables `kept` keeps, by index; none when
    /// it keeps neither.
    pub(super) fn kept(mut self, kept: impl Fn(usize) -> bool) -> Option<PartyPlans<'s>> {
        self.parties = self.parties.filter(|&table| kept(table));
        self.ids = self.ids.filter(|&table| kept(table));
        self.ids_segment = self.ids.and(self.ids_segment);
        self.parties.or(self.ids)?;
        Some(self)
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

/// Which of a party's values a mask hides.
#[derive(Debug, Clone, Copy)]
struct Hidden {
    /// The name and the first name.
    name: bool,
    /// The id.
    id: bool,
}

/// What a mask hides of a party whose entity code the block names `role`
/// and whose id qualifier it names `kind`: only a code the block names as
/// not the patient's is kept, so an unnamed one hides, and a hidden name
/// hides the id too, as a patient's id is patient data whatever its kind.
fn hidden(role: Option<&CodeName>, kind: Option<&CodeName>) -> Hidden {
    let kept = |code: Option<&CodeName>| code.is_some_and(|code| !code.patient);
    let name = !kept(role);
    Hidden {
        name,
        id: name || !kept(kind),
    }
}

/// `value` as a cell, replaced by its token as `phi` in `token` when `mask`
/// is set and `hide` holds; empty text is null either way.
fn shown<'a>(
    mask: Option<&Mask>,
    hide: bool,
    phi: Phi,
    value: &'a [u8],
    token: &'a mut [u8; 16],
) -> Cell<'a> {
    match mask.filter(|_| hide && !value.is_empty()) {
        Some(mask) => {
            *token = mask.text(phi, value);
            Cell::Binary(token)
        }
        None => text(value),
    }
}

/// Text as a cell, null when empty.
fn text(value: &[u8]) -> Cell<'_> {
    if value.is_empty() {
        Cell::Null
    } else {
        Cell::Binary(value)
    }
}

impl<'s> Projector<'s> {
    /// Appends the row of `segment` to the `parties` table, and its id's row
    /// to the `party_ids` table when it holds an id, for each table filled,
    /// when the occurrence `found` the segment took in `instance` is marked
    /// as a party; otherwise the row of an ids segment ([`Self::ids_captured`]).
    pub(super) fn party_captured(
        &mut self,
        instance: &Instance,
        segment: &Segment<'_>,
        found: Option<OccurrenceId>,
    ) {
        let Some(plans) = &self.parties else { return };
        match found.and_then(|found| plans.plan(instance, found)) {
            Some(plan) => self.party_row(plan, instance, segment),
            None => self.ids_captured(instance, segment).unwrap_or_default(),
        }
    }

    /// Appends the rows of `segment`, which `plan` reads in `instance`: the
    /// id's row repeats the party row's cells, so both show the id, or its
    /// token, alike. A party that opens `instance` is kept as its opener.
    /// The block places no concept on a composite element whole, so each is
    /// read as one value: the first component when the file writes more.
    /// Under a mask, the name, first name and id are tokens as [`hidden`]
    /// decides: the token a column flagged with the same kind gives the value.
    fn party_row(&mut self, plan: PartyPlan<'s>, instance: &Instance, segment: &Segment<'_>) {
        let Some(plans) = &self.parties else { return };
        let (spec, parties, ids) = (self.spec, plans.parties, plans.ids);
        let own = Some((instance.loop_id, instance.ordinal_in_stream));
        let of = if plan.opens { self.open.parent() } else { own };
        let [code, name, first_name, qualifier, id] = plan.places.map(|at| {
            at.and_then(|at| segment.leaf(at.element, at.component))
                .unwrap_or_default()
        });
        let role = named(plans.roles, code);
        let kind = named(plans.id_kinds, qualifier);
        if plan.opens && plans.ids_segment.is_some() {
            let opener = Opener {
                function: plan.function,
                role,
            };
            self.open.set_party(instance, segment.index, opener);
        }
        let (mask, hide) = (self.mask, hidden(role, kind));
        let [mut last, mut first, mut number] = [[0; 16]; 3];
        let cells = [
            text(spec.get(instance.loop_id).name.as_bytes()),
            ordinal(instance.ordinal_in_stream),
            text(plan.function.as_bytes()),
            of.map_or(Cell::Null, |(id, _)| text(spec.get(id).name.as_bytes())),
            of.map_or(Cell::Null, |(_, row)| ordinal(row)),
            text(code),
            text(role.map_or(&[][..], |role| role.name.as_bytes())),
            shown(mask, hide.name, Phi::Name, name, &mut last),
            shown(mask, hide.name, Phi::Name, first_name, &mut first),
            text(qualifier),
            text(kind.map_or(&[][..], |kind| kind.name.as_bytes())),
            shown(mask, hide.id, Phi::Id, id, &mut number),
        ];
        self.push_party_row(parties, &cells, segment.index);
        // The cells are in the order of `PartyColumn::ALL`, whose index is the
        // discriminant.
        let id_row = PARTY_ID_COLUMNS.map(|column| cells[column as usize]);
        self.push_party_row(ids.filter(|_| !id.is_empty()), &id_row, segment.index);
    }

    /// Appends the id `segment` holds to the `party_ids` table when the table
    /// is filled, the segment is the block's ids segment, a party opened
    /// `instance`, its qualifier is an id kind of the block and its value is
    /// not empty. The row is keyed as that party's; under a mask the id is a
    /// token as [`hidden`] decides from the party's role and this kind.
    fn ids_captured(&mut self, instance: &Instance, segment: &Segment<'_>) -> Option<()> {
        let plans = self.parties.as_ref()?;
        let ids = plans.ids_segment.filter(|ids| ids.segment == segment.id)?;
        let table = plans.ids?;
        let party = self.open.party(instance)?;
        let read = |at: BlockPlace| segment.leaf(at.element, at.component).unwrap_or_default();
        let (qualifier, id) = (read(ids.qualifier), read(ids.value));
        let kind = named(plans.id_kinds, qualifier).filter(|_| !id.is_empty())?;
        let (mut number, hide) = ([0; 16], hidden(party.role, Some(kind)).id);
        let cells = [
            text(self.spec.get(instance.loop_id).name.as_bytes()),
            ordinal(instance.ordinal_in_stream),
            text(party.function.as_bytes()),
            text(qualifier),
            text(kind.name.as_bytes()),
            shown(self.mask, hide, Phi::Id, id, &mut number),
        ];
        self.push_party_row(Some(table), &cells, segment.index);
        Some(())
    }

    /// Appends `cells` to table `table` when it is filled; a row the table
    /// refuses is reported as dropped at segment `segment`, 0-based.
    fn push_party_row(&mut self, table: Option<usize>, cells: &[Cell<'_>], segment: usize) {
        let Some(table) = table else { return };
        if let Err(error) = self.tables[table].table.push_row(cells) {
            self.report_row_dropped(error, segment);
        }
    }
}
