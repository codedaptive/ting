// codechi:test zit
//! Fork kotlin.ts:128-141 at 4fdda779, kotlinAccessorOwner.

use super::kotlin_accessor_owner::kotlin_accessor_owner;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};

#[test]
fn zut_own_line_accessors_belong_to_the_property_before_them() {
    let source = "class K {\n    var size: Int = 0\n        get() = field\n        set(v) { field = v }\n}\n";
    let tree = parse_kotlin(source);
    let property = nodes_of_kind(tree.root_node(), "property_declaration")[0];
    for kind in ["getter", "setter"] {
        let accessor = nodes_of_kind(tree.root_node(), kind)[0];
        assert_eq!(kotlin_accessor_owner(accessor).map(|n| n.id()), Some(property.id()), "{kind}");
    }
}

#[test]
fn zut_a_node_after_a_function_has_no_owner() {
    let source = "class K {\n    fun f() {}\n    val after = 1\n}\n";
    let tree = parse_kotlin(source);
    let property = nodes_of_kind(tree.root_node(), "property_declaration")[0];
    assert!(kotlin_accessor_owner(property).is_none());
}
