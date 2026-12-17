// codechi:test zit
//! `Brackets::first_from`.

use super::brackets_tests::pairs;

// Fork dart-local-scope.ts:508-518: the first bracket at or after an offset.
#[test]
fn zut_first_from_finds_the_next_bracket() {
    let b = pairs();
    assert_eq!(b.first_from(0), 0);
    assert_eq!(b.first_from(3), 1);
    assert_eq!(b.first_from(4), 2);
    assert_eq!(b.first_from(7), 4);
}
