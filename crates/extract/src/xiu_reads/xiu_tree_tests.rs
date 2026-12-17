// codechi:test zut
//! Tests for `xiu_tree`: Rust and Python parse with their own grammar; any other language has no tree.

use super::xiu_tree::xiu_tree;
use ::shared::Language;

#[test]
fn xiu_tree_parses_rust_and_python_only() {
    let rows = [
        (Language::Rust, "fn f() {}\n", Some("source_file")),
        (Language::Python, "def f():\n    pass\n", Some("module")),
        (Language::Go, "package main\n", None),
    ];
    for (language, content, root_kind) in rows {
        let tree = xiu_tree(content, language);
        assert_eq!(tree.as_ref().map(|t| t.root_node().kind()), root_kind, "{language:?}");
    }
}
