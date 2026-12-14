//! Type-position references use their explicit declaration owner without changing traversal scope.

use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::markup::bare_ref;

pub fn emit_type_ref(ctx: &mut NativeWalker, name: &str, syntax: Node, owner: &str) {
    if name.is_empty() || owner.is_empty() {
        return;
    }
    let (line, column) = ctx.position(ctx.layer.start_position(syntax).row, ctx.layer.start_byte(syntax));
    ctx.result
        .unresolved_references
        .push(bare_ref(owner, name.to_string(), EdgeKind::References, line, column));
}

use extract_base_context::Walker as _;
