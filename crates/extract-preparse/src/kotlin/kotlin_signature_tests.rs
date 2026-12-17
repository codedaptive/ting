// codechi:test rit
//! Fork kotlin.ts:497-524 at 4fdda779, getSignature.

use super::kotlin_signature::kotlin_signature;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_signature_is_the_parameters_and_the_declared_return_type() {
    let source = "fun a(x: Int, s: String): Foo { return f }\nfun b(): Foo? = null\nfun c(cb: () -> Unit): (Int) -> Unit = {}\nfun d() {}\n";
    let tree = parse_kotlin(source);
    let got: Vec<Option<String>> = nodes_of_kind(tree.root_node(), "function_declaration")
        .into_iter()
        .map(|f| kotlin_signature(f, &WalkSource::utf8(source)))
        .collect();
    let want = ["(x: Int, s: String): Foo", "(): Foo?", "(cb: () -> Unit): (Int) -> Unit", "()"];
    assert_eq!(got, want.map(|s| Some(s.to_string())));
}

#[test]
fn zut_a_node_without_parameters_has_no_signature() {
    let source = "class K\n";
    let tree = parse_kotlin(source);
    let class = nodes_of_kind(tree.root_node(), "class_declaration")[0];
    assert_eq!(kotlin_signature(class, &WalkSource::utf8(source)), None);
}
