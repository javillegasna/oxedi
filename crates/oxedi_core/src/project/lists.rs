//! Elements that may repeat: each repetition checked as the element would be.

use crate::diagnostic::Rule;
use crate::element::Element;
use crate::segment::Segment;
use crate::spec::PositionSet;

use super::Projector;
use super::plan::ElementCheck;

impl Projector<'_> {
    /// Checks every element of a segment in which one may repeat, and
    /// returns the positions of those present.
    #[inline(never)]
    pub(super) fn check_repeating(
        &mut self,
        checks: &[ElementCheck<'_>],
        segment: &Segment<'_>,
        joined: &mut Vec<u8>,
    ) -> PositionSet {
        let mut found = PositionSet::default();
        for check in checks {
            let present = match check.repeats {
                Some(max) => self.check_repeated(check, max, segment, joined),
                None => {
                    let element = segment.element(check.position);
                    self.check_repetition(check, segment, element, joined)
                }
            };
            if present {
                found = found.with(check.position).unwrap_or(found);
            }
        }
        found
    }

    /// Checks each repetition of an element that has a value, and the number
    /// of them. Returns whether any has a value: an element whose repetitions
    /// are all empty is checked once, as an empty element.
    fn check_repeated(
        &mut self,
        check: &ElementCheck<'_>,
        max: usize,
        segment: &Segment<'_>,
        joined: &mut Vec<u8>,
    ) -> bool {
        let found = segment.repetitions(check.position, &self.delimiters);
        let mut present = false;
        for element in found.iter().filter(|element| element.has_content()) {
            present |= self.check_repetition(check, segment, Some(element), joined);
        }
        if !present {
            self.check_repetition(check, segment, None, joined);
        }
        self.check_count(check, max, segment, &found, joined);
        present
    }

    /// Reports more repetitions than `max`, at the first one past it.
    fn check_count(
        &mut self,
        check: &ElementCheck<'_>,
        max: usize,
        segment: &Segment<'_>,
        found: &[Element<'_>],
        joined: &mut Vec<u8>,
    ) {
        let Some(extra) = found.get(max) else {
            return;
        };
        let rule = Rule::RepetitionsOverMax {
            segment_id: segment.id.to_vec(),
            element: check.position,
            name: check.def.name.clone(),
            max,
            found: found.len(),
        };
        let datum = extra.text(self.delimiters.component, joined);
        self.report(rule, segment.index, check.position, None, datum);
    }
}
