//! Pinia setup stores require a bare defineStore call and a block-bodied function argument.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(crate) fn find_pinia_setup_fn<'t>(call: Node<'t>, source: &WalkSource<'_>) -> Option<Node<'t>> {
    let callee = call.child_by_field_name("function")?;
    if callee.kind() != "identifier" || source.node_text(callee) != "defineStore" {
        return None;
    }
    let args = call.child_by_field_name("arguments")?;
    args.named_children(&mut args.walk()).find(|n| {
        matches!(n.kind(), "arrow_function" | "function_expression")
            && n.child_by_field_name("body").is_some_and(|n| n.kind() == "statement_block")
    })
}
