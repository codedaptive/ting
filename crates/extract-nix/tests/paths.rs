use extract_base::tree_sitter::extract_tree_sitter;
use extract_nix::NixExtractor;
use shared_model::NodeKind;

fn argument_path(source: &str) -> Option<String> {
    extract_tree_sitter("default.nix", source, &NixExtractor)
        .nodes.into_iter().find(|node| node.kind == NodeKind::Import).map(|node| node.name)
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
