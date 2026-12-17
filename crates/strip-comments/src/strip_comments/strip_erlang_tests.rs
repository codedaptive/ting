// codechi:test zut
//! Erlang: `%` comments, kept quoted atoms and strings, `$` character literals.

use super::strip_erlang::strip_erlang;

#[test]
fn a_comment_goes_and_atoms_strings_and_characters_stay() {
    assert_eq!(
        strip_erlang("f('a%b', \"c%d\", $%) % e"),
        "f('a%b', \"c%d\", $%)    "
    );
}

#[test]
fn an_escaped_character_literal_takes_two_bytes() {
    assert_eq!(strip_erlang("$\\n % c"), "$\\n    ");
}

#[test]
fn a_quoted_atom_spans_lines() {
    assert_eq!(strip_erlang("'a\n% b' % c"), "'a\n% b'    ");
}
