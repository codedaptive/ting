//! cobol.ts:103-115 `handleCopy`: `COPY <book> [IN/OF lib]` as an import node and an `imports` reference.

use super::{cobol_ref, collapse, current_scope, js_trimmed, strip_quotes};
use ::extract_base::tree_sitter::{ExtractorContext, NodeExtra};
use ::shared::{EdgeKind, NodeKind};
use ::tree_sitter::Node;

/// An import named after the statement's `book` (unquoted), signed with the collapsed statement, and an `imports`
/// reference to it from the current scope. A statement without a book, or with a blank one, adds nothing.
pub(crate) fn handle_copy(node: Node, ctx: &mut ExtractorContext) {
    let source = ctx.walk_source();
    let Some(book) = node.child_by_field_name("book") else {
        return;
    };
    let name = strip_quotes(js_trimmed(source.node_text(book)));
    if name.is_empty() {
        return;
    }
    let extra = NodeExtra {
        signature: Some(collapse(source.node_text(node))),
        ..NodeExtra::default()
    };
    ctx.create_node(NodeKind::Import, name, node, extra);
    let from = current_scope(ctx);
    cobol_ref(ctx, &from, name, EdgeKind::Imports, node);
}
