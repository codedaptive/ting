// codechi:test zut
//! `trim_space` is the fork's `trim()` on the blanked code.

use super::trim_space::trim_space;

// Fork dart-local-scope.ts:259,305: outer blanks go, inner ones stay.
#[test]
fn zut_trims_both_ends() {
    assert_eq!(trim_space(b" \tab c \n"), b"ab c");
}

// Fork dart-local-scope.ts:283,291: an item of blanks trims to nothing.
#[test]
fn zut_blank_text_trims_to_nothing() {
    assert_eq!(trim_space(b"  \x0b "), b"");
}
