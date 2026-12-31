// codechi:test zit
//! `Brackets::index_at`.

use super::brackets_tests::pairs;

// Fork dart-local-scope.ts:520-524: a bracket exactly at the offset, or none.
#[test]
fn zut_index_at_needs_a_bracket_there() {
    let b = pairs();
    assert_eq!(b.index_at(3), Some(1));
    assert_eq!(b.index_at(4), None);
}
