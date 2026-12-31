// codechi:test rit
//! C walker golden: codegraph 1.6.2-sm.12 (4fdda779), without the native kernel.
//! Recipe: crates/extract/tests/extract/defer_recipe/README.md.
use super::CExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::{EdgeKind, ReferenceKind};
use serde_json::{json, Value};

#[test]
#[ignore = "reads fixtures from disk"]
fn u3_ccpp_c_extractor_torture_matches_fork() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract/tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback/torture.c")).unwrap();
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback/torture.c.json")).unwrap()).unwrap();
    let result = extract_tree_sitter("torture.c", &source, &CExtractor::default());
    let nodes: Vec<Value> = result.nodes.iter().map(|node| {
        let mut value = serde_json::to_value(node).unwrap();
        value.as_object_mut().unwrap().remove("updatedAt");
        value
    }).collect();
    assert_eq!(json!({"nodes": nodes, "edges": result.edges, "unresolvedReferences": result.unresolved_references, "errors": result.errors}), expected);
}

// Fork 4fdda779: src/extraction/languages/c-cpp.ts:78-120; __tests__/c-cpp-member-type-refs.test.ts:214-231.
#[test]
fn frey_sibling_anonymous_member_types_belong_to_the_holder() {
    let source = "struct holder { union { ev *inside; int n; }; };";
    let result = extract_tree_sitter("a.h", source, &CExtractor);
    let holder = result.nodes.iter().find(|n| n.name == "holder").unwrap();
    let refs: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.from_node_id == holder.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| r.reference_name.as_str()).collect();
    assert_eq!(refs, ["ev"]);
}
