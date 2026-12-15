mod append;
mod owners;
mod kernel_oracle;
mod bodies;
mod read_rust_macro_calls_lexer;

use extract_base::markup::markup_node;
use shared_model::{ExtractionResult, Language, Node, NodeKind, UnresolvedReference};

fn scope(kind: NodeKind, name: &str, start: u32, end: u32) -> Node {
    let mut node = markup_node(name.into(), kind, name, name.into(), "test.rs", Language::Rust, 0);
    node.start_line = start;
    node.end_line = end;
    node.end_column = 100;
    node
}

fn graph() -> ExtractionResult {
    ExtractionResult {
        nodes: vec![
            scope(NodeKind::File, "test.rs", 1, 10),
            scope(NodeKind::Function, "owner", 1, 5),
        ],
        unresolved_references: vec![UnresolvedReference {
            reference_name: "outside".into(),
            from_node_id: "owner".into(),
            reference_kind: shared_model::ReferenceKind::Edge(shared_model::EdgeKind::Calls),
            line: 2,
            column: 4,
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn calls(source: &str) -> Vec<UnresolvedReference> {
    let mut result = ExtractionResult {
        nodes: vec![scope(NodeKind::File, "test.rs", 1, 100)],
        ..Default::default()
    };
    extract_rust_refs::append_rust_macro_calls(&mut result, source);
    result.unresolved_references
}
