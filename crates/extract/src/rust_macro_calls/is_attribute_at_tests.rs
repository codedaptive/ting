// codechi:test zit
//! Tests for `is_attribute_at`.

use super::{group_rust_tokens, is_attribute_at, lex_rust_tokens};

fn attribute_flags(source: &str) -> Vec<bool> {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    (0..tree.len())
        .map(|at| is_attribute_at(source, &tree, at))
        .collect()
}

#[test]
fn marks_outer_and_inner_attribute_groups_only() {
    assert_eq!(
        attribute_flags("#[a] #![b]"),
        [false, true, false, false, true]
    );
}

#[test]
fn leaves_index_groups_and_attribute_shaped_parens_alone() {
    assert_eq!(
        attribute_flags("x[0] #(a) ![b]"),
        [false, false, false, false, false, false]
    );
}
