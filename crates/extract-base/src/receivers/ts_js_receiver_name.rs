//! A TS/JS member call on a receiver that is not a plain name (f2b04c92 tree-sitter.ts:6283-6376).

use crate::receivers::{
    is_js_member_chain, is_unresolved_ts_js_chain, keeps_bare_ts_js_receiver, peel_ts_prefixed_callee, ts_this_subscript_receiver,
};
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// The name of `method` called on `receiver` through `func`, or an empty name when the call names nothing: a
/// field of the enclosing class keeps `this.<field>`, a subscript of it `this.<field>[]`, a call result its inner
/// callee, an identifier-rooted chain its path, a constructor `new C()`; any other receiver with no static type emits
/// nothing, and `this`, `super` and `window` chains keep the bare method name.
pub(crate) fn ts_js_receiver_name(
    receiver: Node,
    func: Node,
    method: &str,
    source: &WalkSource<'_>,
    language: Language,
) -> String {
    let text = |n: Node| -> String { source.node_text(n).split_whitespace().collect() };
    let this_field = (receiver.kind() == "member_expression"
        && receiver.child_by_field_name("object").map(|o| o.kind()) == Some("this"))
    .then(|| receiver.child_by_field_name("property"))
    .flatten()
    .filter(|p| matches!(p.kind(), "property_identifier" | "private_property_identifier"));
    if let Some(field) = this_field {
        return format!("this.{}.{method}", source.node_text(field));
    }
    if let Some(subscript) = ts_this_subscript_receiver(receiver, source) {
        return format!("{subscript}.{method}");
    }
    if receiver.kind() == "call_expression" {
        let inner_fn = receiver.child_by_field_name("function").map(|f| match language {
            Language::Typescript | Language::Tsx => peel_ts_prefixed_callee(f),
            _ => f,
        });
        let inner = inner_fn.map_or_else(String::new, text);
        return match is_js_member_chain(&inner, 0) {
            true => format!("{inner}().{method}"),
            false => String::new(),
        };
    }
    if matches!(receiver.kind(), "member_expression" | "subscript_expression") && is_unresolved_ts_js_chain(receiver, source) {
        let chain = text(func).replace("?.", ".");
        return if is_js_member_chain(&chain, 2) { chain } else { String::new() };
    }
    if receiver.kind() == "new_expression" {
        let ctor = receiver.child_by_field_name("constructor").map_or_else(String::new, text);
        return match ctor.as_str() {
            _ if !is_js_member_chain(&ctor, 0) => String::new(),
            "this" | "this.constructor" => method.to_string(),
            _ => format!("new {ctor}().{method}"),
        };
    }
    if keeps_bare_ts_js_receiver(receiver, source) {
        method.to_string()
    } else {
        String::new()
    }
}
