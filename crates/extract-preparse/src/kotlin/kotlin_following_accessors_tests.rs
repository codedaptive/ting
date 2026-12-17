// codechi:test zit
//! Fork kotlin.ts:143-151 at 4fdda779, kotlinFollowingAccessors.

use super::kotlin_following_accessors::kotlin_following_accessors;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};

#[test]
fn zut_following_accessors_stop_at_the_first_other_node() {
    let source = "class K {\n    var size: Int = 0\n        get() = field\n        set(v) { field = v }\n    fun f() {}\n    val plain = 1\n}\n";
    let tree = parse_kotlin(source);
    let properties = nodes_of_kind(tree.root_node(), "property_declaration");
    let kinds: Vec<&str> = kotlin_following_accessors(properties[0]).iter().map(|n| n.kind()).collect();
    assert_eq!(kinds, ["getter", "setter"]);
    assert!(kotlin_following_accessors(properties[1]).is_empty());
}
