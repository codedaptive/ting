//! Run the Terraform walker and inspect its graph.

use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::UnresolvedReference;
use extract_terraform_blocks::TerraformExtractor;
use shared::{EdgeKind, NodeKind, ReferenceKind};

fn run(path: &str, source: &str) -> ExtractionResult {
    extract_tree_sitter(path, source, &TerraformExtractor)
}
fn ref_names(result: &ExtractionResult) -> Vec<&str> {
    result.unresolved_references.iter().map(|r| r.reference_name.as_str()).collect()
}
fn reference<'a>(result: &'a ExtractionResult, name: &str) -> &'a UnresolvedReference {
    result
        .unresolved_references
        .iter()
        .find(|r| r.reference_name == name)
        .unwrap_or_else(|| panic!("missing ref {name}: {:?}", ref_names(result)))
}
fn qualified<'a>(result: &'a ExtractionResult, qualified_name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.qualified_name == qualified_name)
        .unwrap_or_else(|| panic!("missing {qualified_name}: {:?}", result.nodes))
}

mod cases;
