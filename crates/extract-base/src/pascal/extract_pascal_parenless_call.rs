//! A statement-level Pascal `exprDot` as a call (the fork's extractPascalParenlessCall, tree-sitter.ts:9596-9663).

use extract_base_context::Walker as _;
use crate::pascal::{
    extract_pascal_receiver_call, extract_pascal_receiver_calls, is_delphi_type_name, is_js_word, push_pascal_chain_call,
};
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;
use crate::positions::WalkSource;

/// `Obj.Method;`, `TFoo.GetInstance.DoIt;`: a no-argument method may drop its parentheses, and a statement that
/// is a bare member access does nothing, so a statement-level `exprDot` is a call. Simple, it is a calls ref named
/// with the dotted identifiers (`Obj.Method`) and the receiver's calls follow (`List[GetIndex(x)].Free;`).
/// Through a call or a member (`exprCall` or `exprDot` receiver) to a one-word method: from a `TFoo`/`IFoo` head it
/// is `TFoo.GetInstance().DoIt`, so resolution reads `DoIt`'s class from what the factory returns, and the inner
/// call is recorded too; any other chain (`FPanel.Series.BeginUpdate;`) is typed link by link
/// (`push_pascal_chain_call`) and the receiver's calls follow.
pub(crate) fn extract_pascal_parenless_call(ctx: &mut NativeWalker, node: Node) {
    if ctx.node_stack.is_empty() {
        return;
    }
    let receiver = node.named_child(0);
    let ids = identifier_texts(node, ctx.walk_source());
    let Some(method) = ids.last().copied().filter(|method| !method.is_empty()) else {
        return;
    };
    let callee_name = match receiver {
        Some(receiver) if matches!(receiver.kind(), "exprDot" | "exprCall") && is_js_word(method) => {
            pascal_parenless_chain(ctx, node, receiver, method)
        }
        _ => {
            extract_pascal_receiver_calls(ctx, receiver, true);
            ids.join(".")
        }
    };
    if !callee_name.is_empty() {
        ctx.add_ref(callee_name, EdgeKind::Calls, node);
    }
}

/// The name a chained paren-less call is recorded under (`TFoo.GetInstance().DoIt`), or empty when the chain was
/// typed link by link; either way, the calls in the receiver are recorded.
fn pascal_parenless_chain(ctx: &mut NativeWalker, node: Node, receiver: Node, method: &str) -> String {
    let source = ctx.walk_source();
    let inner = if receiver.kind() == "exprCall" {
        receiver.named_child(0)
    } else {
        Some(receiver)
    };
    let inner_callee = match inner {
        Some(inner) if inner.kind() == "identifier" => source.node_text(inner).to_string(),
        Some(inner) => identifier_texts(inner, source).join("."),
        None => String::new(),
    };
    if is_delphi_type_name(&inner_callee) {
        // The `TFoo`/`IFoo` inner is itself a real call.
        if receiver.kind() == "exprCall" {
            extract_pascal_receiver_call(ctx, receiver, false);
        } else {
            extract_pascal_parenless_call(ctx, receiver);
        }
        return format!("{inner_callee}().{method}");
    }
    push_pascal_chain_call(ctx, node, "call", node);
    extract_pascal_receiver_calls(ctx, Some(receiver), true);
    String::new()
}

/// The text of each `identifier` child of `node`, in order.
fn identifier_texts<'s>(node: Node, source: WalkSource<'s>) -> Vec<&'s str> {
    let mut cursor = node.walk();
    let ids = node.named_children(&mut cursor).filter(|c| c.kind() == "identifier");
    ids.map(|id| source.node_text(id)).collect()
}
