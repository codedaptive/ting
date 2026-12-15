//! Shared helpers for Solidity extraction tests.
use ::shared_model::{EdgeKind, ExtractionResult, ReferenceKind};

pub const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);
pub const EXTENDS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Extends);

pub fn extract_solidity(path: &str, source: &str) -> ExtractionResult {
    let walker = extract_solidity::solidity::SolidityExtractor::default();
    extract_base::tree_sitter::extract_tree_sitter_timed(
        path, source, &walker, &extract_base_context::ExtractCancel::new(),
    ).expect("native extraction")
}
