//! Test-only Solidity extraction and syntax access, through the one walker the crate plugs into.

use ::extract_base::tree_sitter::extract_tree_sitter;
use ::shared_model::EdgeKind;
use ::shared_model::ExtractionResult;
use ::shared_model::NodeKind;
use ::shared_model::ReferenceKind;
use ::shared_model::UnresolvedReference;
use extract_solidity::solidity::SolidityExtractor;
use shared_model::Visibility;

fn run(source: &str) -> ExtractionResult {
    extract_tree_sitter("contracts/C.sol", source, &SolidityExtractor)
}
use extract_golden::named;
fn references(result: &ExtractionResult, kind: EdgeKind) -> Vec<&UnresolvedReference> {
    result.unresolved_references.iter().filter(|r| r.reference_kind == ReferenceKind::Edge(kind)).collect()
}

mod cases;
