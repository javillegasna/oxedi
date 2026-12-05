//! The text of a syntax rule that was rejected.

use std::fmt;

use crate::spec::SyntaxKind;
use crate::spec_load::SyntaxRuleError;

impl fmt::Display for SyntaxRuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SyntaxRuleError::UnknownKind { letter } => write_unknown_kind(f, *letter),
            SyntaxRuleError::UnreadablePositions => {
                write!(f, "the positions are not two digits each, from 01 to 99")
            }
            SyntaxRuleError::TooFewPositions { count: 1 } => {
                write!(f, "it names 1 position and needs at least 2")
            }
            SyntaxRuleError::TooFewPositions { count } => {
                write!(f, "it names {count} positions and needs at least 2")
            }
            SyntaxRuleError::RepeatedPosition { position } => {
                write!(f, "position {position} is written twice")
            }
            SyntaxRuleError::UndefinedElement { position } => {
                write!(f, "the segment defines no element {position}")
            }
            SyntaxRuleError::DuplicateRule => write!(f, "the rule is already in the list"),
        }
    }
}

/// The kind letter a rule starts with, or that the rule is empty.
fn write_unknown_kind(f: &mut fmt::Formatter<'_>, letter: Option<char>) -> fmt::Result {
    let Some(letter) = letter else {
        return write!(f, "the rule is empty");
    };
    // The letter is input: escaped, so a quote, a space or a control
    // character stays readable between the quotes.
    write!(f, "the kind \"{}\" is not one of ", letter.escape_debug())?;
    for (index, kind) in SyntaxKind::ALL.iter().enumerate() {
        let separator = if index == 0 { "" } else { ", " };
        write!(f, "{separator}{}", kind.letter())?;
    }
    Ok(())
}
