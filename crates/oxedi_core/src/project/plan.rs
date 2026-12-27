//! The element checks and syntax rule tests each projector builds once from
//! the spec's segment definitions, with the read marks of the spec's index.

use crate::column::NestedType;
use crate::spec::{ElementDef, IdMap, Reads, SegmentDef, SyntaxRule, SyntaxTest, repetition_type};
use crate::value::ColumnType;

/// One value the check visits: a simple element, or one declared component.
#[derive(Debug, Clone)]
pub(super) struct LeafCheck<'s> {
    /// 1-based component position; `None` for a simple element.
    pub(super) component: Option<usize>,
    pub(super) def: &'s ElementDef,
    /// The column type the definition maps to.
    pub(super) kind: ColumnType,
    /// Whether a column reads it. A value no column reads is validated
    /// without keeping it.
    pub(super) read: bool,
}

impl<'s> LeafCheck<'s> {
    fn new(component: Option<usize>, def: &'s ElementDef, read: bool) -> Self {
        Self {
            component,
            def,
            kind: ColumnType::of(Some(def.kind)),
            read,
        }
    }
}

/// One defined element, with what checking it needs worked out once.
#[derive(Debug, Clone)]
pub(super) struct ElementCheck<'s> {
    pub(super) position: usize,
    pub(super) def: &'s ElementDef,
    /// Highest component position the definition declares; `None` for a
    /// simple element.
    pub(super) composite: Option<usize>,
    /// The element itself when it is simple, else each declared component,
    /// in position order.
    pub(super) leaves: Vec<LeafCheck<'s>>,
    /// What an element that may repeat needs besides; `None` for the others.
    pub(super) repeats: Option<Box<Repeats>>,
}

/// How often an element may repeat, and whether a column reads the list.
#[derive(Debug, Clone)]
pub(super) struct Repeats {
    pub(super) max: usize,
    /// The type of one repetition; `None` when no column reads them.
    pub(super) kept_as: Option<NestedType>,
}

impl Repeats {
    fn of(reads: Reads<'_>, id: &[u8], position: usize, def: &ElementDef) -> Option<Box<Self>> {
        (def.max_repetitions > 1).then(|| {
            Box::new(Self {
                max: def.max_repetitions,
                kept_as: (reads.is_read(id, position, None))
                    .then(|| repetition_type(id, position, def)),
            })
        })
    }
}

impl<'s> ElementCheck<'s> {
    /// The check of the element at `position` of segment `id`, whose leaves
    /// are marked read from the projector's indexes.
    pub(super) fn new(reads: Reads<'_>, id: &[u8], position: usize, def: &'s ElementDef) -> Self {
        let repeats = Repeats::of(reads, id, position, def);
        // The list of a repeating element is built apart from its checks.
        let read = |component| repeats.is_none() && reads.is_read(id, position, component);
        let leaves = if def.composite.is_empty() {
            vec![LeafCheck::new(None, def, read(None))]
        } else {
            def.composite
                .iter()
                .map(|(&at, part)| LeafCheck::new(Some(at), part, read(Some(at))))
                .collect()
        };
        Self {
            position,
            def,
            composite: def.composite.keys().next_back().copied(),
            leaves,
            repeats,
        }
    }
}

/// One syntax rule of a segment, with its masks worked out once.
#[derive(Debug, Clone)]
pub(super) struct RuleCheck<'s> {
    pub(super) rule: &'s SyntaxRule,
    pub(super) test: SyntaxTest,
}

/// What checking one segment id needs: its defined elements, by position,
/// and its syntax rules, empty for a segment that has none.
#[derive(Debug, Clone, Default)]
pub(super) struct SegmentCheck<'s> {
    pub(super) elements: Vec<ElementCheck<'s>>,
    /// Whether any of the elements may repeat.
    pub(super) repeats: bool,
    pub(super) rules: Vec<RuleCheck<'s>>,
}

impl<'s> SegmentCheck<'s> {
    /// The checks of segment `id`, defined by `def`.
    pub(super) fn new(reads: Reads<'_>, id: &[u8], def: &'s SegmentDef) -> Self {
        Self {
            repeats: def.elements.values().any(|def| def.max_repetitions > 1),
            elements: def
                .elements
                .iter()
                .map(|(&position, element)| ElementCheck::new(reads, id, position, element))
                .collect(),
            rules: def
                .syntax
                .iter()
                .map(|rule| RuleCheck {
                    rule,
                    test: rule.test(),
                })
                .collect(),
        }
    }
}

/// The checks of every segment id.
#[derive(Debug, Clone, Default)]
pub(super) struct Checks<'s> {
    by_id: IdMap<SegmentCheck<'s>>,
    /// The checks of a segment the spec does not define: none.
    undefined: SegmentCheck<'s>,
}

impl<'s> Checks<'s> {
    /// The checks of segment `id`; none when the spec does not define it.
    pub(super) fn get(&self, id: &[u8]) -> &SegmentCheck<'s> {
        self.by_id.get(id).unwrap_or(&self.undefined)
    }

    /// Sets the checks of segment `id`, made by `make`, when it has none yet.
    pub(super) fn insert_with(&mut self, id: &[u8], make: impl FnOnce() -> SegmentCheck<'s>) {
        self.by_id.entry_or_insert_with(id, make);
    }
}
