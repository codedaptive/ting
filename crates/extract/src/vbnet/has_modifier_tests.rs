// codechi:test rit
use super::has_modifier;
use super::test_support::{first_of_kind, with_tree};
use ::extract_base::tree_sitter::WalkSource;

const SOURCE: &str = "Class C\n    PUBLIC shared ReadOnly SharedCache As Integer\nEnd Class\n";

fn has(keyword: &str) -> bool {
    let mut found = false;
    with_tree(SOURCE, |root| found = has_modifier(first_of_kind(root, "field_declaration"), &WalkSource::utf8(SOURCE), keyword));
    found
}

#[test]
fn zut_modifiers_match_in_any_case() {
    assert!(has("Public"));
    assert!(has("SHARED"));
    assert!(has("readonly"));
}

#[test]
fn zut_a_name_that_starts_with_a_modifier_is_not_one() {
    assert!(!has("Private"));
    assert!(!has("SharedCache"));
    assert!(!has("Share"));
}
