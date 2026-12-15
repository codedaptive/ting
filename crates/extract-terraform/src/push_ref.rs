//! A reference from an explicit node (the fork's `addUnresolvedReference`), positioned on the syntax it was read
//! from rather than taken from the walker's current scope.

use ::extract_base::markup::bare_ref;
use ::extract_base::tree_sitter::ExtractorContext;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;

pub(crate) fn push_ref(ctx: &mut ExtractorContext, from: &str, name: String, kind: EdgeKind, syntax: Node) {
    let (line, column) = ctx.position(ctx.layer.start_position(syntax).row, ctx.layer.start_byte(syntax));
    ctx.result.unresolved_references.push(bare_ref(from, name, kind, line, column));
}
