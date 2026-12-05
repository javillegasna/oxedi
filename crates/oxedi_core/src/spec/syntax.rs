//! The syntax rules of a segment: how the presence of its elements relates.

/// The kind of a syntax rule, written as one letter in a spec.
///
/// An element is present when the segment holds a non-empty value at its
/// position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SyntaxKind {
    /// `P`: if any of the positions is present, all are.
    Paired,
    /// `R`: at least one of the positions is present.
    Required,
    /// `E`: at most one of the positions is present.
    Exclusion,
    /// `C`: if the first position is present, every other is.
    Conditional,
    /// `L`: if the first position is present, at least one of the others is.
    ListConditional,
}

impl SyntaxKind {
    /// Every kind, in the order of the letters `P`, `R`, `E`, `C`, `L`.
    pub const ALL: [SyntaxKind; 5] = [
        SyntaxKind::Paired,
        SyntaxKind::Required,
        SyntaxKind::Exclusion,
        SyntaxKind::Conditional,
        SyntaxKind::ListConditional,
    ];

    /// The letter a spec writes the kind as.
    pub fn letter(self) -> char {
        match self {
            SyntaxKind::Paired => 'P',
            SyntaxKind::Required => 'R',
            SyntaxKind::Exclusion => 'E',
            SyntaxKind::Conditional => 'C',
            SyntaxKind::ListConditional => 'L',
        }
    }
}

/// One syntax rule of a segment: a kind over element positions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyntaxRule {
    /// What the rule requires of the positions.
    pub kind: SyntaxKind,
    /// 1-based element positions, in the order the spec writes them. For
    /// `C` and `L` the first is the condition.
    pub positions: Vec<usize>,
}

/// A set of element positions, 1 to 99, one bit each.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PositionSet(u128);

impl PositionSet {
    /// The largest position a set holds.
    const MAX: usize = 99;

    /// The set with `position` added; `None` for a position outside 1 to 99.
    pub fn with(self, position: usize) -> Option<PositionSet> {
        if !(1..=Self::MAX).contains(&position) {
            return None;
        }
        1u128
            .checked_shl(u32::try_from(position).ok()?)
            .map(|bit| PositionSet(self.0 | bit))
    }

    /// Whether `position` is in the set.
    pub fn holds(self, position: usize) -> bool {
        PositionSet::default()
            .with(position)
            .is_some_and(|bit| self.0 & bit.0 != 0)
    }

    /// Whether the set holds no position.
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// A syntax rule as masks, so a segment is tested with bit operations only.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SyntaxTest {
    /// What the rule requires.
    pub kind: SyntaxKind,
    /// Every position the rule names.
    pub all: PositionSet,
    /// The condition of a `C` or `L` rule; empty for the other kinds.
    pub first: PositionSet,
}

impl SyntaxRule {
    /// The rule as masks. The positions come from a loaded spec, which
    /// refuses any outside 1 to 99; one outside that range is left out of
    /// the masks, as no segment can present it.
    pub fn test(&self) -> SyntaxTest {
        let set = |positions: &[usize]| {
            positions
                .iter()
                .fold(PositionSet::default(), |set, &position| {
                    set.with(position).unwrap_or(set)
                })
        };
        let first = match self.kind {
            SyntaxKind::Conditional | SyntaxKind::ListConditional => {
                set(self.positions.get(..1).unwrap_or_default())
            }
            _ => PositionSet::default(),
        };
        SyntaxTest {
            kind: self.kind,
            all: set(&self.positions),
            first,
        }
    }

    /// The positions to name for a broken rule: the absent ones the rule
    /// needs (`P`, `C`), the present ones that clash (`E`), none for `R` and
    /// `L`, whose fault is the whole list.
    pub fn at_fault(&self, present: PositionSet) -> Vec<usize> {
        let absent = match self.kind {
            SyntaxKind::Paired | SyntaxKind::Conditional => true,
            SyntaxKind::Exclusion => false,
            SyntaxKind::Required | SyntaxKind::ListConditional => return Vec::new(),
        };
        self.positions
            .iter()
            .copied()
            .filter(|&position| present.holds(position) != absent)
            .collect()
    }
}

impl SyntaxTest {
    /// Whether the elements `present` break the rule.
    pub fn broken_by(&self, present: PositionSet) -> bool {
        let named = present.0 & self.all.0;
        match self.kind {
            SyntaxKind::Paired => named != 0 && named != self.all.0,
            SyntaxKind::Required => named == 0,
            SyntaxKind::Exclusion => named & named.wrapping_sub(1) != 0,
            SyntaxKind::Conditional | SyntaxKind::ListConditional => {
                named & self.first.0 != 0 && self.condition_unmet(named)
            }
        }
    }

    /// For a `C` or `L` rule whose condition is present: what it requires
    /// of the other positions is not there. `named` holds the present
    /// positions of the rule.
    fn condition_unmet(&self, named: u128) -> bool {
        match self.kind {
            SyntaxKind::ListConditional => named & !self.first.0 == 0,
            _ => named != self.all.0,
        }
    }
}
