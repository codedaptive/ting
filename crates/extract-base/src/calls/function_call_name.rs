//! The name of a call read through its `function` field or first named child (f2b04c92 tree-sitter.ts:5997-6467).

use crate::calls::{cpp_operator_call_name, member_call_name, ts_js_callee_name};
use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use crate::receivers::{peel_swift_call_wrappers, peel_ts_prefixed_callee, strip_rust_turbofish};

/// The callee name and reference node, normally the call; callee peeling or TS/JS name extraction can select
/// another node. When there is no `function` field, use the first named child. An empty name emits nothing.
pub fn function_call_name<'tree>(call: Node<'tree>, source: &WalkSource<'_>, language: Language) -> (String, Node<'tree>) {
    let Some(mut func) = call.child_by_field_name("function").or_else(|| call.named_child(0)) else {
        return (String::new(), call);
    };
    let mut at = call;
    if matches!(language, Language::Typescript | Language::Tsx | Language::Arkts) {
        let peeled = peel_ts_prefixed_callee(func);
        if peeled.id() != func.id() {
            at = peeled;
        }
        func = peeled;
    }
    if language == Language::Swift {
        // `-(a + b)`: an operator applied to a parenthesized value leaves the call no callee node, only arguments.
        if func.kind() == "call_suffix" {
            return (String::new(), call);
        }
        func = peel_swift_call_wrappers(func, source);
    }
    // A Rust turbofish (`helper::<u8>()`, `Store::with_capacity::<u8>(1)`) calls the function it wraps.
    if language == Language::Rust && func.kind() == "generic_function" {
        func = func.child_by_field_name("function").unwrap_or(func);
    }
    if language == Language::Cpp {
        if let Some(name) = cpp_operator_call_name(call, func, source) {
            return (name, call);
        }
    }
    let text = source.node_text(func);
    let name = match func.kind() {
        "member_expression" | "attribute" | "selector_expression" | "navigation_expression" | "field_expression" => {
            member_call_name(func, source, language)
        }
        "scoped_identifier" | "scoped_call_expression" if language == Language::Rust => strip_rust_turbofish(text),
        "scoped_identifier" | "scoped_call_expression" => text.to_string(),
        "member_access_expression" if language == Language::Csharp => csharp_member_name(func, source),
        _ if matches!(
            language,
            Language::Typescript | Language::Tsx | Language::Javascript | Language::Jsx
        ) =>
        {
            match ts_js_callee_name(func, source) {
                Some((name, named_at)) => {
                    at = named_at;
                    name
                }
                None => String::new(),
            }
        }
        _ => text.to_string(),
    };
    (name, at)
}

/// C# `recv.Method(...)`: a chained factory `Foo.Create(args).Bar()` is `Foo.Create().Bar`; any other
/// receiver keeps the member access's full text.
fn csharp_member_name(func: Node, source: &WalkSource<'_>) -> String {
    let method = func.child_by_field_name("name").map_or("", |n| source.node_text(n));
    match func.child_by_field_name("expression") {
        Some(receiver) if receiver.kind() == "invocation_expression" && !method.is_empty() => {
            let inner: String = receiver
                .child_by_field_name("function")
                .map_or_else(String::new, |f| source.node_text(f).split_whitespace().collect());
            match inner.is_empty() {
                true => method.to_string(),
                false => format!("{inner}().{method}"),
            }
        }
        _ => source.node_text(func).to_string(),
    }
}
