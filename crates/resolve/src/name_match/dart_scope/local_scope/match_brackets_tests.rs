// codechi:test zut
//! `match_brackets` pairs the brackets of the code.

use super::match_brackets::match_brackets;

// Fork dart-local-scope.ts:475-506: nested pairs, each with the open bracket around it.
#[test]
fn zut_pairs_nested_brackets() {
    let b = match_brackets(b"a(b[c])");
    assert_eq!(b.at, [1, 3, 5, 6]);
    assert_eq!(b.partner, [Some(3), Some(2), Some(1), Some(0)]);
    assert_eq!(b.parent, [None, Some(0), Some(0), None]);
}

// Fork dart-local-scope.ts:489-497: a close with no open of its kind stays unpaired.
#[test]
fn zut_stray_close_is_unpaired() {
    let b = match_brackets(b"(]");
    assert_eq!(b.partner, [None, None]);
    assert_eq!(b.parent, [None, Some(0)]);
}

// Fork dart-local-scope.ts:498-501: a close pairs past an open of another kind, which stays unpaired.
#[test]
fn zut_skipped_open_is_unpaired() {
    let b = match_brackets(b"{(}");
    assert_eq!(b.partner, [Some(2), None, Some(0)]);
    assert_eq!(b.parent, [None, Some(0), None]);
}
