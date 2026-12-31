// codechi:test rit
//! `extract_swift_member_property`: a Swift property inside a type (f2b04c92 tree-sitter.ts:1857-1928). Fixtures parse
//! cleanly as Swift.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use crate::tree_sitter::MetadataHooks;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::Visibility;
use ::tree_sitter::Node;

/// Test-only Swift metadata: a property with a `modifiers` child is static (the fixtures' only modifier is
/// `static`), and every property is private.
struct SwiftMeta;
impl MetadataHooks for SwiftMeta {
    fn is_static(&self, node: Node) -> Option<bool> {
        let mut cursor = node.walk();
        let found = node.named_children(&mut cursor).any(|c| c.kind() == "modifiers");
        Some(found)
    }
    fn visibility(&self, _node: Node) -> Option<Visibility> {
        Some(Visibility::Private)
    }
}

fn swift(source: &str) -> ExtractionResult {
    let mut native = Native::new("swift", Language::Swift);
    native.classes = &["class_declaration"];
    native.metadata = Box::new(SwiftMeta);
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).expect("grammar");
    assert!(!parser.parse(source, None).expect("tree").root_node().has_error(), "fixture parse: {source}");
    extract_tree_sitter("src/A.swift", source, &native)
}

fn kinds(result: &ExtractionResult, name: &str) -> Vec<NodeKind> {
    result.nodes.iter().filter(|n| n.name == name).map(|n| n.kind).collect()
}

fn refs_from<'a>(result: &'a ExtractionResult, owner: &str, kind: EdgeKind) -> Vec<&'a str> {
    let ids: Vec<&str> = result.nodes.iter().filter(|n| n.name == owner).map(|n| n.id.as_str()).collect();
    result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.as_str())
        .collect()
}

// tree-sitter.ts:1880-1890: a stored instance property is a field, a `static let` a constant, a `static var` a
// variable.
#[test]
fn stored_properties_take_their_kind_from_static_and_let() {
    let result = swift("class A {\n    let f = 1\n    static let k = 2\n    static var v = 3\n}\n");
    assert_eq!(
        [kinds(&result, "f"), kinds(&result, "k"), kinds(&result, "v")],
        [vec![NodeKind::Field], vec![NodeKind::Constant], vec![NodeKind::Variable]]
    );
}

// tree-sitter.ts:1885-1889: the stored property carries the hook's visibility and its static flag.
#[test]
fn a_stored_property_carries_visibility_and_static() {
    let result = swift("class A {\n    let f = 1\n}\n");
    let field = result.nodes.iter().find(|n| n.name == "f").map(|n| (n.visibility, n.is_static));
    assert_eq!(field, Some((Some(Visibility::Private), Some(false))));
}

// tree-sitter.ts:1867-1879, 1915-1927: a computed property is a property whose getter's calls are its own, not the
// type's.
#[test]
fn a_computed_property_owns_the_calls_of_its_getter() {
    let result = swift("class A {\n    var total: Int { compute() }\n}\n");
    assert_eq!(
        (kinds(&result, "total"), refs_from(&result, "total", EdgeKind::Calls), refs_from(&result, "A", EdgeKind::Calls)),
        (vec![NodeKind::Property], vec!["compute"], vec![])
    );
}

// tree-sitter.ts:1880-1890, 2036-2044: a stored property does not stop the walk, so its initializer's call is the
// enclosing type's.
#[test]
fn a_stored_property_initializer_call_is_the_types() {
    let result = swift("class A {\n    var w = make()\n}\n");
    assert_eq!(refs_from(&result, "A", EdgeKind::Calls), ["make"]);
}

// tree-sitter.ts:1894: a property's declared type is a reference of the enclosing type.
#[test]
fn a_property_type_is_a_reference_of_the_type() {
    let result = swift("class A {\n    var w: Widget\n}\n");
    assert_eq!(refs_from(&result, "A", EdgeKind::References), ["Widget"]);
}

// tree-sitter.ts:1893: a property wrapper decorates the enclosing type.
#[test]
fn a_property_wrapper_decorates_the_type() {
    let result = swift("class A {\n    @Published var w: Int = 1\n}\n");
    assert_eq!(refs_from(&result, "A", EdgeKind::Decorates), ["Published"]);
}
