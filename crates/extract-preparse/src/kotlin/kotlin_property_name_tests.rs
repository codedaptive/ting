// codechi:test zit
//! Fork kotlin.ts:106-107, 287-288 at 4fdda779, the property name lookup.

use super::kotlin_property_name::kotlin_property_name;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};

#[test]
fn zut_a_named_property_has_a_name_and_destructuring_has_none() {
    let source = "val total: Int = 1\nval (a, b) = pair()\n";
    let tree = parse_kotlin(source);
    let properties = nodes_of_kind(tree.root_node(), "property_declaration");
    assert_eq!(kotlin_property_name(properties[0]).map(|n| &source[n.byte_range()]), Some("total"));
    assert!(kotlin_property_name(properties[1]).is_none());
}
