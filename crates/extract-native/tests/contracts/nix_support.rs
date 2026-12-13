//! Helpers for assertions on Nix extraction results.

use ::shared::{EdgeKind, ExtractionResult, Node, NodeKind, ReferenceKind};

pub fn extract_nix(path: &str, source: &str) -> ExtractionResult {
    let walker = extract_nix::nix::NixExtractor::default();
    extract_base::tree_sitter::extract_tree_sitter_timed(
        path, source, &walker, &extract_base::ExtractCancel::new(),
    ).expect("Nix extraction")
}

pub fn names(result: &ExtractionResult, kind: EdgeKind) -> Vec<&str> {
    result.unresolved_references.iter().filter(|r| r.reference_kind == ReferenceKind::Edge(kind)).map(|r| r.reference_name.as_str()).collect()
}

pub fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> Option<&'a Node> {
    result.nodes.iter().find(|n| n.kind == kind && n.name == name)
}
