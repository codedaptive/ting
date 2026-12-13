//! cobol.ts:298-363 `collectRefs`: the references of one PROCEDURE DIVISION statement subtree.

use super::{call_refs, emit_write_refs, handle_copy, handle_exec, named_children};
use ::extract_base::tree_sitter::ExtractorContext;
use ::tree_sitter::Node;

/// The references of `node` from `from` (the open paragraph or section, else the enclosing scope): write sites of
/// MOVE (`dst`), ADD (`to`, `giving`), COMPUTE (`left`) and SUBTRACT (`giving` when present, else `from`); the
/// call-shaped statements (`call_refs`); EXEC and COPY in place. Any other node is searched through its named
/// children.
pub(crate) fn collect_refs(node: Node, from: &str, ctx: &mut ExtractorContext) {
    match node.kind() {
        "move_statement" => emit_write_refs(node, &["dst"], from, ctx),
        "add_statement" => emit_write_refs(node, &["to", "giving"], from, ctx),
        "compute_statement" => emit_write_refs(node, &["left"], from, ctx),
        "subtract_statement" => {
            let target = if node.child_by_field_name("giving").is_some() { "giving" } else { "from" };
            emit_write_refs(node, &[target], from, ctx);
        }
        "exec_statement" => handle_exec(node, ctx, from),
        "copy_statement" => handle_copy(node, ctx),
        _ => {
            if !call_refs(node, from, ctx) {
                for child in named_children(node) {
                    collect_refs(child, from, ctx);
                }
            }
        }
    }
}
