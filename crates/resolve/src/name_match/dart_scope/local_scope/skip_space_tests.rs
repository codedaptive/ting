// codechi:test zut
//! `skip_space` finds the first non-blank offset.

use super::skip_space::skip_space;

// Fork dart-local-scope.ts:433-436: blanks and tabs are skipped.
#[test]
fn zut_skips_blanks_to_the_next_character() {
    assert_eq!(skip_space(b"a  \t b", 1), 5);
    assert_eq!(skip_space(b"a  \t b", 0), 0);
}

// Fork dart-local-scope.ts:433-436: the end of the code when only blanks follow, or past it.
#[test]
fn zut_stops_at_the_end() {
    assert_eq!(skip_space(b"a  ", 1), 3);
    assert_eq!(skip_space(b"ab", 5), 5);
}
