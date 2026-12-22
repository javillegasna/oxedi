//! What the party block says of a column that reads a position of a party:
//! clear, masked as a name or an id, or nothing. It is decided for each
//! occurrence the column reads, from the entity codes the matching of that
//! occurrence guarantees, and folded over them.

use crate::spec::{
    BlockPlace, ClassifiedBy, ColumnSource, LoopId, OccurrenceDef, OccurrencePlace, PARTY_BLOCK,
    Reading, Spec, TableDef,
};
use crate::vocabulary::{Phi, Pick};

/// What the block says of a column it covers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Exposure {
    /// Every occurrence the column reads holds a code, or the name of a party
    /// whose role the block names as not the patient.
    Clear,
    /// Masked as `kind`: a name of a party that may be a patient, or any
    /// party's id, as the file, not the spec, writes which kind of id it is.
    Masked { kind: Phi },
}

impl Exposure {
    /// What the block says of a value it would mask as `kind`, `patient`
    /// when the party may be one: the name of one that is not is clear.
    fn of(kind: Phi, patient: bool) -> Exposure {
        match (kind, patient) {
            (Phi::Name, false) => Exposure::Clear,
            (kind, _) => Exposure::Masked { kind },
        }
    }

    /// Masked beats clear; of two masked, the first's kind is kept.
    fn and(self, other: Exposure) -> Exposure {
        match self {
            Exposure::Clear => other,
            masked @ Exposure::Masked { .. } => masked,
        }
    }
}

/// One occurrence a column reads, in its loop, and whether the column takes
/// only the first segment that takes it in an instance.
struct Read<'s> {
    loop_id: LoopId,
    occurrence: &'s OccurrenceDef,
    first: bool,
}

/// One place the codes a segment that takes an occurrence holds can be
/// fixed, given the column's conditions; `None` when it fixes none there.
type Source = fn(&Read<'_>, &Spec, BlockPlace, &[(usize, Vec<u8>)]) -> Option<Vec<String>>;

/// The places that fix the codes, first match wins. A code list of the
/// occurrence alone is not one: matching does not check it.
const SOURCES: [Source; 3] = [condition, qualifier, opener];

/// The concepts of the party block a column takes a state from, and what
/// each is masked as when the party may be a patient; a code never is.
const CONCEPTS: [(&str, Option<Phi>); 5] = [
    ("entity_code", None),
    ("id_qualifier", None),
    ("name", Some(Phi::Name)),
    ("first_name", Some(Phi::Name)),
    ("id", Some(Phi::Id)),
];

/// A code as text; one that is not UTF-8 names nothing the block names.
fn text(code: &[u8]) -> String {
    String::from_utf8_lossy(code).into_owned()
}

/// The column's condition on the element at `place`.
fn condition(
    _: &Read<'_>,
    _: &Spec,
    place: BlockPlace,
    conditions: &[(usize, Vec<u8>)],
) -> Option<Vec<String>> {
    let whole = place.component.is_none();
    let (_, code) = (conditions.iter()).find(|(element, _)| whole && *element == place.element)?;
    Some(vec![text(code)])
}

/// The occurrence's qualifier, when it sits at `place`.
fn qualifier(
    read: &Read<'_>,
    _: &Spec,
    place: BlockPlace,
    _: &[(usize, Vec<u8>)],
) -> Option<Vec<String>> {
    let qualifier = read.occurrence.qualifier.as_ref()?;
    let at = (qualifier.element, qualifier.component) == (place.element, place.component);
    at.then(|| qualifier.codes.clone())
}

/// The trigger's codes at `place`, when the occurrence is its loop's trigger,
/// no other segment takes it (the loop has no child, so it never opens without
/// its trigger, or holds no segment of its id after it) and the column reads the first.
fn opener(
    read: &Read<'_>,
    spec: &Spec,
    place: BlockPlace,
    _: &[(usize, Vec<u8>)],
) -> Option<Vec<String>> {
    let def = spec.get(read.loop_id);
    let taken = read.first && read.opens(spec) && only_on_trigger(spec, read.loop_id);
    let codes =
        (taken && place.component.is_none()).then(|| def.trigger.codes_at(place.element))??;
    Some(codes.into_iter().map(text).collect())
}

/// Whether a segment of loop `id`'s trigger id is taken in an instance only
/// as its trigger: the loop has no child (it never opens without its
/// trigger), or it holds no segment of that id after it.
fn only_on_trigger(spec: &Spec, id: LoopId) -> bool {
    let def = spec.get(id);
    spec.children(Some(id)).is_empty() || !def.accepts(&def.trigger.segment)
}

impl Read<'_> {
    /// Whether the occurrence is the one its loop's trigger opens on.
    fn opens(&self, spec: &Spec) -> bool {
        let entry = spec.get(self.loop_id).trigger_entry();
        entry.map(|entry| &entry.name) == Some(&self.occurrence.name)
    }

    /// The codes a segment that takes the occurrence holds at `place` when
    /// the column reads it with `conditions`, from the first of [`SOURCES`]
    /// that fixes them.
    fn admitted(
        &self,
        spec: &Spec,
        place: BlockPlace,
        conditions: &[(usize, Vec<u8>)],
    ) -> Option<Vec<String>> {
        (SOURCES.iter()).find_map(|source| source(self, spec, place, conditions))
    }

    /// What the block says of the value at `at` of the occurrence, read with
    /// `conditions`; `None` when the occurrence is no party, the block has no
    /// form for its segment or the form names no concept at `at`.
    fn exposure(
        &self,
        spec: &Spec,
        at: BlockPlace,
        conditions: &[(usize, Vec<u8>)],
    ) -> Option<Exposure> {
        let occurrence = self.occurrence;
        let party = (occurrence.block.as_deref()).filter(|&name| name == PARTY_BLOCK);
        let block = spec.block(party?)?;
        let form = block.form(&occurrence.segment)?;
        let held = form.concepts.iter().find(|held| held.place == at)?;
        let (_, kind) = (CONCEPTS.iter()).find(|(name, _)| *name == held.name)?;
        let Some(kind) = *kind else {
            return Some(Exposure::Clear);
        };
        let place = form.place("entity_code");
        let roles = place.and_then(|place| self.admitted(spec, place, conditions));
        Some(Exposure::of(kind, block.name_hidden_over(roles.as_deref())))
    }
}

/// The occurrences column `column` of `table` reads, with their loops; `None`
/// when one of its reads takes no one occurrence.
fn read_occurrences<'s>(spec: &'s Spec, table: &TableDef, column: usize) -> Option<Vec<Read<'s>>> {
    let pick = |source: &ColumnSource| matches!(source, ColumnSource::Element { pick, .. } if *pick == Pick::First);
    let first = table
        .columns
        .get(column)
        .is_some_and(|(_, source)| pick(source));
    let in_loop = |loop_id: LoopId, at: Option<usize>, name: Option<&str>, first| {
        let occurrences = &spec.get(loop_id).occurrences;
        let found = match (at, name) {
            (Some(at), _) => occurrences.get(at),
            (None, name) => (occurrences.iter()).find(|held| Some(held.name.as_str()) == name),
        };
        found.map(|occurrence| Read {
            loop_id,
            occurrence,
            first,
        })
    };
    match &table.places.get(column)?.reading {
        // A segment table takes every segment of its occurrence.
        Reading::Anchor => (table.loops.iter())
            .map(|&id| in_loop(id, None, Some(table.occurrence.as_deref()?), false))
            .collect(),
        Reading::Watch { reads, .. } => (reads.iter())
            .map(|read| match read.place {
                OccurrencePlace::Named(at) | OccurrencePlace::Chosen(at) => {
                    in_loop(read.loop_id, Some(at.index()), None, first)
                }
                OccurrencePlace::Unplaced(_) => None,
            })
            .collect(),
    }
}

/// What the block says of column `column` of `table`, from its place: the
/// fold of what it says of each occurrence the column reads; `None` when the
/// column reads no element, no occurrence, or one the block says nothing of.
fn exposure(spec: &Spec, table: &TableDef, column: usize) -> Option<Exposure> {
    let Some((
        _,
        ColumnSource::Element {
            conditions,
            element,
            component,
            ..
        },
    )) = table.columns.get(column)
    else {
        return None;
    };
    let at = BlockPlace {
        element: *element,
        component: *component,
    };
    let reads = read_occurrences(spec, table, column)?;
    let mut said = (reads.iter()).map(|read| read.exposure(spec, at, conditions));
    let first = said.next()??;
    said.try_fold(first, |folded, next| Some(folded.and(next?)))
}

/// What the block says of each column of `table`, in column order.
pub(super) fn exposures(spec: &Spec, table: &TableDef) -> Vec<Option<Exposure>> {
    (0..table.columns.len())
        .map(|column| exposure(spec, table, column))
        .collect()
}

/// Gives each column of `table` that no one classified what the block says
/// of it, from `exposures` in column order; a column the block says nothing
/// of keeps its state.
pub(super) fn take_exposures(table: &mut TableDef, exposures: Vec<Option<Exposure>>) {
    let states = (table.phi.iter_mut()).zip(table.classified_by.iter_mut());
    for ((phi, by), exposure) in states.zip(exposures) {
        let (ClassifiedBy::Nobody, Some(exposure)) = (*by, exposure) else {
            continue;
        };
        *by = ClassifiedBy::Block;
        *phi = match exposure {
            Exposure::Clear => None,
            Exposure::Masked { kind } => Some(kind),
        };
    }
}
