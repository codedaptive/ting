// codechi:test rit
//! Ripgrep globset macro calls through the public Rust extraction route.

use ::extract::{extract_file, extract_language_source};
use ::shared::{EdgeKind, ExtractionResult, Language, NodeKind, ReferenceKind};

const SOURCE: &str = include_str!("fixtures/rust_macro_calls/globset_macros.rs");
const PATH: &str = "globset_macros.rs";

fn result() -> ExtractionResult {
    assert!(extract_file(PATH, SOURCE, Language::Rust).is_ok(), "fixture must take the kernel path");
    extract_language_source(PATH, SOURCE, Language::Rust).unwrap()
}

fn assert_call(result: &ExtractionResult, name: &str, line: u32, kind: NodeKind, owner_name: &str) {
    let calls: Vec<_> = result.unresolved_references.iter().filter(|reference| {
        reference.reference_name == name && reference.line == line
            && reference.reference_kind == ReferenceKind::Edge(EdgeKind::Calls)
    }).collect();
    assert_eq!(calls.len(), 1, "{name} on line {line}: {:?}", result.unresolved_references);
    let owner = result.nodes.iter().find(|node| node.id == calls[0].from_node_id).unwrap();
    assert_eq!((owner.kind, owner.name.as_str()), (kind, owner_name));
}

#[test]
fn rust_macro_calls_globset_set_works_calls_belong_to_test_function() {
    let result = result();
    for line in [7, 8, 9, 10, 11, 12] {
        assert_call(&result, "set.is_match", line, NodeKind::Function, "set_works");
    }
}

#[test]
fn rust_macro_calls_globset_candidate_constructor_belongs_to_test_function() {
    let result = result();
    assert_call(&result, "set.matches_all_candidate", 30, NodeKind::Function, "matches_all_required_extensions");
    assert_call(&result, "crate::Candidate::new", 30, NodeKind::Function, "matches_all_required_extensions");
}

#[test]
fn rust_macro_calls_globset_recursive_matches_default_belongs_to_file() {
    let result = result();
    assert_call(&result, "Options::default", 36, NodeKind::File, PATH);
}

#[test]
fn rust_macro_calls_globset_transcriber_calls_belong_to_file() {
    let result = result();
    for line in [57, 88] {
        for name in ["GlobSetBuilder::new", "GlobSetBuilder::new().add", "build", "unwrap"] {
            assert_call(&result, name, line, NodeKind::File, PATH);
        }
    }
    for (name, line) in [
        ("matcher.is_match", 58), ("strategic.is_match", 59), ("set.is_match", 60),
        ("matcher.is_match", 89), ("strategic.is_match", 90), ("set.is_match", 91),
    ] {
        assert_call(&result, name, line, NodeKind::File, PATH);
    }
}
