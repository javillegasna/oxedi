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
//! A column the mask's lists hide is masked as a column nobody classified
//! is, whatever the spec says, and so is every column that reads a place it
//! reads (`hidden.rs`). A column they show is kept as read; a list applies
//! by table and column name, and a shown column is shown on purpose when
//! the spec masks it. A list never
//! touches a column that holds structure, nor `parties` and `party_ids`.
//! Each is worked out once per column when the mask is set.
//!
//! A diagnostic's datum stays as written only where [`DatumPlaces`] reads its
//! place (segment id, element, component) clear. Elsewhere it is masked by the
//! kind a column reads it with, else by its element's type: a token, or for a
//! date the masked date `CCYYMMDD` (the year, as no row is at hand to seed a
//! shift; a token when it is not a date). A datum whose diagnostic names no
//! element or segment id is a token. Findings another validator raised about a
//! document are matched by the segment their index names; where a message
//! quotes the masked datum or a value of that segment at a place that is not
//! clear, it is replaced by its masked form (see the notes of `quote.rs`).

use crate::column::NestedType;
use crate::diagnostic::{Diagnostic, Rule};
use crate::document::Document;
use crate::element::{Element, Pieces};
use crate::mask::{ColumnLists, Listed, Mask};
use crate::segment::Segment;
use crate::spec::{DatumPlaces, Place, PlaceRead, Spec, TableDef, column_type, unclassified};
use crate::value::parse_dt;
use crate::value::{ColumnType, ElementType, civil_from_days, year_start};
use crate::vocabulary::{DateMode, Phi};

use super::Projector;
use super::hidden::HiddenPlaces;
use super::quote::unquoted;
use super::row::{Row, Slot};

/// What a masked column holds under a mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskedAs {
    /// The keyed token of a name.
    Name,
    /// The keyed token of an id.
    Id,
    /// The date the mask's date mode gives.
    Date,
    /// Null.
    Empty,
}

impl MaskedAs {
    /// `name`, `id`, `date` or `empty`.
    pub fn word(self) -> &'static str {
        match self {
            MaskedAs::Name => "name",
            MaskedAs::Id => "id",
            MaskedAs::Date => "date",
            MaskedAs::Empty => "empty",
        }
    }
}

/// What a mask does with a column of type `kind` flagged `phi`; `None` keeps
/// it as read, as it does text flagged `date`. A list is null whole.
pub(crate) fn masked_as(phi: Option<Phi>, kind: &NestedType) -> Option<MaskedAs> {
    match (phi?, kind.scalar()) {
        (Phi::Name, Some(ColumnType::Binary)) => Some(MaskedAs::Name),
        (Phi::Id, Some(ColumnType::Binary)) => Some(MaskedAs::Id),
        (Phi::Date, Some(ColumnType::Date32)) => Some(MaskedAs::Date),
        (Phi::Date, Some(ColumnType::Binary)) => None,
        (Phi::Name | Phi::Id | Phi::Date, _) => Some(MaskedAs::Empty),
    }
}

/// What a mask with `lists` does with column `column` of `def`: a column
/// that reads a place a hidden column reads is masked as a column nobody
/// classified is; a column they show, read as the listed one was, is kept;
/// any other as the spec classifies it. With whether it is shown on
/// purpose: shown, where the spec masks it.
fn listed_as(
    spec: &Spec,
    (lists, hidden): (&ColumnLists, &HiddenPlaces<'_>),
    def: &TableDef,
    column: usize,
) -> (Option<MaskedAs>, bool) {
    let Some((_, source)) = def.columns.get(column) else {
        return (None, false);
    };
    let kind = column_type(spec, def, source);
    let shape = NestedType::from(kind);
    let by_spec = masked_as(def.phi(column), &shape);
    let by_nobody = || masked_as(Some(unclassified(kind)), &shape);
    if hidden.covers(spec, def, column) {
        return (by_nobody(), false);
    }
    match lists.get(def, column) {
        Some(Listed::Show) => (None, by_spec.is_some()),
        Some(Listed::Hide) => (by_nobody(), false),
        None => (by_spec, false),
    }
}

/// A non-empty cell of a column masked as `kind`, as the mask rewrites it:
/// text becomes its token in `bytes`, a date takes `date`, and any other
/// value is null. Empty text, a cell with no value and a value the kind does
/// not mask stay.
#[inline]
fn masked_slot(
    mask: &Mask,
    kind: MaskedAs,
    slot: Slot,
    bytes: &mut Vec<u8>,
    date: impl Fn(i32) -> Slot,
) -> Slot {
    let token = |kind: Phi, bytes: &mut Vec<u8>, start: usize, end: usize| {
        let token = mask.text(kind, bytes.get(start..end).unwrap_or_default());
        let from = bytes.len();
        bytes.extend_from_slice(&token);
        Slot::Bytes(from, bytes.len())
    };
    match (kind, slot) {
        (MaskedAs::Name, Slot::Bytes(start, end)) if end > start => {
            token(Phi::Name, bytes, start, end)
        }
        (MaskedAs::Id, Slot::Bytes(start, end)) if end > start => token(Phi::Id, bytes, start, end),
        (MaskedAs::Date, Slot::Date(days)) => date(days),
        (_, kept @ (Slot::Bytes(..) | Slot::Unset | Slot::Null)) => kept,
        (_, Slot::Int(_) | Slot::Decimal(_) | Slot::Date(_) | Slot::Time(_) | Slot::List(_)) => {
            Slot::Null
        }
    }
}

/// How the spec reads each place, and the mask that rewrites the datums
/// found where it is not clear.
#[derive(Debug, Clone)]
pub(super) struct DatumMask<'s> {
    mask: &'s Mask,
    spec: &'s Spec,
    places: DatumPlaces<'s>,
    /// The places the mask's lists hide.
    hidden: HiddenPlaces<'s>,
    /// The byte that separates repetitions in the file, if any.
    repetition: Option<u8>,
}

impl<'s> DatumMask<'s> {
    /// The places of `spec`, worked out once, each place in `hidden`
    /// masked as its kind.
    /// `repetition` is the file's repetition separator.
    pub(super) fn new(
        spec: &'s Spec,
        mask: &'s Mask,
        hidden: HiddenPlaces<'s>,
        repetition: Option<u8>,
    ) -> Self {
        let mut places = DatumPlaces::new(spec);
        for (place, kind) in hidden.iter() {
            places.hide(place, kind);
        }
        Self {
            mask,
            spec,
            places,
            hidden,
            repetition,
        }
    }

    /// Masks the datum of each diagnostic, and the values an external
    /// finding about `current` (the segment being fed, if any) quotes.
    pub(super) fn apply(&self, diagnostics: &mut [Diagnostic], current: Option<&Segment<'_>>) {
        for diagnostic in diagnostics {
            let mut quoted = Vec::new();
            let about = current.filter(|segment| diagnostic.segment == Some(segment.index));
            if let Some(masked) = self.masked_datum(diagnostic, about) {
                let original = std::mem::replace(&mut diagnostic.datum, masked.clone());
                quoted.push((original, masked));
            }
            self.hide_values(&mut diagnostic.rule);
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

    /// Masks the control values a control rule quotes at a place the
    /// mask's lists hide.
    fn hide_values(&self, rule: &mut Rule) {
        if let Rule::ControlNumberMismatch {
            opener,
            opener_element,
            closer,
            closer_element,
            opener_value,
            closer_value,
            ..
        } = rule
        {
            self.hide_value((opener, *opener_element, None), opener_value);
            self.hide_value((closer, *closer_element, None), closer_value);
        }
        if let Rule::ControlCountMismatch {
            segment_id,
            element,
            found,
            ..
        } = rule
        {
            self.hide_value((segment_id, *element, None), found);
        }
    }

    /// Replaces `value`, read at `place`, by its masked form when the
    /// mask's lists hide the place.
    fn hide_value(&self, place: Place<'_>, value: &mut Vec<u8>) {
        let masked = (self.hidden.kind(place)).and_then(|kind| self.datum(kind, value));
        if let Some(masked) = masked {
            *value = masked;
        }
    }

    /// The masked form of the datum of `diagnostic`, or `None` when it is
    /// empty or its place is clear.
    fn masked_datum(
        &self,
        diagnostic: &Diagnostic,
        about: Option<&Segment<'_>>,
    ) -> Option<Vec<u8>> {
        if diagnostic.datum.is_empty() {
            return None;
        }
        match (Self::segment_id(diagnostic, about), diagnostic.element) {
            (Some(id), Some(element)) => {
                self.hidden((id, element, diagnostic.component), &diagnostic.datum)
            }
            (None, _) | (_, None) => Some(self.token(&diagnostic.datum)),
        }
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

    /// The masked form of `value` at `place`, or `None` when the place is
    /// clear (or holds a date the mask keeps).
    fn hidden(&self, place: Place<'_>, value: &[u8]) -> Option<Vec<u8>> {
        let kind = match self.places.read(place) {
            Some(PlaceRead::Clear) => return None,
            Some(PlaceRead::Kind(kind)) => kind,
            Some(PlaceRead::Partial) | None => {
                let (id, element, component) = place;
                let def = self.spec.element_def(id, element, component);
                match def.is_some_and(|def| def.kind == ElementType::Dt) {
                    true => Phi::Date,
                    false => Phi::Id,
                }
            }
        };
        self.datum(kind, value)
    }

    /// Each non-empty value `segment` holds at a place that is not clear,
    /// with its masked form; of a value with repetitions, each of them too,
    /// at the place of the whole element.
    fn values(&self, segment: &Segment<'_>) -> Vec<(Vec<u8>, Vec<u8>)> {
        let held = (segment.elements.iter().zip(1..)).flat_map(|(element, at)| {
            leaves(element)
                .into_iter()
                .flat_map(move |(component, value)| {
                    let whole = std::iter::once((at, component, value));
                    whole.chain(self.repetitions(value).map(move |value| (at, None, value)))
                })
        });
        held.filter(|(.., value)| !value.is_empty())
            .filter_map(|(at, component, value)| {
                let masked = self.hidden((segment.id, at, component), value)?;
                Some((value.to_vec(), masked))
            })
            .collect()
    }

    /// The repetitions in `value`; none when it holds no separator.
    fn repetitions<'v>(&self, value: &'v [u8]) -> impl Iterator<Item = &'v [u8]> + use<'v> {
        let separator = self
            .repetition
            .filter(|separator| value.contains(separator));
        let pieces = separator.map(|separator| Pieces::new(value, separator, None));
        pieces.into_iter().flatten()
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
    /// data in every row it appends and the datums of its diagnostics at
    /// every place the spec does not read clear, as its lists show and hide
    /// columns (see [`Mask::with_columns`]). With dates shifted, a table left out by
    /// [`Projector::with_tables`] that declares a seed column still reads
    /// its rows, so the tables below it shift as in a full projection. The
    /// `parties` and `party_ids` tables mask a name and an id by the block's codes.
    pub fn with_mask(mut self, mask: &'s Mask) -> Self {
        let (spec, defs) = (self.spec, self.defs);
        let hidden = HiddenPlaces::of(spec, mask);
        let mut shown = Vec::new();
        for (index, (state, def)) in self.tables.iter_mut().zip(defs).enumerate() {
            let lists = (mask.columns(), &hidden);
            let columns = (0..def.columns.len()).map(|column| listed_as(spec, lists, def, column));
            let (masked, purpose): (Vec<_>, Vec<_>) = columns.unzip();
            let names = def
                .columns
                .iter()
                .zip(purpose)
                .filter(|(_, purpose)| *purpose);
            if state.kept {
                shown.extend(names.map(|((name, _), _)| format!("{}.{name}", def.name)));
            }
            state.masked = match masked.iter().any(Option::is_some) {
                true => masked,
                false => Vec::new(),
            };
            if mask.dates() == DateMode::Shift && def.phi_seed().is_some() {
                state.collect = true;
            }
            state.seed = seed_of(defs, index);
        }
        shown.sort();
        self.shown = shown;
        self.datums = Some(DatumMask::new(
            spec,
            mask,
            hidden,
            self.delimiters.repetition,
        ));
        self.mask = Some(mask);
        self
    }

    /// The columns of the tables it fills that its mask's lists show and
    /// the spec masks, as `table.column` in name order; empty without a mask
    /// or without lists.
    pub fn shown(&self) -> &[String] {
        &self.shown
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
    /// a place that is not clear, read as UTF-8 or as Latin-1, replaced by its masked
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
        let shift = match mask.dates() {
            DateMode::Shift => self.seed(index, row).map(|seed| mask.shift_days(seed)),
            DateMode::Year | DateMode::Keep => None,
        };
        let Row { cells, bytes, .. } = row;
        let date = |days| masked_date(mask.dates(), days, shift).map_or(Slot::Null, Slot::Date);
        for (slot, kind) in cells.iter_mut().zip(&self.tables[index].masked) {
            if let Some(kind) = *kind {
                *slot = masked_slot(mask, kind, *slot, bytes, date);
            }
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

/// The values an element holds, each with its 1-based component: itself,
/// with none, or each component of a composite.
fn leaves<'a>(element: &'a Element<'_>) -> Vec<(Option<usize>, &'a [u8])> {
    match element {
        Element::Simple(value) => vec![(None, value.as_ref())],
        Element::Composite(parts) => (parts.iter().zip(1..))
            .map(|(part, at)| (Some(at), part.as_ref()))
            .collect(),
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
