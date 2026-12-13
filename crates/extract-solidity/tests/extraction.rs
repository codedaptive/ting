//! Test-only Solidity extraction and syntax access, through the one walker the crate plugs into.

use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::UnresolvedReference;
use extract_solidity::solidity::SolidityExtractor;
use shared::Visibility;

fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter("contracts/C.sol", source, &SolidityExtractor)
}
fn named<'a>(result: &'a ExtractionResult, kind: NodeKind, name: &str) -> &'a Node {
    result
        .nodes
        .iter()
        .find(|n| n.kind == kind && n.name == name)
        .unwrap_or_else(|| panic!("missing {kind:?} {name}: {:?}", result.nodes))
}
fn references(result: &ExtractionResult, kind: EdgeKind) -> Vec<&UnresolvedReference> {
    result.unresolved_references.iter().filter(|r| r.reference_kind == ReferenceKind::Edge(kind)).collect()
}

mod cases;
