// codechi:test rit
//! Fork kotlin.ts:153-177 at 4fdda779, isFunInterfaceNode, on source the pre-parse has not rewritten.

use super::is_fun_interface_node::is_fun_interface_node;
use super::kotlin_test_support::{all_nodes, parse_kotlin};
use ::extract_base::tree_sitter::WalkSource;

fn any_match(source: &str) -> bool {
    let tree = parse_kotlin(source);
    all_nodes(tree.root_node()).into_iter().any(|node| is_fun_interface_node(node, &WalkSource::utf8(source)))
}

#[test]
fn zut_the_fun_interface_misparse_is_recognised() {
    assert!(any_match("fun interface Reply {\n    fun reply(x: Int): Int\n}\n"));
}

#[test]
fn zut_plain_interfaces_and_functions_are_not() {
    assert!(!any_match("interface Reply {\n    fun reply(x: Int): Int\n}\nfun other(): Int = 1\n"));
}
