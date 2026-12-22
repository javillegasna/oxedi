//! How the declared columns of a spec read each place a datum can sit at,
//! worked out once for a mask.

use std::collections::{HashMap, HashSet};

use super::{
    ClassifiedBy, ColumnSource, LoopId, LoopRead, OccurrencePlace, Reading, Spec, TableDef,
};
use crate::vocabulary::Phi;

/// A place: segment id, 1-based element and 1-based component, if any.
pub(crate) type Place<'s> = (&'s [u8], usize, Option<usize>);

/// An occurrence of a segment id: its loop, and its index among the loop's
/// occurrences, or `None` in a loop that holds the id without declaring one.
type Unit = (LoopId, Option<usize>);

/// How the columns of a spec read one place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PlaceRead {
    /// Columns written `clear` read it in every occurrence of its segment
    /// id, and none reads it with a kind.
    Clear,
    /// Columns written `clear` read it in some occurrences only, or by
    /// component; none with a kind.
    Partial,
    /// A column reads it with this kind, the first in table order.
    Kind(Phi),
}

impl PlaceRead {
    /// Two readings of one place: a kind wins, then a clear reading.
    fn and(self, other: PlaceRead) -> PlaceRead {
        match (self, other) {
            (PlaceRead::Kind(_), _) | (PlaceRead::Clear, PlaceRead::Clear | PlaceRead::Partial) => {
                self
            }
            (PlaceRead::Clear | PlaceRead::Partial, _) => other,
        }
    }
}

/// How the declared tables and the envelope controls of a spec read each
/// place, matched by segment id whatever loop holds the segment.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DatumPlaces<'s> {
    reads: HashMap<Place<'s>, PlaceRead>,
}

impl<'s> DatumPlaces<'s> {
    /// One pass over the columns of the declared tables, then the envelope
    /// controls, which are clear only in a spec that writes some column
    /// `clear`: a spec that writes none says nothing is.
    pub(crate) fn new(spec: &'s Spec) -> Self {
        let mut places = Self {
            reads: HashMap::new(),
        };
        let mut covered: HashMap<Place<'s>, HashSet<Unit>> = HashMap::new();
        for (index, table) in spec.tables().iter().enumerate() {
            for column in 0..table.columns.len() {
                let Some(read) = spec.column_read(table, column) else {
                    continue;
                };
                let units = spec.covered(index, column);
                for place in spec.positions(table, column) {
                    places.add(place, read);
                    covered.entry(place).or_default().extend(&units);
                }
            }
        }
        let writes_clear = places.demote(spec, &covered);
        let controls = writes_clear.then(|| spec.control_elements());
        for (id, element) in controls.into_iter().flatten() {
            places.add((id, element, None), PlaceRead::Clear);
        }
        places
    }

    /// Leaves clear only a place whose every occurrence, in every loop, a
    /// clear reading covers; the others are read in part. Whether any place
    /// was read clear at all.
    fn demote(&mut self, spec: &Spec, covered: &HashMap<Place<'s>, HashSet<Unit>>) -> bool {
        let mut writes_clear = false;
        for (place, read) in &mut self.reads {
            let covers = |unit: &Unit| covered.get(place).is_some_and(|all| all.contains(unit));
            writes_clear |= !matches!(read, PlaceRead::Kind(_));
            if *read == PlaceRead::Clear && !spec.units(place.0).iter().all(covers) {
                *read = PlaceRead::Partial;
            }
        }
        writes_clear
    }

    /// Records `read` at `place`; a component read in part or clear leaves
    /// its whole element read in part, and a kind reaches the whole element.
    fn add(&mut self, (id, element, component): Place<'s>, read: PlaceRead) {
        if component.is_some() {
            let whole = match read {
                PlaceRead::Kind(_) => read,
                PlaceRead::Clear | PlaceRead::Partial => PlaceRead::Partial,
            };
            self.merge((id, element, None), whole);
        }
        self.merge((id, element, component), read);
    }

    /// Reads `place` as `kind` from now on, so a datum there is masked
    /// whatever the columns that read it clear say; its whole element too
    /// when it is a component.
    pub(crate) fn hide(&mut self, place: Place<'s>, kind: Phi) {
        self.add(place, PlaceRead::Kind(kind));
    }

    fn merge(&mut self, place: Place<'s>, read: PlaceRead) {
        let entry = self.reads.entry(place).or_insert(read);
        *entry = entry.and(read);
    }

    /// How `place` is read, joined with how its whole element is read when
    /// it is a component; `None` when no column reads either.
    pub(crate) fn read(&self, place: Place<'_>) -> Option<PlaceRead> {
        let (id, element, component) = place;
        let whole = component.and_then(|_| self.reads.get(&(id, element, None)));
        let own = self.reads.get(&place);
        own.into_iter().chain(whole).copied().reduce(PlaceRead::and)
    }
}

impl Spec {
    /// How column `column` of `table` reads its places: the kind or `clear`
    /// the package wrote, and `None` otherwise: what a block says of a
    /// column opens no place and changes no datum.
    fn column_read(&self, table: &TableDef, column: usize) -> Option<PlaceRead> {
        match (table.classified_by(column), table.phi(column)) {
            (ClassifiedBy::Package, Some(kind)) => Some(PlaceRead::Kind(kind)),
            (ClassifiedBy::Package, None) => Some(PlaceRead::Clear),
            (ClassifiedBy::Block | ClassifiedBy::Structure | ClassifiedBy::Nobody, _) => None,
        }
    }

    /// The occurrences column `column` of table `table` reads whole: in each
    /// loop it reads, the occurrence it takes, unless a condition narrows it
    /// to fewer segments, or every occurrence of its id when it takes none
    /// and has no condition.
    fn covered(&self, table: usize, column: usize) -> Vec<Unit> {
        let (Some(def), Some(place)) = (self.tables.get(table), self.places(table).get(column))
        else {
            return Vec::new();
        };
        let (id, conditions) = match def.columns.get(column).map(|(_, source)| source) {
            Some(ColumnSource::Element {
                segment,
                conditions,
                ..
            }) => (segment.as_slice(), conditions.as_slice()),
            Some(ColumnSource::GroupElement { .. }) => {
                (def.segment.as_deref().unwrap_or_default(), &[][..])
            }
            Some(ColumnSource::SegmentIndex { .. }) | None => return Vec::new(),
        };
        let reads = match &place.reading {
            Reading::Watch { reads, .. } => reads.as_slice(),
            Reading::Anchor if conditions.is_empty() => {
                return def
                    .loops
                    .iter()
                    .flat_map(|&at| self.units_in(at, id))
                    .collect();
            }
            Reading::Anchor => return Vec::new(),
        };
        reads
            .iter()
            .flat_map(|read| self.read_covers(read, id, conditions))
            .collect()
    }

    /// The occurrences `read` covers whole: its occurrence when the column has
    /// no condition or only that occurrence's one code, every occurrence of
    /// the id in its loop when it takes none and has no condition.
    fn read_covers(
        &self,
        read: &LoopRead,
        id: &[u8],
        conditions: &[(usize, Vec<u8>)],
    ) -> Vec<Unit> {
        let (OccurrencePlace::Named(at) | OccurrencePlace::Chosen(at)) = read.place else {
            return match conditions.is_empty() {
                true => self.units_in(read.loop_id, id),
                false => Vec::new(),
            };
        };
        let def = self.get(read.loop_id).occurrences.get(at.index());
        let own_code = def
            .and_then(|occurrence| occurrence.qualifier.as_ref())
            .is_some_and(|qualifier| {
                qualifier.codes.len() == 1
                    && conditions
                        .iter()
                        .all(|(element, _)| *element == qualifier.element)
            });
        let whole = def.is_some() && (conditions.is_empty() || own_code);
        whole
            .then_some((read.loop_id, Some(at.index())))
            .into_iter()
            .collect()
    }

    /// Every occurrence of segment id `id` in the spec.
    fn units(&self, id: &[u8]) -> Vec<Unit> {
        (0..self.loops.len())
            .flat_map(|at| self.units_in(LoopId(at), id))
            .collect()
    }

    /// The occurrences of `id` loop `at` declares, and the loop itself when it
    /// holds the id (also as its end) and a segment of it can match none of
    /// them: none is declared, or each takes a qualifier.
    fn units_in(&self, at: LoopId, id: &[u8]) -> Vec<Unit> {
        let def = self.get(at);
        let mut unmatched = true;
        let mut units: Vec<Unit> = (def.occurrences.iter().enumerate())
            .filter(|(_, occurrence)| occurrence.segment == id)
            .inspect(|(_, occurrence)| unmatched &= occurrence.qualifier.is_some())
            .map(|(index, _)| (at, Some(index)))
            .collect();
        let holds = def.trigger.segment == id || def.end.as_deref() == Some(id);
        if unmatched && (holds || !units.is_empty() || def.segments.iter().any(|held| held == id)) {
            units.push((at, None));
        }
        units
    }
}
