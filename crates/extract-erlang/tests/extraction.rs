//! Run the Erlang walker and inspect its graph.

use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::ReferenceKind;
use extract_erlang::erlang::ErlangExtractor;
use shared_model::{Node, NodeKind};

fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter("src/m.erl", source, &ErlangExtractor::default())
}
fn named<'a>(result: &'a ExtractionResult, name: &str) -> &'a Node {
    result.nodes.iter().find(|n| n.name == name).unwrap_or_else(|| panic!("missing {name}: {:?}", result.nodes))
}
fn references(result: &ExtractionResult, kind: EdgeKind) -> Vec<&str> {
    result
        .unresolved_references
        .iter()
        .filter(|r| r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.as_str())
        .collect()
}

mod cases;
