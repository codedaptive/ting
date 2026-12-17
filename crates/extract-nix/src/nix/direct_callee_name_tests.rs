// codechi:test rit
use super::direct_callee_name;
use super::test_support::{with_first, with_node};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn the_outer_apply_of_a_curried_import_names_the_inner_apply_text() {
    let source = "import ./x.nix {}";
    with_first(source, "apply_expression", |node| {
        assert_eq!(direct_callee_name(node, &WalkSource::utf8(source)).as_deref(), Some("import ./x.nix"));
    });
}

#[test]
fn the_inner_apply_names_import() {
    let source = "import ./x.nix {}";
    with_node(source, "apply_expression", "import ./x.nix", |outer| {
        let inner = outer.child_by_field_name("function").unwrap();
        assert_eq!(direct_callee_name(inner, &WalkSource::utf8(source)).as_deref(), Some("import"));
    });
}

#[test]
fn a_select_function_is_named_as_written() {
    let source = "builtins.import ./dir";
    with_first(source, "apply_expression", |node| {
        assert_eq!(direct_callee_name(node, &WalkSource::utf8(source)).as_deref(), Some("builtins.import"));
    });
}
