//! The syntax rule kinds and their letters.

use crate::spec::SyntaxKind;

#[test]
fn every_kind_has_its_letter() {
    assert_eq!(
        SyntaxKind::ALL.map(SyntaxKind::letter),
        ['P', 'R', 'E', 'C', 'L']
    );
}
