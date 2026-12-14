use extract_base::rust::RustExtractor;
use extract_base::tree_sitter::extract_tree_sitter;
use shared_model::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind};

fn extract(source: &str) -> ExtractionResult {
    extract_tree_sitter("src/probe.rs", source, &RustExtractor)
}

/// The `implements` references of each struct named `name`, in declaration order, as (trait, line, column).
fn implements<'a>(result: &'a ExtractionResult, name: &str) -> Vec<Vec<(&'a str, u32, u32)>> {
    result
        .nodes
        .iter()
        .filter(|n| n.name == name && n.kind == NodeKind::Struct)
        .map(|n| {
            result
                .unresolved_references
                .iter()
                .filter(|r| r.from_node_id == n.id && r.reference_kind == ReferenceKind::Edge(EdgeKind::Implements))
                .map(|r| (r.reference_name.as_str(), r.line, r.column))
                .collect()
        })
        .collect()
}

// Pinned (tree-sitter.ts:8208-8245): the implementing type implements the trait's full text, at the trait.
#[test]
fn trait_implementations_follow_local_paths_aliases_and_reexports() {
    let result = extract("struct S {}\nimpl std::fmt::Display for S {}\nimpl From<u32> for S {}\n");
    assert_eq!(
        implements(&result, "S"),
        [vec![("std::fmt::Display", 2, 5), ("From<u32>", 3, 5)]]
    );

    let source = "struct L {}\nfn f() {\n    struct L {}\n    impl A for L {}\n    impl B for crate::L {}\n}\n";
    let result = extract(source);
    assert_eq!(implements(&result, "L"), [vec![("B", 5, 9)], vec![("A", 4, 9)]]);

    let result = extract("mod remote { pub struct X; }\nimpl T for ::remote::X {}\n");
    assert_eq!(implements(&result, "X"), [vec![]]);

    let result = extract("struct X;\nmod inner {\n struct Y;\n impl A for self::Y {}\n impl B for super::X {}\n}\n");
    assert_eq!(implements(&result, "X"), [vec![("B", 5, 6)]]);
    assert_eq!(implements(&result, "Y"), [vec![("A", 4, 6)]]);

    let result = extract("mod n { pub struct Y; pub struct Z; }\nuse n::{Y as Renamed, Z};\nimpl T for Renamed {}\n");
    assert_eq!(implements(&result, "Y"), [vec![("T", 3, 5)]]);
    assert_eq!(implements(&result, "Z"), [vec![]]);

    let result = extract("mod m { pub struct X; }\nmod api { pub use crate::m::X; }\nuse api::X;\nimpl T for X {}\n");
    assert_eq!(implements(&result, "X"), [vec![("T", 4, 5)]]);
}
