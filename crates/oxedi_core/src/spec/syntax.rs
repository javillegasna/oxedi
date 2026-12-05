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
