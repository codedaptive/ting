//! A Kotlin infix call is a call of the infix function in the middle (f2b04c92 tree-sitter.ts:5283-5306).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::calls::is_literal_receiver;
use crate::context::NativeWalker;

/// `Users.id eq id1`, `a to b`, `x shouldBe y`: `receiver.fn` when the left operand is a plain name, as
/// `receiver.fn(arg)` would be, else the bare name; a literal left operand calls a builtin and emits nothing.
pub fn extract_kotlin_infix_call(ctx: &mut NativeWalker, node: Node) {
    if ctx.node_stack.last().is_none_or(|id| id.is_empty()) || node.named_child_count() != 3 {
        return;
    }
    let (Some(lhs), Some(function)) = (node.named_child(0), node.named_child(1)) else {
        return;
    };
    if function.kind() != "simple_identifier" || is_literal_receiver(lhs.kind()) {
        return;
    }
    let name = ctx.walk_source().node_text(function);
    let receiver = match lhs.kind() {
        "simple_identifier" => ctx.walk_source().node_text(lhs),
        _ => "",
    };
    let callee = match receiver {
        "" | "this" | "super" => name.to_string(),
        _ => format!("{receiver}.{name}"),
    };
    ctx.add_ref(callee, EdgeKind::Calls, node);
}
