//! The copies of a loop under several parents, found from any of them.

use crate::spec::LoopId;
use crate::spec::test_support::two_parents;

#[test]
fn copies_are_found_from_any_copy() {
    let spec = two_parents();
    let copies = |id| spec.copies(id).collect::<Vec<_>>();
    assert_eq!(copies(LoopId(4)), [LoopId(3), LoopId(4)]);
    assert_eq!(copies(LoopId(3)), [LoopId(3), LoopId(4)]);
    assert_eq!(spec.first_copy(LoopId(6)), LoopId(5));
    assert_eq!(copies(LoopId(7)), [LoopId(7)]);
}
