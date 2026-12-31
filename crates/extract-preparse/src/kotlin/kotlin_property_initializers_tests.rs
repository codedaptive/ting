// codechi:test zit
//! Fork kotlin.ts:60-89 at 4fdda779, kotlinPropertyInitializers.

use super::kotlin_property_initializers::kotlin_property_initializers;
use super::kotlin_test_support::{nodes_of_kind, parse_kotlin};

#[test]
fn zut_initializers_are_the_value_the_delegate_and_same_line_accessors() {
    let source = "val a = load()\nval b by lazy { x }\nval c: Int get() = 1\nval d: Int\n";
    let tree = parse_kotlin(source);
    let got: Vec<Vec<&str>> = nodes_of_kind(tree.root_node(), "property_declaration")
        .into_iter()
        .map(|p| kotlin_property_initializers(p).iter().map(|n| n.kind()).collect())
        .collect();
    assert_eq!(got, [vec!["call_expression"], vec!["property_delegate"], vec!["getter"], vec![]]);
}
