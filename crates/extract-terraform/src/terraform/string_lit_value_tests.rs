// codechi:test rit
use super::string_lit_value;
use super::test_support::*;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn a_string_literal_gives_its_text_without_quotes() {
    let source = "x = \"us-east-1\"\n";
    assert_eq!(with_first(source, "string_lit", |lit| string_lit_value(lit, &WalkSource::utf8(source))), "us-east-1");
}

#[test]
fn an_empty_string_literal_gives_the_empty_string() {
    let source = "x = \"\"\n";
    assert_eq!(with_first(source, "string_lit", |lit| string_lit_value(lit, &WalkSource::utf8(source))), "");
}
