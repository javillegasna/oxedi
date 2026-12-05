//! The text of a syntax rule a written segment cannot keep: which of its
//! elements nothing writes, and what to change about it.

use std::fmt;

use crate::problem::text::{Elements, RuleName};
use crate::spec::SyntaxKind;

/// A syntax rule of a written segment and its positions without a column or
/// a code.
pub(super) struct Unkept<'a> {
    pub(super) segment: &'a [u8],
    pub(super) kind: SyntaxKind,
    pub(super) positions: &'a [usize],
    pub(super) without_source: &'a [usize],
}

impl<'a> Unkept<'a> {
    /// The rule as the spec writes it, `P0304`.
    pub(super) fn name(&self) -> RuleName<'a> {
        RuleName {
            kind: self.kind,
            positions: self.positions,
        }
    }

    fn elements(&self, positions: &'a [usize]) -> Elements<'a> {
        Elements {
            segment_id: self.segment,
            positions,
        }
    }

    /// Whether the rule asks for one of several positions (`R`, `L`) rather
    /// than for each of them.
    fn wants_one_of_several(&self) -> bool {
        matches!(
            self.kind,
            SyntaxKind::Required | SyntaxKind::ListConditional
        ) && self.without_source.len() > 1
    }

    /// The columns that would fix the rule: `a column for one of AA02 and
    /// AA03` when any of several does, else one per element without a source.
    fn wanted(&self) -> String {
        let elements = self.elements(self.without_source);
        match self.without_source.len() {
            1 => format!("a column for {elements}"),
            _ if self.wants_one_of_several() => format!("a column for one of {elements}"),
            _ => format!("columns for {elements}"),
        }
    }

    /// What to change in the spec so the rule can hold.
    pub(super) fn remedy(&self) -> String {
        let add = format!("add {}", self.wanted());
        let written: Vec<usize> = self
            .positions
            .iter()
            .copied()
            .filter(|position| !self.without_source.contains(position))
            .collect();
        match self.kind {
            SyntaxKind::Required => add,
            SyntaxKind::Paired if self.positions.len() == 2 => {
                format!("{add}, or remove the column or code that writes its partner")
            }
            SyntaxKind::Paired => format!("{add}, or remove {}", self.writers(&written)),
            SyntaxKind::Conditional | SyntaxKind::ListConditional => {
                let condition = self.positions.get(..1).unwrap_or_default();
                format!("{add}, or remove {}", self.writers(condition))
            }
            SyntaxKind::Exclusion => {
                format!("remove all but one of {}", self.writers(self.positions))
            }
        }
    }

    /// `the column or code that writes AA03`, or `the columns or codes that
    /// write AA03 and AA05`: a code the guide fixes writes an element as a
    /// column does.
    fn writers(&self, positions: &[usize]) -> String {
        let elements = Elements {
            segment_id: self.segment,
            positions,
        };
        match positions.len() {
            1 => format!("the column or code that writes {elements}"),
            _ => format!("the columns or codes that write {elements}"),
        }
    }
}

/// Which elements have no column and no code: `AA04 has no column and no
/// code to write`, or `none of AA02 and AA03 has a column or a code to write`
/// when the rule needs only one of them.
impl fmt::Display for Unkept<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let elements = self.elements(self.without_source);
        if self.wants_one_of_several() {
            return write!(f, "none of {elements} has a column or a code to write");
        }
        let verb = if self.without_source.len() == 1 {
            "has"
        } else {
            "have"
        };
        write!(f, "{elements} {verb} no column and no code to write")
    }
}

/// The table that writes an occurrence, as a relative clause: `which table
/// "t" writes`, or `which no table writes`.
pub(super) struct WhichWrites<'a>(pub(super) Option<&'a str>);

impl fmt::Display for WhichWrites<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(table) => write!(f, "which table {table:?} writes"),
            None => f.write_str("which no table writes"),
        }
    }
}
