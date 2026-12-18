//! Masking of the columns the spec flags as patient data, in the rows the
//! projector appends and in the datums of the diagnostics it hands out.
//!
//! A row is masked just before it is appended, so every column has its final
//! value whatever order the segments came in. Text of a `name` or `id` column
//! becomes its keyed token; an empty text stays empty and a null stays null.
//! A `date` column follows the mask's date mode: the year keeps January 1 of
//! the same year, a shift adds the days the row's seed gives, and keep leaves
//! it. The seed is the unmasked value of the table's seed column, or, for a
//! table that declares none, of the nearest table above it that declares one
//! (its row is still open, so still unmasked). A row with no seed value, or
//! whose shift would leave the date range, gets the year instead.
//!
//! A diagnostic's datum is masked when the position it names (segment id,
//! element, component) is one a flagged column can read: a `name` or `id`
//! datum becomes its token, a `date` datum that is a valid date becomes the
//! masked date written `CCYYMMDD` (the year, as no row is at hand to seed a
//! shift), and one that is not becomes its token. An element read whole
//! covers its components, and a diagnostic about a whole element covers the
//! components read from it. Positions are matched by segment id alone, so the
//! same element of a segment in another loop, or with another qualifier, is
//! masked too. The segment id is the one the rule names, or the segment being
//! fed when the diagnostic is about it; a balancing diagnostic names an earlier
//! segment, but its datum is an `R` amount, which no flagged column reads.
//! Findings another validator raised about a document are matched the same
//! way, by the segment their index names in it. The message of such a finding
//! may quote values of that segment whatever element it names, or none, so
//! the original datum, when the datum was masked, and each value the segment
//! holds at a flagged position are replaced by their masked forms where the
//! message quotes them; the module notes of `quote.rs` say where.
//!
//! A spec whose flagged columns read no position (a spec with no tables, or
//! none flagged) says nothing about where patient data sits, so the mask fails
//! closed: every non-empty datum becomes its keyed token, and an external
//! finding has every value of its segment replaced where its message quotes
//! it.

use crate::diagnostic::{Diagnostic, Rule};
use crate::document::Document;
use crate::element::Element;
use crate::mask::Mask;
use crate::segment::Segment;
use crate::spec::{Spec, TableDef};
use crate::value::parse_dt;
use crate::value::{civil_from_days, year_start};
use crate::vocabulary::{DateMode, Phi};

use super::Projector;
use super::quote::unquoted;
use super::row::{Row, Slot};

/// The positions flagged columns read, and the mask that rewrites the datums
/// found there.
#[derive(Debug, Clone)]
pub(super) struct DatumMask<'s> {
    mask: &'s Mask,
    coverage: Coverage<'s>,
}

/// Which datums the mask rewrites.
#[derive(Debug, Clone)]
enum Coverage<'s> {
    /// Those at the positions flagged columns read; never empty.
    Flagged(Vec<Flagged<'s>>),
    /// Every datum, as the spec flags no position to go by.
    Every,
}

/// One position a flagged column reads: the segment id, the 1-based element,
/// the 1-based component when the column reads one, and the kind of value.
#[derive(Debug, Clone, Copy)]
struct Flagged<'s> {
    id: &'s [u8],
    element: usize,
    component: Option<usize>,
    kind: Phi,
}

impl Flagged<'_> {
    /// Whether a datum at `element` and `component` of segment `id` sits here;
    /// a side that names no component matches any.
    fn covers(&self, id: &[u8], element: usize, component: Option<usize>) -> bool {
        self.id == id
            && self.element == element
            && (self.component.is_none() || component.is_none() || self.component == component)
    }

    /// The values `segment` holds here; a position read whole gives every
    /// component of a composite.
    fn read<'a>(&self, segment: &'a Segment<'_>) -> Vec<&'a [u8]> {
        match (self.component, segment.element(self.element)) {
            (Some(component), _) => segment
                .leaf(self.element, Some(component))
                .into_iter()
                .collect(),
            (None, Some(element)) => leaves(element),
            (None, None) => Vec::new(),
        }
    }
}

impl<'s> DatumMask<'s> {
    /// The positions every flagged column of `spec` reads, as the spec
    /// resolves them, or every datum when there is none.
    pub(super) fn new(spec: &'s Spec, mask: &'s Mask) -> Self {
        let mut positions = Vec::new();
        for table in spec.tables() {
            for index in 0..table.columns.len() {
                let Some(kind) = table.phi(index) else {
                    continue;
                };
                for (id, element, component) in spec.positions(table, index) {
                    positions.push(Flagged {
                        id,
                        element,
                        component,
                        kind,
                    });
                }
            }
        }
        let coverage = if positions.is_empty() {
            Coverage::Every
        } else {
            Coverage::Flagged(positions)
        };
        Self { mask, coverage }
    }

    /// Masks the datum of each diagnostic about a flagged position; `current`
    /// is the segment being fed, if any. An external finding about `current`
    /// also has its message rewritten: the original datum, when it was
    /// masked, and the value of every flagged position of `current` are replaced
    /// by their masked forms.
    pub(super) fn apply(&self, diagnostics: &mut [Diagnostic], current: Option<&Segment<'_>>) {
        for diagnostic in diagnostics {
            let mut quoted = Vec::new();
            let about = current.filter(|segment| diagnostic.segment == Some(segment.index));
            if let Some(masked) = self.masked_datum(diagnostic, about) {
                let original = std::mem::replace(&mut diagnostic.datum, masked.clone());
                quoted.push((original, masked));
            }
            if let Rule::External { message, .. } = &mut diagnostic.rule {
                if let Some(segment) = about {
                    quoted.extend(self.values(segment));
                }
                if !quoted.is_empty() {
                    *message = unquoted(message, &quoted);
                }
            }
        }
    }

    /// The masked form of the datum of `diagnostic` when the position it names
    /// is flagged, or under [`Coverage::Every`] at all, or `None` when the
    /// datum stays as written.
    fn masked_datum(
        &self,
        diagnostic: &Diagnostic,
        about: Option<&Segment<'_>>,
    ) -> Option<Vec<u8>> {
        if diagnostic.datum.is_empty() {
            return None;
        }
        let positions = match &self.coverage {
            Coverage::Flagged(positions) => positions,
            Coverage::Every => return Some(self.token(&diagnostic.datum)),
        };
        let element = diagnostic.element?;
        let id = Self::segment_id(diagnostic, about)?;
        let flagged = positions
            .iter()
            .find(|flagged| flagged.covers(id, element, diagnostic.component))?;
        self.datum(flagged.kind, &diagnostic.datum)
    }

    /// The id of the segment `diagnostic` is about: the one its rule names, or
    /// else `about`, the segment being fed when the diagnostic points at it.
    fn segment_id<'a>(
        diagnostic: &'a Diagnostic,
        about: Option<&'a Segment<'_>>,
    ) -> Option<&'a [u8]> {
        diagnostic
            .rule
            .segment_id()
            .or_else(|| about.map(|segment| segment.id))
    }

    /// Each non-empty value `segment` holds at a flagged position, or at any
    /// position under [`Coverage::Every`], with its masked form.
    fn values(&self, segment: &Segment<'_>) -> Vec<(Vec<u8>, Vec<u8>)> {
        let positions = match &self.coverage {
            Coverage::Flagged(positions) => positions,
            Coverage::Every => {
                return segment
                    .elements
                    .iter()
                    .flat_map(leaves)
                    .filter(|value| !value.is_empty())
                    .map(|value| (value.to_vec(), self.token(value)))
                    .collect();
            }
        };
        let held = positions.iter().filter(|flagged| flagged.id == segment.id);
        held.flat_map(|flagged| {
            flagged
                .read(segment)
                .into_iter()
                .filter(|value| !value.is_empty())
                .filter_map(|value| Some((value.to_vec(), self.datum(flagged.kind, value)?)))
        })
        .collect()
    }

    /// The keyed token of a datum whose kind is not known.
    fn token(&self, datum: &[u8]) -> Vec<u8> {
        self.mask.text(Phi::Id, datum).to_vec()
    }

    /// The masked form of a datum, or `None` when it stays as written.
    fn datum(&self, kind: Phi, datum: &[u8]) -> Option<Vec<u8>> {
        match kind {
            Phi::Name | Phi::Id => Some(self.mask.text(kind, datum).to_vec()),
            Phi::Date if self.mask.dates() == DateMode::Keep => None,
            Phi::Date => Some(date_datum(self.mask, parse_dt(datum), datum)),
        }
    }
}

impl<'s> Projector<'s> {
    /// The same projector, masking the columns the spec flags as patient
    /// data in every row it appends and the datums of its diagnostics read
    /// from them, or every datum when the spec flags no place to read. With dates shifted, a table left out by
    /// [`Projector::with_tables`] that declares a seed column still reads
    /// its rows, so the tables below it shift as in a full projection. The
    /// `parties` and `party_ids` tables mask a name and an id by the block's codes.
    pub fn with_mask(mut self, mask: &'s Mask) -> Self {
        let (spec, defs) = (self.spec, self.defs);
        for (index, (state, def)) in self.tables.iter_mut().zip(defs).enumerate() {
            state.masked = (0..def.columns.len()).any(|column| def.phi(column).is_some());
            if mask.dates() == DateMode::Shift && def.phi_seed().is_some() {
                state.collect = true;
            }
            state.seed = seed_of(defs, index);
        }
        self.datums = Some(DatumMask::new(spec, mask));
        self.mask = Some(mask);
        self
    }

    /// Masks the datums of diagnostics another consumer raised, as this
    /// projector masks its own; `current` is the segment being fed, if any.
    pub(crate) fn mask_datums(
        &self,
        diagnostics: &mut [Diagnostic],
        current: Option<&Segment<'_>>,
    ) {
        if let Some(datums) = &self.datums {
            datums.apply(diagnostics, current);
        }
    }

    /// Masks the datums of diagnostics another validator raised about
    /// `document`, as this projector masks its own: each is matched by the
    /// segment its index names. An external finding also has the original
    /// datum, when the datum is masked, and each value that segment holds at
    /// a flagged position, read as UTF-8 or as Latin-1, replaced by its masked
    /// form where its message quotes them: a value of 4 characters or more
    /// wherever it occurs, a shorter one only where it, or the group of
    /// short values it overlaps or touches, stands apart from the message's
    /// words and numbers. Without a mask it does nothing.
    pub fn mask_found(&self, diagnostics: &mut [Diagnostic], document: &Document<'_>) {
        let Some(datums) = &self.datums else {
            return;
        };
        for diagnostic in diagnostics {
            let current = diagnostic.segment.and_then(|index| document.segment(index));
            datums.apply(std::slice::from_mut(diagnostic), current.as_ref());
        }
    }

    /// Masks the flagged columns of `row`, a row of table `index` about to
    /// be appended.
    pub(super) fn mask_row(&self, index: usize, row: &mut Row) {
        let Some(mask) = self.mask else {
            return;
        };
        let def = &self.defs[index];
        let shift = match mask.dates() {
            DateMode::Shift => self.seed(index, row).map(|seed| mask.shift_days(seed)),
            DateMode::Year | DateMode::Keep => None,
        };
        let Row { cells, bytes, .. } = row;
        for (column, slot) in cells.iter_mut().enumerate() {
            let Some(kind) = def.phi(column) else {
                continue;
            };
            *slot = match (kind, *slot) {
                (Phi::Name | Phi::Id, Slot::Bytes(start, end)) if end > start => {
                    let token = mask.text(kind, bytes.get(start..end).unwrap_or_default());
                    let from = bytes.len();
                    bytes.extend_from_slice(&token);
                    Slot::Bytes(from, bytes.len())
                }
                (Phi::Date, Slot::Date(days)) => {
                    masked_date(mask.dates(), days, shift).map_or(Slot::Null, Slot::Date)
                }
                // Text that is empty or not masked by its kind stays, and so
                // does a cell with no value; a flagged cell of any other
                // type holds no value its kind can mask, so it is emptied.
                (_, kept @ (Slot::Bytes(..) | Slot::Unset | Slot::Null)) => kept,
                (_, Slot::Int(_) | Slot::Decimal(_) | Slot::Date(_) | Slot::Time(_)) => Slot::Null,
            };
        }
    }

    /// The unmasked seed of `row`, a row of table `index`: the column
    /// [`seed_of`] chose, in `row` itself or in the open row of the table
    /// above.
    fn seed<'r>(&'r self, index: usize, row: &'r Row) -> Option<&'r [u8]> {
        let (table, column) = self.tables[index].seed?;
        let source = if table == index {
            row
        } else {
            self.tables[table].open_row()?
        };
        match source.cells.get(column)? {
            Slot::Bytes(start, end) if end > start => source.bytes.get(*start..*end),
            _ => None,
        }
    }
}

/// The table and column that seed the date shift of the rows of table
/// `index` of `defs`: its own seed column, else that of the nearest table
/// above that declares one; worked out once per table.
fn seed_of(defs: &[TableDef], index: usize) -> Option<(usize, usize)> {
    let own = |table: usize| defs.get(table)?.phi_seed().map(|column| (table, column));
    let above = || {
        defs.get(index)?
            .ancestors
            .iter()
            .rev()
            .find_map(|&above| own(above))
    };
    own(index).or_else(above)
}

/// The values an element holds: itself, or each component of a composite.
fn leaves<'a>(element: &'a Element<'_>) -> Vec<&'a [u8]> {
    match element {
        Element::Simple(value) => vec![value.as_ref()],
        Element::Composite(parts) => parts.iter().map(AsRef::as_ref).collect(),
    }
}

/// A date datum under the mask's year start: `CCYYMMDD` of January 1, or the
/// keyed token of the datum when it is not a date or its year start has no
/// civil form.
pub(super) fn date_datum(mask: &Mask, days: Option<i32>, datum: &[u8]) -> Vec<u8> {
    match days.and_then(year_start).and_then(civil_from_days) {
        Some((year, month, day)) => format!("{year:04}{month:02}{day:02}").into_bytes(),
        None => mask.text(Phi::Date, datum).to_vec(),
    }
}

/// A date of a flagged column under `dates`, with the row's `shift` in days
/// when one could be seeded; `None` when the date has no year start to fall
/// back on, so the cell holds no date rather than an unmasked one.
pub(super) fn masked_date(dates: DateMode, days: i32, shift: Option<i32>) -> Option<i32> {
    match dates {
        DateMode::Keep => Some(days),
        DateMode::Year => year_start(days),
        DateMode::Shift => shift
            .and_then(|shift| days.checked_add(shift))
            .or_else(|| year_start(days)),
    }
}
