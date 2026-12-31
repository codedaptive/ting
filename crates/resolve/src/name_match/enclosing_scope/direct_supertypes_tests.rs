// codechi:test zut
use super::direct_supertypes::direct_supertypes;

fn names(all: &[&str]) -> Vec<String> {
    all.iter().map(|s| (*s).to_owned()).collect()
}

// Fork name-matcher.ts:14460-14467.
#[test]
fn zut_header_order_and_filter() {
    let all = names(&["C", "Other", "B"]);
    assert_eq!(direct_supertypes(all, Some(" class A(B, C):")), names(&["B", "C"]));
}

#[test]
fn zut_without_header_keeps_all() {
    assert_eq!(direct_supertypes(names(&["C", "B"]), None), names(&["C", "B"]));
}

#[test]
fn zut_partial_word_is_not_named() {
    assert!(direct_supertypes(names(&["Base"]), Some(" class A extends BaseX ")).is_empty());
}
