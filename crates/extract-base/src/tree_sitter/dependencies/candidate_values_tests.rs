// codechi:test zit
use super::{
    candidate_values,
    test_support::{find, with_tree},
    CaptureMode,
};
use crate::tree_sitter::WalkSource;
#[test]
fn parameter_storage_and_destructuring_do_not_capture_aliases() {
    with_tree("typescript", "obj.cb = cb; const { x } = cb;", |root| {
        assert!(candidate_values(
            find(root, "assignment_expression"),
            CaptureMode::Rhs,
            Some("right"),
            &WalkSource::utf8("obj.cb = cb; const { x } = cb;")
        )
        .is_empty());
        assert!(candidate_values(
            find(root, "variable_declarator"),
            CaptureMode::Varinit,
            Some("value"),
            &WalkSource::utf8("obj.cb = cb; const { x } = cb;")
        )
        .is_empty());
    });
}

/// The rhs texts a Lua `assignment_statement` (Rhs mode, no field) captures in `source`.
fn lua_rhs_texts(source: &str) -> Vec<String> {
    with_tree("lua", source, |root| {
        candidate_values(find(root, "assignment_statement"), CaptureMode::Rhs, None, &WalkSource::utf8(source))
            .into_iter()
            .map(|n| source[n.byte_range()].to_string())
            .collect()
    })
}

// A non-ASCII char like `é` separates the tail in the fork and here, so the tail of `t.préfixe` is `fixe`.
#[test]
fn zut_rhs_tail_after_multibyte_separator_equal_to_the_rhs_captures_nothing() {
    assert!(lua_rhs_texts("t.préfixe = fixe").is_empty());
}

#[test]
fn zut_rhs_tail_after_multibyte_separator_other_rhs_is_captured() {
    assert_eq!(lua_rhs_texts("t.préfixe = other"), ["other"]);
    assert_eq!(lua_rhs_texts("local préfixe = \"café\""), ["\"café\""]);
}
