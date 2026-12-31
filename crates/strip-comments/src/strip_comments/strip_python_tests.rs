// codechi:test zut
//! Python: `#` comments and triple-quoted strings.

use super::strip_python::strip_python;

#[test]
fn a_hash_in_a_string_stays_and_a_comment_goes() {
    assert_eq!(strip_python("a = '#x' # y\n"), "a = '#x'    \n");
}

#[test]
fn triple_quotes_of_either_kind_are_blanked_with_their_newlines_kept() {
    assert_eq!(strip_python("\"\"\"a\nb\"\"\"c"), "    \n    c");
    assert_eq!(strip_python("'''a'''"), "       ");
}

#[test]
fn an_escaped_quote_does_not_close_a_triple_string() {
    assert_eq!(strip_python("\"\"\"a\\\"\"\"b\"\"\"c"), "            c");
}

#[test]
fn an_unclosed_triple_string_runs_to_the_end() {
    assert_eq!(strip_python("x\n'''abc"), "x\n      ");
}
