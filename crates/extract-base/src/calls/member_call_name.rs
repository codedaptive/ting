//! The name of a member call: `obj.method()`, `obj.field.method()`, `ptr->method()` (f2b04c92 tree-sitter.ts:6067-6132).

use crate::calls::is_literal_receiver;
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use crate::receivers::{peel_swift_call_wrappers, peel_ts_js_receiver, receiver_call_name};

/// `func` is the call's member callee: a `member_expression` (JS/TS `property`), `attribute` (Python),
/// `selector_expression` (Go `field`), `navigation_expression` (Kotlin/Swift, the name in a `navigation_suffix`) or
/// `field_expression` (C/C++/Rust/Scala `field`). The receiver qualifies the method so the resolver can tell a method
/// call from a bare function call; `self`, `this`, `cls` and `super` add nothing. An empty name emits nothing: a
/// literal receiver calls a builtin of the literal's type (#1230), never a project symbol.
pub(crate) fn member_call_name(func: Node, source: &WalkSource<'_>, language: Language) -> String {
    let Some(property) = member_property(func) else {
        return String::new();
    };
    let method = source.node_text(property);
    let raw_receiver = func
        .child_by_field_name("object")
        .or_else(|| func.child_by_field_name("operand"))
        .or_else(|| func.child_by_field_name("argument"))
        .or_else(|| func.named_child(0));
    // Wrappers that keep the receiver the same object: `(x).m()`, `x!.m()` (TS/JS); `(try! A()).b()` (Swift;
    // a prefix operator binds to the path before the first call, so `!store.contains(x)` is `(!store.contains)(x)`).
    let receiver = raw_receiver.map(|r| match language {
        Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx => peel_ts_js_receiver(r),
        Language::Swift => peel_swift_call_wrappers(r, source),
        _ => r,
    });
    let Some(receiver) = receiver else {
        return method.to_string();
    };
    if is_literal_receiver(receiver.kind()) {
        return String::new();
    }
    if matches!(receiver.kind(), "identifier" | "simple_identifier" | "field_identifier") {
        let name = source.node_text(receiver);
        return match name {
            "self" | "this" | "cls" | "super" => method.to_string(),
            _ => format!("{name}.{method}"),
        };
    }
    receiver_call_name(receiver, func, method, source, language)
}

/// The method name node: the `property` or `field`, else the second named child, unwrapped from Kotlin's
/// `navigation_suffix` to its `simple_identifier`.
fn member_property(func: Node) -> Option<Node> {
    func.child_by_field_name("property")
        .or_else(|| func.child_by_field_name("field"))
        .or_else(|| {
            let child = func.named_child(1)?;
            if child.kind() != "navigation_suffix" {
                return Some(child);
            }
            let mut cursor = child.walk();
            let name = child.named_children(&mut cursor).find(|c| c.kind() == "simple_identifier");
            Some(name.unwrap_or(child))
        })
}
