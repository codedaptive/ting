//! Helpers for assertions on Nix extraction results.

use ::shared_model::{EdgeKind, ExtractionResult, ReferenceKind};

pub fn extract_nix(path: &str, source: &str) -> ExtractionResult {
    let walker = extract_nix::NixExtractor::default();
    extract_base::tree_sitter::extract_tree_sitter_timed(
        path, source, &walker, &extract_base_context::ExtractCancel::new(),
    ).expect("Nix extraction")
}

pub fn names(result: &ExtractionResult, kind: EdgeKind) -> Vec<&str> {
    result.unresolved_references.iter().filter(|r| r.reference_kind == ReferenceKind::Edge(kind)).map(|r| r.reference_name.as_str()).collect()
}
