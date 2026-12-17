// codechi:test zit
//! `Brackets::innermost`.

use super::brackets_tests::pairs;

// Fork dart-local-scope.ts:526-532: an open bracket before the offset, or the one around a closed pair.
#[test]
fn zut_innermost_open_bracket_around_an_offset() {
    let code = b"a(b[c])";
    let b = pairs();
    assert_eq!(b.innermost(code, 4), Some(1));
    assert_eq!(b.innermost(code, 6), Some(0));
    assert_eq!(b.innermost(code, 0), None);
    assert_eq!(b.innermost(code, 7), None);
}
