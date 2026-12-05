//! The syntax rule kinds, their letters, position sets and the test of a rule.

use crate::spec::{PositionSet, SyntaxKind, SyntaxRule};

#[test]
fn every_kind_has_its_letter() {
    assert_eq!(
        SyntaxKind::ALL.map(SyntaxKind::letter),
        ['P', 'R', 'E', 'C', 'L']
    );
}

fn rule(kind: SyntaxKind, positions: &[usize]) -> SyntaxRule {
    SyntaxRule {
        kind,
        positions: positions.to_vec(),
    }
}

fn present(positions: &[usize]) -> PositionSet {
    positions.iter().fold(PositionSet::default(), |set, &p| {
        set.with(p).expect("a position from 1 to 99")
    })
}

#[test]
fn a_position_set_holds_positions_one_to_ninety_nine_only() {
    let set = present(&[1, 99]);
    assert!(set.holds(1) && set.holds(99) && !set.holds(2));
    assert!(PositionSet::default().is_empty() && !set.is_empty());
    assert_eq!(set.with(0), None);
    assert_eq!(set.with(100), None);
    assert!(!set.holds(0) && !set.holds(100));
}

#[test]
fn each_kind_is_broken_exactly_when_its_meaning_says() {
    use SyntaxKind::*;
    // (rule, present positions, broken)
    type Case<'a> = (SyntaxRule, &'a [usize], bool);
    let cases: [Case; 24] = [
        (rule(Paired, &[3, 4]), &[], false),
        (rule(Paired, &[3, 4]), &[3], true),
        (rule(Paired, &[3, 4]), &[4], true),
        (rule(Paired, &[3, 4]), &[3, 4], false),
        (rule(Paired, &[3, 4]), &[9], false),
        (rule(Paired, &[3, 4, 5]), &[3, 5], true),
        (rule(Required, &[2, 3]), &[], true),
        (rule(Required, &[2, 3]), &[9], true),
        (rule(Required, &[2, 3]), &[3], false),
        (rule(Required, &[2, 3]), &[2, 3], false),
        (rule(Exclusion, &[2, 7]), &[], false),
        (rule(Exclusion, &[2, 7]), &[7], false),
        (rule(Exclusion, &[2, 7]), &[2, 7], true),
        (rule(Exclusion, &[2, 7]), &[2, 9], false),
        (rule(Conditional, &[11, 10]), &[], false),
        (rule(Conditional, &[11, 10]), &[10], false),
        (rule(Conditional, &[11, 10]), &[11], true),
        (rule(Conditional, &[11, 10]), &[10, 11], false),
        (rule(Conditional, &[11, 10, 9]), &[11, 10], true),
        (rule(ListConditional, &[5, 6, 7]), &[], false),
        (rule(ListConditional, &[5, 6, 7]), &[6], false),
        (rule(ListConditional, &[5, 6, 7]), &[5], true),
        (rule(ListConditional, &[5, 6, 7]), &[5, 7], false),
        (rule(ListConditional, &[5, 6, 7]), &[5, 6, 7], false),
    ];
    for (rule, positions, broken) in cases {
        assert_eq!(
            rule.test().broken_by(present(positions)),
            broken,
            "{:?} with {positions:?} present",
            rule
        );
    }
}

#[test]
fn the_positions_at_fault_are_named() {
    use SyntaxKind::*;
    assert_eq!(rule(Paired, &[3, 4, 5]).at_fault(present(&[3])), [4, 5]);
    assert_eq!(rule(Exclusion, &[2, 7]).at_fault(present(&[2, 7])), [2, 7]);
    assert_eq!(rule(Conditional, &[11, 10]).at_fault(present(&[11])), [10]);
    assert_eq!(
        rule(Required, &[2, 3]).at_fault(present(&[])),
        Vec::<usize>::new()
    );
    assert_eq!(
        rule(ListConditional, &[5, 6, 7]).at_fault(present(&[5])),
        Vec::<usize>::new()
    );
}
