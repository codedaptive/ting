//! dartCallee, fork 4fdda779 languages/dart.ts:456-511.

use super::dart_callee_of_arg_part::dart_callee_of_arg_part;
use crate::syntax::named_child_of_kind;
use super::navigation::dart_selector_member;
use super::navigation::dart_type_arguments_receiver;
use super::navigation::is_dart_call_selector;
use ::tree_sitter::Node;
use crate::positions::WalkSource;
use crate::syntax::dart_receiver_of;

/// The callee name of the call whose argument part follows `prev`: `run` for `run(…)`, `obj.method` for
/// `obj.method(…)`, `Foo.create().bar` for a chain off a capitalized call (#750), the bare method otherwise, and
/// the method of `super.method()` / `this.method()`.
pub(super) fn dart_callee(prev: Node, source: &WalkSource<'_>) -> Option<String> {
    match prev.kind() {
        "identifier" => Some(source.node_text(prev).to_string()),
        "selector" => member_callee(prev, source),
        "unconditional_assignable_selector" | "conditional_assignable_selector" => {
            named_child_of_kind(prev, "identifier").map(|m| source.node_text(m).to_string())
        }
        _ => None,
    }
}

/// The receiver is named only when it is a plain name or a type called with type arguments. A chain whose
/// receiver is itself a call is encoded `<inner callee>().<method>` when the chain starts with a capitalized type
/// (a factory, static method or constructor), so the resolver can type it from what that call returns; an
/// instance chain keeps the bare name, its receiver's type unrecoverable here.
fn member_callee(selector: Node, source: &WalkSource<'_>) -> Option<String> {
    let method = source.node_text(dart_selector_member(selector)?);
    let receiver = dart_receiver_of(selector);
    if let Some(name) = receiver.filter(|r| r.kind() == "identifier") {
        return Some(format!("{}.{method}", source.node_text(name)));
    }
    if let Some(type_name) = dart_type_arguments_receiver(receiver, *source) {
        return Some(format!("{type_name}.{method}"));
    }
    let chained = receiver
        .filter(|r| is_dart_call_selector(*r))
        .and_then(|call| dart_callee_of_arg_part(call, source))
        .filter(|inner| inner.starts_with(|c: char| c.is_ascii_uppercase()));
    Some(match chained {
        Some(inner) => format!("{inner}().{method}"),
        None => method.to_string(),
    })
}
