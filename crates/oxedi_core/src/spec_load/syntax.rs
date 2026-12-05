//! A segment's syntax rules: each is read from its written form.

use std::collections::BTreeSet;

use crate::spec::{SyntaxKind, SyntaxRule};

/// Why a syntax rule was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyntaxRuleError {
    /// The rule does not start with one of the kind letters.
    UnknownKind {
        /// The first character as written; `None` when the rule is empty.
        letter: Option<char>,
    },
    /// What follows the letter is not a run of two-digit positions, each from
    /// `01` to `99`.
    UnreadablePositions,
    /// A rule relates at least two positions.
    TooFewPositions {
        /// How many positions the rule names.
        count: usize,
    },
    /// A position is written more than once in the rule.
    RepeatedPosition {
        /// The repeated 1-based position.
        position: usize,
    },
}

impl std::error::Error for SyntaxRuleError {}

/// Reads one written rule, such as `P0304`, into its kind and positions.
pub fn read_syntax_rule(text: &str) -> Result<SyntaxRule, SyntaxRuleError> {
    let (kind, digits) = split_kind(text)?;
    let positions = read_positions(digits)?;
    check_form(&positions)?;
    Ok(SyntaxRule { kind, positions })
}

/// Splits the kind letter from the digits after it.
fn split_kind(text: &str) -> Result<(SyntaxKind, &str), SyntaxRuleError> {
    let mut chars = text.chars();
    let letter = chars.next();
    let kind = letter
        .and_then(|letter| {
            SyntaxKind::ALL
                .into_iter()
                .find(|kind| kind.letter() == letter)
        })
        .ok_or(SyntaxRuleError::UnknownKind { letter })?;
    Ok((kind, chars.as_str()))
}

/// Reads `digits` as positions of exactly two ASCII digits each, `01` to `99`.
fn read_positions(digits: &str) -> Result<Vec<usize>, SyntaxRuleError> {
    let (pairs, rest) = digits.as_bytes().as_chunks::<2>();
    if !rest.is_empty() {
        return Err(SyntaxRuleError::UnreadablePositions);
    }
    pairs
        .iter()
        .map(|[tens, ones]| position_of(*tens, *ones))
        .collect::<Option<_>>()
        .ok_or(SyntaxRuleError::UnreadablePositions)
}

/// The position two digit bytes write; `None` for a non-digit or for `00`.
fn position_of(tens: u8, ones: u8) -> Option<usize> {
    let digit = |byte: u8| byte.checked_sub(b'0').filter(|digit| *digit <= 9);
    let position = usize::from(digit(tens)?) * 10 + usize::from(digit(ones)?);
    (position >= 1).then_some(position)
}

/// Checks the count and that no position is written twice.
fn check_form(positions: &[usize]) -> Result<(), SyntaxRuleError> {
    if positions.len() < 2 {
        return Err(SyntaxRuleError::TooFewPositions {
            count: positions.len(),
        });
    }
    let mut seen = BTreeSet::new();
    match positions.iter().find(|&&position| !seen.insert(position)) {
        Some(&position) => Err(SyntaxRuleError::RepeatedPosition { position }),
        None => Ok(()),
    }
}
