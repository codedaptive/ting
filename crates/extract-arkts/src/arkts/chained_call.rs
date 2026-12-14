//! Shape 2 of the ArkTS call branch, fork 4fdda779 tree-sitter.ts:5844-5887.

use super::emit_attribute::emit_attribute;
use extract_base_context::ExtractorContext;
use ::tree_sitter::Node;

/// A `call_expression` that is a chained attribute: true once its dotted ref is emitted, false for any other call,
/// which the generic paths take.
///
/// - `Image(x).width(10)`: the callee is a member on a call or component result (never a named receiver, so
///   `svc.save()` falls through), or the grammar's `arkui_dsl_decorator_member_expression`, which occurs only in
///   attribute chains.
/// - `.alignItems(x)` as the innermost call of a chain under a `leading_dot_expression`: the wrapper took the dot,
///   so the callee is a bare identifier; climbing the member/call alternation reaches the wrapper.
pub(crate) fn chained_call(node: Node, ctx: &mut ExtractorContext) -> bool {
    let Some(callee) = node.child_by_field_name("function") else {
        return false;
    };
    let args = node.child_by_field_name("arguments");
    let attribute = match callee.kind() {
        "arkui_dsl_decorator_member_expression" => callee.child_by_field_name("property"),
        "member_expression" => callee
            .child_by_field_name("object")
            .filter(|object| matches!(object.kind(), "call_expression" | "arkui_component_expression"))
            .and(callee.child_by_field_name("property")),
        "identifier" => under_leading_dot(node).then_some(callee),
        _ => None,
    };
    let Some(attribute) = attribute else {
        return false;
    };
    emit_attribute(attribute, args, ctx);
    true
}

fn under_leading_dot(node: Node) -> bool {
    let mut up = node.parent();
    while let Some(parent) = up.filter(|p| matches!(p.kind(), "member_expression" | "call_expression")) {
        up = parent.parent();
    }
    up.is_some_and(|p| p.kind() == "leading_dot_expression")
}
