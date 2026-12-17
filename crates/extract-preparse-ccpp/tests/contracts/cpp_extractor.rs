//! C++ walker golden: codegraph 1.6.2-sm.12 (4fdda779), without the native kernel.
//! Recipe: crates/extract-golden/tests/extract/defer_recipe/README.md.
use extract_preparse_ccpp::CppExtractor;
use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared_model::{EdgeKind, ReferenceKind};
use serde_json::Value;

#[test]
fn u3_ccpp_cpp_extractor_torture_matches_fork() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../extract-golden/tests/extract");
    let source = std::fs::read_to_string(root.join("fixtures/defer_fallback/torture.cpp")).unwrap();
    let expected: Value = serde_json::from_str(&std::fs::read_to_string(root.join("golden/defer_fallback/torture.cpp.json")).unwrap()).unwrap();
    let result = extract_tree_sitter("torture.cpp", &source, &CppExtractor::default());
    assert_eq!(extract_golden::ordered(&result), expected);
}

// Fork 4fdda779: __tests__/c-cpp-member-type-refs.test.ts:280-284.
#[test]
fn frey_sibling_references_are_positioned_on_the_written_type_name() {
    let source = "struct a {\n  const struct b *x;\n  std::vector<ns::c> y;\n};\n";
    let result = extract_tree_sitter("pos.cc", source, &CppExtractor);
    let refs: Vec<_> = result.unresolved_references.iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(EdgeKind::References))
        .map(|r| (r.reference_name.as_str(), r.line, r.column)).collect();
    assert_eq!(refs, [("b", 2, 15), ("ns::c", 3, 14)]);
}
