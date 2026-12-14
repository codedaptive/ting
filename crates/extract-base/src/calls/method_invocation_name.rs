//! A call with an explicit receiver field: Java `method_invocation`, PHP `member_call_expression` and
//! `scoped_call_expression` (f2b04c92 tree-sitter.ts:5836-5910).

use ::shared_model::Language;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// `receiver.method`, with `self`, `this`, `cls`, `super`, `parent` and `static` receivers collapsing to the bare
/// method. A static-factory chain keeps its factory so the resolver can infer the method's class from what the factory
/// returns (#608, #645): PHP `Cls::for($x)->m()` is `Cls::for().m`, Java `Foo.getInstance().bar()` is
/// `Foo.getInstance().bar`, with the factory's arguments dropped.
pub fn method_invocation_name(name: Node, object: Node, source: &WalkSource<'_>, language: Language) -> String {
    let text = |n: Node| source.node_text(n);
    let method = text(name);
    if method.is_empty() {
        return String::new();
    }
    if language == Language::Php && object.kind() == "scoped_call_expression" {
        return match (object.child_by_field_name("scope"), object.child_by_field_name("name")) {
            (Some(scope), Some(inner)) => format!("{}::{}().{method}", text(scope), text(inner)),
            _ => method.to_string(),
        };
    }
    if language == Language::Java && object.kind() == "method_invocation" {
        if let (Some(inner_object), Some(inner)) = (object.child_by_field_name("object"), object.child_by_field_name("name")) {
            return format!("{}.{}().{method}", text(inner_object), text(inner));
        }
    }
    // Java `this.userbo.toLogin2()`: the field after `this.` is the receiver the resolver looks up in the class.
    let this_field = (object.kind() == "field_access")
        .then(|| (object.child_by_field_name("object"), object.child_by_field_name("field")))
        .and_then(|(inner, field)| field.filter(|_| inner.is_some_and(|i| matches!(i.kind(), "this" | "this_expression"))));
    let written = this_field.map_or_else(|| text(object), text);
    let receiver = written.strip_prefix('$').unwrap_or(written);
    match receiver {
        "self" | "this" | "cls" | "super" | "parent" | "static" => method.to_string(),
        _ => format!("{receiver}.{method}"),
    }
}
