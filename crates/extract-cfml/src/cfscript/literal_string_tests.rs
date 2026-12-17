// codechi:test rit
//! Literal strings name files and components; strings built at runtime name nothing.

use super::literal_string;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_literal_string_reads_a_plain_string_without_quotes() {
    let got = with_first("include \" a/b.cfm \";", "string", |n, s| literal_string(Some(n), &WalkSource::utf8(s)));
    assert_eq!(got.as_deref(), Some("a/b.cfm"));
    let got = with_first("include 'x.cfm';", "string", |n, s| literal_string(Some(n), &WalkSource::utf8(s)));
    assert_eq!(got.as_deref(), Some("x.cfm"));
}

#[test]
fn zut_literal_string_refuses_hash_built_empty_and_non_string_nodes() {
    assert_eq!(with_first("include \"#dir#/x.cfm\";", "string", |n, s| literal_string(Some(n), &WalkSource::utf8(s))), None);
    assert_eq!(with_first("include \"\";", "string", |n, s| literal_string(Some(n), &WalkSource::utf8(s))), None);
    assert_eq!(with_first("x = 1;", "number", |n, s| literal_string(Some(n), &WalkSource::utf8(s))), None);
    assert_eq!(literal_string(None, &WalkSource::utf8("")), None);
}
