//! Whether a walker result came from a parsed tree.

use ::shared_model::{ExtractionResult, NodeKind};

/// True when `result.nodes` holds a `NodeKind::File` node. `extract_tree_sitter_with` pushes the file node only once
/// it holds a parsed tree; its no-tree answers (grammar not loaded via `parser_error_result`, a parse past its budget,
/// a null tree from `parse_units`) carry no nodes.
pub fn read_a_tree(result: &ExtractionResult) -> bool {
    result.nodes.iter().any(|node| node.kind == NodeKind::File)
}
