//! Ruby calls name their parts `receiver` and `method` (f2b04c92 tree-sitter.ts:5582-5639, #1108).

use extract_base_context::Walker as _;
use ::shared_model::EdgeKind;
use ::tree_sitter::Node;
use crate::context::NativeWalker;

/// `receiver.method` (bare for `self` and `super`), a bare `foo(...)`, or `Foo.new` as an instantiation of the
/// class. A constant receiver (`Foo.bar`, `Billing::ChargeCard.call`, `::Foo.call`) is also a `references`
/// dependency on that constant, at the receiver; a path through a value (`obj::Thing`) names no constant.
pub(crate) fn extract_ruby_call(ctx: &mut NativeWalker, node: Node) {
    let method = node
        .child_by_field_name("method")
        .map_or("", |m| ctx.walk_source().node_text(m));
    if method.is_empty() {
        return;
    }
    let method = method.to_string();
    let Some(receiver) = node.child_by_field_name("receiver") else {
        ctx.add_ref(method, EdgeKind::Calls, node);
        return;
    };
    let receiver_name = ctx.walk_source().node_text(receiver).to_string();
    if method == "new" {
        let class = receiver_name
            .rfind("::")
            .map_or(receiver_name.as_str(), |at| &receiver_name[at + 2..]);
        if class.starts_with(|c: char| c.is_ascii_uppercase()) {
            ctx.add_ref(class.to_string(), EdgeKind::Instantiates, node);
            return;
        }
    }
    let skip = matches!(receiver_name.as_str(), "self" | "super");
    let name = match skip {
        true => method,
        false => format!("{receiver_name}.{method}"),
    };
    ctx.add_ref(name, EdgeKind::Calls, node);
    if !skip && is_ruby_constant_path(receiver) {
        ctx.add_ref(receiver_name, EdgeKind::References, receiver);
    }
}

/// A constant, or a `scope_resolution` path of constants (`A::B::C`, a top-level `::A`): what Ruby reads as a
/// constant (tree-sitter.ts:332-339).
fn is_ruby_constant_path(node: Node) -> bool {
    match node.kind() {
        "constant" => true,
        "scope_resolution" => {
            node.child_by_field_name("name").is_some_and(|n| n.kind() == "constant")
                && node.child_by_field_name("scope").is_none_or(is_ruby_constant_path)
        }
        _ => false,
    }
}
