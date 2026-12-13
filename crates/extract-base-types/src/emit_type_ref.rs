//! Type-position references use their explicit declaration owner without changing traversal scope.

use ::shared::EdgeKind;
use ::tree_sitter::Node;
use extract_base_context::ExtractorContext;
use extract_base_markup::bare_ref;

pub fn emit_type_ref(ctx: &mut ExtractorContext, name: &str, syntax: Node, owner: &str) {
    if name.is_empty() || owner.is_empty() {
        return;
    }
    let (line, column) = ctx.position(ctx.layer.start_position(syntax).row, ctx.layer.start_byte(syntax));
    ctx.result
        .unresolved_references
        .push(bare_ref(owner, name.to_string(), EdgeKind::References, line, column));
}
