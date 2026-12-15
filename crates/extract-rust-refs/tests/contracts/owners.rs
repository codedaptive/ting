//! Tests for appending macro calls and assigning their containing nodes.

use extract_rust_refs::append_rust_macro_calls;
use shared_model::{ExtractionResult, NodeKind};
use super::scope;

const SOURCE: &str = "fn free() {\n    m!(free_call());\n}\n\
struct S;\nimpl S {\n    fn method(&self) {\n        m!(method_call());\n    }\n}\n\
fn outer() {\n    fn inner() {\n        m!(inner_call());\n    }\n}\n\
thread_local! { static X: Cell<u8> = Cell::new(0); }\n\
macro_rules! top { () => { top_call() }; }\n\
mod tests { macro_rules! local { () => { local_call() }; } }\n";

fn assert_owner(call_name: &str, kind: NodeKind, owner_name: &str) {
    let mut result = ExtractionResult {
        nodes: vec![
            scope(NodeKind::File, "owners.rs", 1, 17),
            scope(NodeKind::Function, "free", 1, 3),
            scope(NodeKind::Method, "method", 6, 8),
            scope(NodeKind::Function, "outer", 10, 14),
            scope(NodeKind::Function, "inner", 11, 13),
        ],
        ..Default::default()
    };
    append_rust_macro_calls(&mut result, SOURCE);
    let matching: Vec<_> = result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_name == call_name)
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "{call_name}: {:?}",
        result.unresolved_references
    );
    let owner = result
        .nodes
        .iter()
        .find(|node| node.id == matching[0].from_node_id)
        .unwrap();
    assert_eq!((owner.kind, owner.name.as_str()), (kind, owner_name));
}

#[test]
fn innermost_function_or_file_owns_each_call() {
    for (name, kind, owner) in [
        ("free_call", NodeKind::Function, "free"),
        ("method_call", NodeKind::Method, "method"),
        ("inner_call", NodeKind::Function, "inner"),
        ("Cell::new", NodeKind::File, "owners.rs"),
        ("top_call", NodeKind::File, "owners.rs"),
        ("local_call", NodeKind::File, "owners.rs"),
    ] {
        assert_owner(name, kind, owner);
    }
}
