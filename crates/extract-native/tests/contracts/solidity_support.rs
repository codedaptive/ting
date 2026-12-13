//! Shared helpers for Solidity extraction tests.
use ::shared::{EdgeKind, ExtractionResult, Node, NodeKind, ReferenceKind};

pub const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
pub const EXTENDS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Extends);

pub fn extract_solidity(path: &str, source: &str) -> ExtractionResult {
    let walker = extract_solidity::solidity::SolidityExtractor::default();
    extract_base::tree_sitter::extract_tree_sitter_timed(
        path, source, &walker, &extract_base::ExtractCancel::new(),
    ).expect("native extraction")
}

pub fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
    result.nodes.iter().find(|n| n.kind == kind && n.name == name).unwrap_or_else(|| panic!("missing {kind:?} {name}"))
}
