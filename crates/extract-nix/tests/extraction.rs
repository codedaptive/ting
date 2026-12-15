//! Run the Nix walker and inspect its graph.

use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared_model::{EdgeKind, ExtractionResult, NodeKind, ReferenceKind, UnresolvedReference};
use extract_nix::NixExtractor;

fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter("default.nix", source, &NixExtractor)
}
use extract_golden::named;
fn kinds_and_names(result: &ExtractionResult) -> Vec<(NodeKind, &str)> {
    result.nodes.iter().skip(1).map(|n| (n.kind, n.name.as_str())).collect()
}
fn refs(result: &ExtractionResult, kind: EdgeKind) -> Vec<&UnresolvedReference> {
    result.unresolved_references.iter().filter(|r| r.reference_kind == ReferenceKind::Edge(kind)).collect()
}
fn ref_names(result: &ExtractionResult, kind: EdgeKind) -> Vec<&str> {
    refs(result, kind).iter().map(|r| r.reference_name.as_str()).collect()
}

mod cases;
