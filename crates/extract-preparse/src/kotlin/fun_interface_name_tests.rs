// codechi:test rit
//! Fork kotlin.ts:377-406 at 4fdda779, the `fun interface` name lookup.

use super::fun_interface_name::fun_interface_name;
use super::kotlin_test_support::{all_nodes, nodes_of_kind, parse_kotlin};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_a_misparsed_fun_interface_yields_its_interface_name() {
    let source = "fun interface Reply {\n    fun reply(x: Int): Int\n}\n";
    let tree = parse_kotlin(source);
    let names: Vec<&str> = all_nodes(tree.root_node())
        .into_iter()
        .filter(|n| matches!(n.kind(), "ERROR" | "function_declaration"))
        .filter_map(|n| fun_interface_name(n, WalkSource::utf8(source)))
        .collect();
    assert_eq!(names.first(), Some(&"Reply"));
}

#[test]
fn zut_a_plain_function_falls_back_to_its_own_name_and_a_class_has_none() {
    let source = "fun named() {}\nclass K\n";
    let tree = parse_kotlin(source);
    let root = tree.root_node();
    assert_eq!(fun_interface_name(nodes_of_kind(root, "function_declaration")[0], WalkSource::utf8(source)), Some("named"));
    assert_eq!(fun_interface_name(nodes_of_kind(root, "class_declaration")[0], WalkSource::utf8(source)), None);
}
