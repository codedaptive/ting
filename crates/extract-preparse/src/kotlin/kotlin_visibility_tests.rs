// codechi:test rit
//! Fork kotlin.ts:5-18 at 4fdda779, kotlinVisibility.

use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};
use super::kotlin_visibility::kotlin_visibility;
use ::shared::Visibility;
use ::extract_base::tree_sitter::WalkSource;

#[test]
fn zut_modifiers_text_decides_visibility_public_first() {
    let source = "private val a = 1\ninternal fun b() {}\nfun c() {}\n@Named(\"private\") public fun d() {}\n@Named(\"private\") fun e() {}\n";
    let tree = parse_kotlin(source);
    let root = tree.root_node();
    let declarations: Vec<_> = root.named_children(&mut root.walk()).collect();
    let expected = [Visibility::Private, Visibility::Internal, Visibility::Public, Visibility::Public, Visibility::Private];
    assert_eq!(declarations.len(), expected.len());
    for (node, want) in declarations.into_iter().zip(expected) {
        assert_eq!(kotlin_visibility(node, &WalkSource::utf8(source)), want, "{}", &source[node.byte_range()]);
    }
}

#[test]
fn zut_protected_member_reads_protected() {
    let source = "open class K {\n    protected fun f() {}\n}\n";
    let tree = parse_kotlin(source);
    let function = nodes_of_kind(tree.root_node(), "function_declaration")[0];
    assert_eq!(kotlin_visibility(function, &WalkSource::utf8(source)), Visibility::Protected);
}
