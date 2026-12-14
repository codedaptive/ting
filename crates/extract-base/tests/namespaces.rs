#[path = "support/checked.rs"]
mod checked;
use checked::extract;
use shared_model::{ExtractionResult, Language, NodeKind};
use extract_probes::Namespaces;

fn qualified<'a>(result: &'a ExtractionResult, name: &str) -> Option<&'a str> {
    result
        .nodes
        .iter()
        .find(|n| n.name == name)
        .map(|n| n.qualified_name.as_str())
}

#[test]
fn an_inner_csharp_namespace_replaces_the_outer_until_it_closes() {
    let result = extract(
        "src/test.cs",
        "namespace A { namespace B { class X {} } class Y {} }",
        Namespaces(Language::Csharp),
    );
    let kinds: Vec<_> = result.nodes.iter().filter(|n| n.name == "A.B").map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::Namespace]);
    assert_eq!(qualified(&result, "X"), Some("A.B::X"));
    assert_eq!(qualified(&result, "Y"), Some("A::Y"));
}

#[test]
fn an_anonymous_cpp_namespace_leaves_its_contents_bare() {
    let result = extract("src/test.cpp", "namespace { class K {}; }", Namespaces(Language::Cpp));
    assert_eq!(qualified(&result, "K"), Some("K"));
}
