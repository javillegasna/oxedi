//! Element checks: the values a segment's elements parse to, the syntax rules
//! on which of them are present, and the diagnostics both raise.

use crate::diagnostic::Rule;
use crate::element::Element;
use crate::segment::Segment;
use crate::spec::{ElementRule, PositionSet, SyntaxKind};
use crate::value::{ColumnType, Parsed};

use super::Projector;
use super::fill::leaf_text;
use super::plan::{ElementCheck, LeafCheck, RuleCheck, SegmentCheck};

/// One defined element (or component) of the current segment, checked.
#[derive(Debug, Clone, Copy)]
pub(super) struct Checked {
    pub(super) element: usize,
    pub(super) component: Option<usize>,
    /// The column type its definition maps to.
    pub(super) kind: ColumnType,
    /// The parsed value; `None` when missing or of the wrong type.
    pub(super) value: Option<Parsed>,
}

impl<'s> Projector<'s> {
    /// Checks every element the spec defines for the segment, keeps the
    /// parsed values of the ones a column reads, then tests the segment's
    /// syntax rules on the elements the pass found present.
    pub(super) fn check(
        &mut self,
        segment_check: &SegmentCheck<'_>,
        segment: &Segment<'_>,
        joined: &mut Vec<u8>,
    ) {
        self.checked.clear();
        self.lists.clear();
        let elements = &segment_check.elements;
        let present = if segment_check.repeats {
            self.check_repeating(elements, segment, joined)
        } else {
            self.check_each(elements, segment, joined)
        };
        for rule in &segment_check.rules {
            self.test_rule(rule, present, segment);
        }
    }

    /// Checks every element of a segment in which none may repeat, and
    /// returns the positions of those present.
    fn check_each(
        &mut self,
        checks: &[ElementCheck<'_>],
        segment: &Segment<'_>,
        joined: &mut Vec<u8>,
    ) -> PositionSet {
        let mut present = PositionSet::default();
        for check in checks {
            if self.check_one(check, segment, segment.element(check.position), joined) {
                // Rules name positions 1 to 99 only, so a position the set
                // cannot hold is never tested and may be left out.
                present = present.with(check.position).unwrap_or(present);
            }
        }
        present
    }

    /// Checks `repetition` as the element, out of line, so that the check of
    /// an element that does not repeat stays inside its loop.
    #[inline(never)]
    pub(super) fn check_repetition(
        &mut self,
        check: &ElementCheck<'_>,
        segment: &Segment<'_>,
        repetition: Option<&Element<'_>>,
        joined: &mut Vec<u8>,
    ) -> bool {
        self.check_one(check, segment, repetition, joined)
    }

    /// Checks `element`, the whole element or one repetition of it, and
    /// returns whether it is present: a simple element when its text is not
    /// empty, a composite when any of its components is not empty. The
    /// components of an empty composite are not checked.
    // Inlined, as the checks it calls: it runs once per element of the file.
    #[inline(always)]
    fn check_one(
        &mut self,
        check: &ElementCheck<'_>,
        segment: &Segment<'_>,
        element: Option<&Element<'_>>,
        joined: &mut Vec<u8>,
    ) -> bool {
        let composite = check
            .composite
            .map(|declared| self.composite_holds(check, declared, segment, element));
        if composite == Some(false) {
            return false;
        }
        let mut written = false;
        for leaf in &check.leaves {
            let text = leaf_text(element, leaf.component, self.delimiters.component, joined);
            written |= self.check_leaf(check.position, leaf, segment, text);
        }
        composite.unwrap_or(written)
    }

    /// Reports `rule` when the elements `present` break it, at the first
    /// position at fault; for a rule whose fault is the whole list, at its
    /// first position (`R`) or its first one after the condition (`L`).
    fn test_rule(&mut self, rule: &RuleCheck<'_>, present: PositionSet, segment: &Segment<'_>) {
        if !rule.test.broken_by(present) {
            return;
        }
        let positions = &rule.rule.positions;
        let at_fault = rule.rule.at_fault(present);
        let listed = match rule.rule.kind {
            SyntaxKind::ListConditional => positions.get(1),
            SyntaxKind::Paired
            | SyntaxKind::Required
            | SyntaxKind::Exclusion
            | SyntaxKind::Conditional => positions.first(),
        };
        // A loaded spec refuses a rule with fewer than two positions.
        let Some(&element) = at_fault.first().or(listed) else {
            return;
        };
        self.report(
            Rule::SyntaxRuleBroken {
                segment_id: segment.id.to_vec(),
                kind: rule.rule.kind,
                positions: positions.clone(),
                at_fault,
            },
            segment.index,
            element,
            None,
            &[],
        );
    }

    /// Checks a composite as a whole: an empty one is reported when required
    /// and its components are not checked (`false`); more components than
    /// declared are reported.
    fn composite_holds(
        &mut self,
        check: &ElementCheck<'_>,
        declared: usize,
        segment: &Segment<'_>,
        element: Option<&Element<'_>>,
    ) -> bool {
        let position = check.position;
        let parts = element.map_or(&[][..], Element::parts);
        if parts.iter().all(|part| part.is_empty()) {
            let rule = ElementRule::at(check.def, self.occurrence, position, None);
            if rule.required {
                self.report(
                    Rule::RequiredElementMissing {
                        segment_id: segment.id.to_vec(),
                        element: position,
                        component: None,
                        name: check.def.name.clone(),
                        occurrence: rule.required_of.map(str::to_owned),
                    },
                    segment.index,
                    position,
                    None,
                    &[],
                );
            }
            return false;
        }
        if parts.len() > declared {
            let extra = parts.get(declared).map_or(&[][..], |part| part.as_ref());
            self.report(
                Rule::CompositeShape {
                    segment_id: segment.id.to_vec(),
                    element: position,
                    name: check.def.name.clone(),
                    declared,
                    found: parts.len(),
                },
                segment.index,
                position,
                declared.checked_add(1),
                extra,
            );
        }
        true
    }

    /// Checks one leaf, whose text is `text`, keeps its parsed value when a
    /// column reads it and returns whether its text is not empty.
    #[inline(always)]
    fn check_leaf(
        &mut self,
        position: usize,
        leaf: &LeafCheck<'_>,
        segment: &Segment<'_>,
        text: &[u8],
    ) -> bool {
        let rule = ElementRule::at(leaf.def, self.occurrence, position, leaf.component);
        let value = self.check_value(segment, position, leaf.component, rule, text, leaf.read);
        if leaf.read {
            self.checked.push(Checked {
                element: position,
                component: leaf.component,
                kind: leaf.kind,
                value,
            });
        }
        !text.is_empty()
    }

    /// Checks one value against its definition, reports what fails, and
    /// returns the parsed value (`None` when missing or of the wrong type).
    /// When no column reads it (`keep` false) the value is only validated
    /// and `None` is returned; the diagnostics are the same.
    #[inline(always)]
    fn check_value(
        &mut self,
        segment: &Segment<'_>,
        element: usize,
        component: Option<usize>,
        rule: ElementRule<'_>,
        text: &[u8],
        keep: bool,
    ) -> Option<Parsed> {
        let def = rule.def;
        if text.is_empty() {
            if rule.required {
                self.report(
                    Rule::RequiredElementMissing {
                        segment_id: segment.id.to_vec(),
                        element,
                        component,
                        name: def.name.clone(),
                        occurrence: rule.required_of.map(str::to_owned),
                    },
                    segment.index,
                    element,
                    component,
                    &[],
                );
            }
            return None;
        }
        let Some(value) = ColumnType::of(Some(def.kind)).parse(text) else {
            self.report(
                Rule::TypeMismatch {
                    segment_id: segment.id.to_vec(),
                    element,
                    component,
                    name: def.name.clone(),
                    expected: def.kind,
                },
                segment.index,
                element,
                component,
                text,
            );
            return None;
        };
        let value = keep.then_some(value);
        // Numeric lengths count digits only, as X12 does: no sign, no point.
        if !def.kind.length_in_range(text, rule.length) {
            self.report(
                Rule::LengthOutOfRange {
                    segment_id: segment.id.to_vec(),
                    element,
                    component,
                    name: def.name.clone(),
                    allowed: rule.length,
                    length: def.kind.length_of(text),
                    occurrence: rule.length_of.map(str::to_owned),
                },
                segment.index,
                element,
                component,
                text,
            );
        } else {
            // Lengths are checked first, so a value of the wrong length is
            // reported once, as a length.
            if !rule.rejects(text) {
                return value;
            }
            self.report(
                Rule::CodeNotInList {
                    segment_id: segment.id.to_vec(),
                    element,
                    component,
                    name: def.name.clone(),
                    codes: rule.codes.to_vec(),
                    occurrence: rule.codes_of.map(str::to_owned),
                },
                segment.index,
                element,
                component,
                text,
            );
        }
        value
    }
}
