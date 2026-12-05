//! Reading a written syntax rule.

use crate::spec::{SyntaxKind, SyntaxRule};
use crate::spec_load::{SyntaxRuleError, read_syntax_rule};

#[test]
fn a_rule_of_each_kind_is_read() {
    let cases = [
        ("P0304", SyntaxKind::Paired, vec![3, 4]),
        ("R0203", SyntaxKind::Required, vec![2, 3]),
        ("E0607", SyntaxKind::Exclusion, vec![6, 7]),
        ("C0102", SyntaxKind::Conditional, vec![1, 2]),
        ("L010203", SyntaxKind::ListConditional, vec![1, 2, 3]),
        ("C0201", SyntaxKind::Conditional, vec![2, 1]),
        ("P0199", SyntaxKind::Paired, vec![1, 99]),
    ];
    for (text, kind, positions) in cases {
        assert_eq!(
            read_syntax_rule(text),
            Ok(SyntaxRule { kind, positions }),
            "{text:?}"
        );
    }
}

#[test]
fn a_badly_written_rule_is_refused() {
    let cases = [
        ("p0304", SyntaxRuleError::UnknownKind { letter: Some('p') }),
        ("X0304", SyntaxRuleError::UnknownKind { letter: Some('X') }),
        ("", SyntaxRuleError::UnknownKind { letter: None }),
        ("P03", SyntaxRuleError::TooFewPositions { count: 1 }),
        ("P", SyntaxRuleError::TooFewPositions { count: 0 }),
        ("P030", SyntaxRuleError::UnreadablePositions),
        ("P0003", SyntaxRuleError::UnreadablePositions),
        ("P03 04", SyntaxRuleError::UnreadablePositions),
        ("P03é4", SyntaxRuleError::UnreadablePositions),
        ("P0303", SyntaxRuleError::RepeatedPosition { position: 3 }),
        ("P030403", SyntaxRuleError::RepeatedPosition { position: 3 }),
    ];
    for (text, reason) in cases {
        assert_eq!(read_syntax_rule(text), Err(reason), "{text:?}");
    }
}
