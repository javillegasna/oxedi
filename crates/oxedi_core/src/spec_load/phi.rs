//! Compilation of the columns flagged as patient data and of the seed column.

use super::error::SpecError;
use super::table_error::TableDefError;
use crate::spec::{ClassifiedBy, ColumnKind, ColumnSource, Spec, TableDef};
use crate::value::ElementType;
use crate::vocabulary::{Classified, Phi};

impl ColumnKind {
    /// `true` for an element of a text type, or one the spec does not
    /// define (its bytes are kept as text).
    fn is_text(self) -> bool {
        matches!(self, ColumnKind::Element(kind) if kind.is_none_or(ElementType::is_text))
    }

    /// `true` for a date element.
    fn is_date(self) -> bool {
        self == ColumnKind::Element(Some(ElementType::Dt))
    }
}

/// Whether a column flagged `phi` reads what the flag masks: a date for
/// `date`, text for `name` and `id`.
fn phi_fits(kind: Phi, found: ColumnKind) -> Result<(), TableDefError> {
    match kind {
        Phi::Date if found.is_date() => Ok(()),
        Phi::Date => Err(TableDefError::PhiNeedsDate { found }),
        Phi::Name | Phi::Id if found.is_text() => Ok(()),
        Phi::Name | Phi::Id => Err(TableDefError::PhiNeedsText {
            kind: kind.word(),
            found,
        }),
    }
}

/// The segment id and 1-based element `source` reads when an envelope loop
/// uses that element as a control number or count. A repeated group reads
/// its element in every group, so each of those positions is checked.
fn control_element(
    spec: &Spec,
    table: &TableDef,
    source: &ColumnSource,
) -> Option<(String, usize)> {
    let (segment, first, step) = match source {
        ColumnSource::Element {
            segment, element, ..
        } => (segment, *element, 0),
        ColumnSource::GroupElement { offset, .. } => {
            let repeat = table.repeat?;
            (
                table.segment.as_ref()?,
                repeat.from.checked_add(*offset)?,
                repeat.step,
            )
        }
        ColumnSource::SegmentIndex { .. } => return None,
    };
    let reads = |position: usize| match position.checked_sub(first) {
        Some(0) => true,
        Some(distance) => step > 0 && distance % step == 0,
        None => false,
    };
    let mut controls = Vec::new();
    for def in spec.loops() {
        let Some(control) = def.control else {
            continue;
        };
        controls.push((def.trigger.segment.as_slice(), control.opener_element));
        if let Some(end) = def.end.as_deref() {
            controls.push((end, control.closer_element));
            controls.push((end, control.count_element));
        }
    }
    let (_, element) = controls
        .into_iter()
        .find(|&(id, position)| id == segment.as_slice() && reads(position))?;
    Some((String::from_utf8_lossy(segment).into_owned(), element))
}

/// Whether a column may be flagged `kind`: it is not an envelope control
/// element, and it reads what the kind masks.
fn kind_fits(
    spec: &Spec,
    table: &TableDef,
    source: &ColumnSource,
    kind: Phi,
) -> Result<(), TableDefError> {
    if let Some((segment, element)) = control_element(spec, table, source) {
        return Err(TableDefError::PhiOnControlElement { segment, element });
    }
    phi_fits(kind, spec.column_kind(table, source))
}

/// Whether a column holds structure: a segment index, or an envelope control
/// number or count.
fn holds_structure(spec: &Spec, table: &TableDef, source: &ColumnSource) -> bool {
    matches!(source, ColumnSource::SegmentIndex { .. })
        || control_element(spec, table, source).is_some()
}

/// How a mask treats a column and who decided it, from the word the column
/// wrote: a word is the package's, checked against the column for a kind; no
/// word leaves the column as read, by the structure when it holds one.
fn classify(
    spec: &Spec,
    table: &TableDef,
    source: &ColumnSource,
    written: Option<Classified>,
) -> Result<(Option<Phi>, ClassifiedBy), TableDefError> {
    match written {
        Some(Classified::Clear) => Ok((None, ClassifiedBy::Package)),
        Some(Classified::Patient(kind)) => {
            kind_fits(spec, table, source, kind).map(|()| (Some(kind), ClassifiedBy::Package))
        }
        None if holds_structure(spec, table, source) => Ok((None, ClassifiedBy::Structure)),
        None => Ok((None, ClassifiedBy::Nobody)),
    }
}

/// Fills `table.phi` and `table.classified_by` from the `phi` each column
/// wrote (in the order of `table.columns`) and `table.phi_seed` from the
/// `phi_seed` column name.
pub(super) fn compile_phi(
    spec: &Spec,
    table: &mut TableDef,
    words_written: impl IntoIterator<Item = Option<Classified>>,
    seed: Option<&str>,
) -> Result<(), SpecError> {
    let fail = |column: Option<&str>, reason| SpecError::BadTable {
        table: table.name.clone(),
        column: column.map(str::to_string),
        reason,
    };
    let mut flags = Vec::with_capacity(table.columns.len());
    let mut classified_by = Vec::with_capacity(table.columns.len());
    for ((name, source), written) in table.columns.iter().zip(words_written) {
        let (flag, by) =
            classify(spec, table, source, written).map_err(|reason| fail(Some(name), reason))?;
        flags.push(flag);
        classified_by.push(by);
    }
    let seed_index = match seed {
        None => None,
        Some(name) => {
            let Some(index) = table.columns.iter().position(|(column, _)| column == name) else {
                return Err(fail(
                    None,
                    TableDefError::UnknownPhiSeed {
                        name: name.to_string(),
                    },
                ));
            };
            if flags.get(index).copied().flatten() != Some(Phi::Id) {
                return Err(fail(
                    Some(name),
                    TableDefError::PhiSeedNotId {
                        name: name.to_string(),
                    },
                ));
            }
            Some(index)
        }
    };
    table.phi = flags;
    table.classified_by = classified_by;
    table.phi_seed = seed_index;
    Ok(())
}
