// codechi:test rit
use super::static_import_path;
use super::test_support::with_first;
use ::extract_base::tree_sitter::WalkSource;

fn argument_path(source: &str) -> Option<String> {
    with_first(source, "apply_expression", |node| {
        static_import_path(node.child_by_field_name("argument").unwrap(), &WalkSource::utf8(source))
    })
}

#[test]
fn a_path_inside_parentheses_is_read() {
    assert_eq!(argument_path("import ((./x.nix))").as_deref(), Some("./x.nix"));
}

#[test]
fn a_quoted_path_loses_its_quotes() {
    assert_eq!(argument_path("import \"./y.nix\"").as_deref(), Some("./y.nix"));
    assert_eq!(argument_path("import ''./z.nix''"), None);
}

#[test]
fn search_paths_and_variables_are_not_static() {
    assert_eq!(argument_path("import <nixpkgs>"), None);
    assert_eq!(argument_path("import selectedPath"), None);
    assert_eq!(argument_path("import sources.nixpkgs"), None);
}
