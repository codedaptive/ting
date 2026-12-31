// codechi:test zut
use crate::tree_sitter::members_types::sibling_test_support::run;
use ::shared::Language;

#[test]
fn u1_sibling_extract_property() {
    let result = run("csharp", Language::Csharp, "class C { Custom X { get; set; } }");
    let node = result
        .nodes
        .iter()
        .find(|n| n.name == "X")
        .expect("declared symbol");
    // tree-sitter.ts:3121-3129 excludes identifier children, including a bare C# type.
    assert_eq!(node.signature.as_deref(), Some("X"));
}

#[test]
fn u1_sibling_composite_property_type_contributes_signature() {
    let result = run(
        "csharp",
        Language::Csharp,
        "class C { Custom[] X { get; set; } }",
    );
    let node = result
        .nodes
        .iter()
        .find(|n| n.name == "X")
        .expect("declared symbol");
    assert_eq!(node.signature.as_deref(), Some("Custom[] X"));
}
