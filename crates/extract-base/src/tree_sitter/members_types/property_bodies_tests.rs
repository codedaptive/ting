// codechi:test rit
use crate::tree_sitter::members_types::sibling_test_support::run;
use crate::tree_sitter::vbnet_test_support::extract_vbnet;
use ::shared::Language;

#[test]
fn u1_sibling_property_bodies() {
    let result = run("csharp", Language::Csharp, "class C { Custom X { get { return Build(); } } }");
    let node = result.nodes.iter().find(|n| n.name == "X").expect("declared symbol");
    assert!(result.unresolved_references.iter().any(|r| r.from_node_id == node.id && r.reference_name == "Build"));
}

/// Each `instantiates` reference as (owner name, target, line).
fn vbnet_instantiations(source: &str) -> Vec<(String, String, u32)> {
    let result = extract_vbnet(source);
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind.as_str() == "instantiates")
        .map(|r| {
            let owner = result.nodes.iter().find(|n| n.id == r.from_node_id).map_or("?", |n| n.name.as_str());
            (owner.to_string(), r.reference_name.clone(), r.line)
        })
        .collect()
}

#[test]
fn zut_vbnet_property_accessors_and_initializers_belong_to_the_property() {
    let source = "Class Box\n    Public Property Value As Integer\n        Get\n            Return New Helper()\n        End Get\n    End Property\n    Public ReadOnly Property Lst As New Widget\nEnd Class\n";
    assert_eq!(
        vbnet_instantiations(source),
        [("Value".to_string(), "Helper".to_string(), 4), ("Lst".to_string(), "Widget".to_string(), 7)]
    );
}
