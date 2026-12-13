use extract_base::tree_sitter::WalkSource;
use extract_nix_imports::static_import_path;

fn argument_path(source: &str) -> Option<String> {
    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&tree_sitter_nix::LANGUAGE.into()).unwrap();
    let tree = parser.parse(source, None).unwrap();
    let apply = tree.root_node().named_child(0).unwrap();
    static_import_path(apply.child_by_field_name("argument").unwrap(), &WalkSource::utf8(source))
}

#[test]
fn parentheses_and_quoted_relative_paths_are_static() {
    for source in ["import ((./x.nix))", "import \"./x.nix\""] {
        assert_eq!(argument_path(source).as_deref(), Some("./x.nix"));
    }
}

#[test]
fn absolute_search_and_computed_paths_are_dynamic() {
    for arg in [
        "<nixpkgs>",
        "selectedPath",
        "sources.nixpkgs",
        "/abs/x.nix",
        "./\u{24}{name}.nix",
        "\"./a b\"",
        "\"./a;b\"",
        "''./z.nix''",
    ] {
        assert_eq!(argument_path(&format!("import {arg}")), None, "{arg}");
    }
}
