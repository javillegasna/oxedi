//! The places the columns a mask's lists hide read, resolved once per
//! reading: every column that reads one of them is hidden too, and so is a
//! value a diagnostic quotes there.

use std::collections::HashMap;

use crate::mask::{Listed, Mask, every_table};
use crate::spec::{Place, Spec, TableDef, column_type, unclassified};
use crate::vocabulary::Phi;

/// A hidden place at a known element: the segment id, the 1-based
/// component (`None` for the whole element) and the kind it is masked as.
type AtElement<'s> = (&'s [u8], Option<usize>, Phi);

/// The places hidden columns read, by 1-based element.
#[derive(Debug, Clone, Default)]
pub(super) struct HiddenPlaces<'s> {
    elements: HashMap<usize, Vec<AtElement<'s>>>,
}

impl<'s> HiddenPlaces<'s> {
    /// The places the columns `mask` hides read, among every table `spec`
    /// can give, where the column reads what the listed one read; a hidden
    /// column is masked as a column nobody classified is.
    pub(super) fn of(spec: &'s Spec, mask: &Mask) -> Self {
        let mut hidden = Self::default();
        if mask.hide_count() == 0 {
            return hidden;
        }
        let lists = mask.columns();
        for def in every_table(spec) {
            let columns = (def.columns.iter().enumerate())
                .filter(|&(at, _)| lists.get(spec, def, at) == Some(Listed::Hide));
            for (at, (_, source)) in columns {
                let kind = unclassified(column_type(spec, def, source));
                for (id, element, component) in spec.positions(def, at) {
                    let places = hidden.elements.entry(element).or_default();
                    places.push((id, component, kind));
                }
            }
        }
        hidden
    }

    /// Each hidden place with its kind.
    pub(super) fn iter(&self) -> impl Iterator<Item = (Place<'s>, Phi)> + '_ {
        let places = self.elements.iter();
        places.flat_map(|(&element, at)| {
            at.iter()
                .map(move |&(id, component, kind)| ((id, element, component), kind))
        })
    }

    /// The kind of the first hidden place `place` meets: the same element,
    /// and the same component unless either is the whole element.
    pub(super) fn kind(&self, (id, element, component): Place<'_>) -> Option<Phi> {
        let meets = |at: &&AtElement<'_>| {
            at.0 == id && (at.1.is_none() || component.is_none() || at.1 == component)
        };
        self.elements
            .get(&element)?
            .iter()
            .find(meets)
            .map(|at| at.2)
    }

    /// Whether column `column` of `def` reads a hidden place.
    pub(super) fn covers(&self, spec: &Spec, def: &TableDef, column: usize) -> bool {
        !self.elements.is_empty()
            && (spec.positions(def, column).into_iter()).any(|place| self.kind(place).is_some())
    }
}
