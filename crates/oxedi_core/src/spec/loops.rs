//! Loop identifiers, triggers, loop definitions and control declarations.

use super::Spec;
use super::elements::holds_code;
use super::envelope_fields::EnvelopeFields;
use super::occurrences::{OccurrenceDef, Usage};
use crate::element::Element;
use crate::segment::Segment;

/// Index of a loop definition inside a [`Spec`]: one copy of a loop, since a
/// loop under several parents compiles to one definition per parent copy,
/// each keeping the name. A `LoopId` is only
/// meaningful for the `Spec` that produced it: using it with another spec,
/// including one produced by [`LoadedSpec::merge_patch`](crate::spec_load::LoadedSpec::merge_patch),
/// indexes a different loop or panics.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LoopId(pub(crate) usize);

impl LoopId {
    /// Position of the loop in [`Spec::loops`].
    pub fn index(self) -> usize {
        self.0
    }
}

/// What opens a loop: a segment id plus optional element conditions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trigger {
    /// Segment id, e.g. `CLP`.
    pub segment: Vec<u8>,
    /// `(1-based element position, required value)`, sorted by position.
    /// A condition holds only on a simple element: a composite never
    /// satisfies it, unlike an occurrence's qualifier, which reads a
    /// composite named without a component at its first component.
    pub conditions: Vec<(usize, Vec<u8>)>,
    /// `(1-based element position, codes)` for each position the spec writes
    /// as a list of two or more codes, any of which opens the loop; sorted by
    /// position, each list sorted by bytes. A list of one code is a condition.
    /// Read on a simple element only, as a condition is.
    pub choices: Vec<(usize, Vec<String>)>,
}

impl Trigger {
    /// `true` when the segment has this id, every condition holds and every
    /// choice's element holds one of its codes.
    pub fn matches(&self, segment: &Segment<'_>) -> bool {
        segment.id == self.segment.as_slice()
            && segment.holds(&self.conditions)
            && self.choices.iter().all(|(position, codes)| {
                (segment.element(*position).and_then(Element::simple))
                    .is_some_and(|value| holds_code(codes, value))
            })
    }

    /// How many element positions the trigger tests: a condition or a choice
    /// counts one each. Among siblings that match, the one testing most wins.
    pub fn tested(&self) -> usize {
        self.conditions.len() + self.choices.len()
    }

    /// The positions the trigger tests, conditions and choices together, in
    /// position order.
    pub(crate) fn positions(&self) -> Vec<usize> {
        let conditions = self.conditions.iter().map(|(position, _)| *position);
        let choices = self.choices.iter().map(|(position, _)| *position);
        let mut positions: Vec<usize> = conditions.chain(choices).collect();
        positions.sort_unstable();
        positions
    }

    /// The codes the trigger selects at `position`, sorted by bytes: a
    /// condition's value as a list of one, or a choice's codes; `None` when
    /// the trigger does not test the position.
    pub(crate) fn codes_at(&self, position: usize) -> Option<Vec<&[u8]>> {
        let condition = self.conditions.iter().find(|(at, _)| *at == position);
        let condition = condition.map(|(_, value)| vec![value.as_slice()]);
        condition.or_else(|| {
            let (_, codes) = self.choices.iter().find(|(at, _)| *at == position)?;
            Some(codes.iter().map(String::as_bytes).collect())
        })
    }
}

/// One loop of the structure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoopDef {
    /// Name used in the JSON, e.g. `2100`.
    pub name: String,
    /// `None` for a top-level loop.
    pub parent: Option<LoopId>,
    /// What opens the loop. The trigger segment is captured by the loop.
    pub trigger: Trigger,
    /// The named places segments take in the loop, by position, the one its
    /// trigger opens on included. Empty when the loop declares none: it then
    /// holds only its trigger and its end.
    pub occurrences: Vec<OccurrenceDef>,
    /// Whether every instance of the parent holds an instance of the loop.
    pub usage: Usage,
    /// Most instances the loop may have under one parent instance; `None`
    /// for no limit.
    pub max: Option<usize>,
    /// Segment ids the loop holds after its trigger, derived from the
    /// occurrences: each id once, in position order, leaving out the
    /// occurrences the trigger opens on.
    pub segments: Vec<Vec<u8>>,
    /// Segment that is captured and then closes the loop, e.g. `SE`.
    pub end: Option<Vec<u8>>,
    /// How the end segment checks the loop it closes, for envelope loops.
    pub control: Option<Control>,
    /// Loops whose parent is this one, in spec order.
    pub children: Vec<LoopId>,
}

/// What a loop's end segment counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ControlCount {
    /// Every segment from the trigger to the end segment, both included.
    Segments,
    /// The child loop instances opened by their own trigger.
    Children,
}

/// The control elements an envelope loop's trigger and end segment carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Control {
    /// 1-based position of the control number in the trigger, e.g. `ST02`.
    pub opener_element: usize,
    /// 1-based position of the same control number in the end segment, e.g. `SE02`.
    pub closer_element: usize,
    /// 1-based position of the count in the end segment, e.g. `SE01`.
    pub count_element: usize,
    /// What the count counts.
    pub count: ControlCount,
    /// The caller's fields its trigger carries; empty when the spec states none.
    pub fields: EnvelopeFields,
}

impl LoopDef {
    /// Index of the occurrence the loop's trigger opens on, if any.
    pub(crate) fn trigger_occurrence(&self) -> Option<usize> {
        self.occurrences
            .iter()
            .position(|occurrence| occurrence.opens_on(&self.trigger))
    }

    /// Whether the occurrence at 0-based index `at` is the header segment
    /// of an envelope loop.
    pub(crate) fn is_envelope_trigger(&self, at: usize) -> bool {
        self.control.is_some() && self.trigger_occurrence() == Some(at)
    }

    /// The occurrence the loop's trigger opens on, if the loop declares one.
    pub(crate) fn trigger_entry(&self) -> Option<&OccurrenceDef> {
        self.trigger_occurrence()
            .and_then(|at| self.occurrences.get(at))
    }

    /// `true` when the loop holds `id` (as a listed segment or as its end).
    pub fn accepts(&self, id: &[u8]) -> bool {
        self.segments.iter().any(|segment| segment == id) || self.end.as_deref() == Some(id)
    }

    /// Every segment id the loop can capture: its trigger's, the ones it
    /// holds after it and its end's; an id may come more than once.
    pub(crate) fn captured_ids(&self) -> impl Iterator<Item = &[u8]> {
        let held = self.segments.iter().map(Vec::as_slice);
        let trigger = std::iter::once(self.trigger.segment.as_slice());
        trigger.chain(held).chain(self.end.as_deref())
    }
}

impl Spec {
    /// The segment id and 1-based element of every control number and count
    /// of an envelope loop's trigger and end segment.
    pub(crate) fn control_elements(&self) -> Vec<(&[u8], usize)> {
        let mut controls = Vec::new();
        for def in &self.loops {
            let Some(control) = def.control else {
                continue;
            };
            controls.push((def.trigger.segment.as_slice(), control.opener_element));
            if let Some(end) = def.end.as_deref() {
                controls.push((end, control.closer_element));
                controls.push((end, control.count_element));
            }
        }
        controls
    }
}
