// codechi:test rit
use super::find_string_lit;
use super::string_lit_value;
use super::test_support::*;
use ::extract_base::tree_sitter::WalkSource;

fn first_string(source: &str) -> Option<String> {
    with_first(source, "expression", |expr| find_string_lit(expr).map(|lit| string_lit_value(lit, &WalkSource::utf8(source))))
}

#[test]
fn the_shallowest_string_literal_under_an_expression_is_found() {
    assert_eq!(first_string("x = \"./a\"\n").as_deref(), Some("./a"));
    assert_eq!(first_string("x = [[\"deep\"], \"shallow\"]\n").as_deref(), Some("shallow"));
}

#[test]
fn an_expression_without_a_string_literal_has_none() {
    assert_eq!(first_string("x = var.a\n"), None);
    assert_eq!(first_string("x = \"${var.a}\"\n"), None);
}
