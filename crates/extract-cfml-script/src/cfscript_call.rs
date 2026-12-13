//! The cfscript branches of the fork's `extractCall` (tree-sitter.ts:5408-5431, 6355-6377).

use super::{constructed_component, created_component, is_cf_include_call};
use ::extract_base::tree_sitter::ExtractorContext;
use ::extract_base::tree_sitter::WalkSource;
use ::shared::EdgeKind;
use ::tree_sitter::Node;

/// Handles the calls cfscript reads its own way and returns true; every other call returns false, so the default
/// extraction names it. With no enclosing scope it returns false too: the default then records nothing.
/// - `cfinclude(…)` includes a template, as `include "x.cfm";` does: an import, never a call;
/// - a component `createObject(…)` makes an instance of it, as `new` does: an `instantiates` reference to the path
///   as written (createObject is the engine's own function, so no call);
/// - a call on a constructed component (`createObject(…).init()`, `new a.b.Batch().init()`) calls
///   `<component>().<method>`, which the resolver splits to find the method on that component;
/// - a call through one of CFML's file-local scopes (`variables.svc.save()`, `arguments.svc.save()`) keeps its
///   receiver, so resolution can strip the scope and type the field (#1108).
pub(crate) fn cfscript_call(node: Node, ctx: &mut ExtractorContext) -> bool {
    if ctx.node_stack.last().is_none_or(|id| id.is_empty()) {
        return false;
    }
    let source = ctx.walk_source();
    if is_cf_include_call(node, &source) {
        ctx.extract_import(node);
        return true;
    }
    if let Some(component) = created_component(node, &source) {
        ctx.add_ref(component, EdgeKind::Instantiates, node);
        return true;
    }
    let Some(name) = member_call_name(node, &source) else {
        return false;
    };
    ctx.add_ref(name, EdgeKind::Calls, node);
    true
}

/// The callee of a member call on a constructed component or through a scope, or `None` for any other call.
fn member_call_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let function = node.child_by_field_name("function").filter(|f| f.kind() == "member_expression")?;
    let property = function.child_by_field_name("property").or_else(|| function.named_child(1))?;
    let receiver = function.child_by_field_name("object")?;
    let method = source.node_text(property);
    if let Some(component) = constructed_component(receiver, source) {
        return Some(format!("{component}().{method}"));
    }
    let text = source.node_text(receiver);
    (receiver.kind() == "member_expression" && is_scope_field(text)).then(|| format!("{text}.{method}"))
}

/// `/^(variables|this|local|arguments)\.[A-Za-z_][\w]*$/i`: one field of a CFML file-local scope.
fn is_scope_field(text: &str) -> bool {
    let Some((scope, field)) = text.split_once('.') else {
        return false;
    };
    let mut chars = field.chars();
    ["variables", "this", "local", "arguments"].iter().any(|s| scope.eq_ignore_ascii_case(s))
        && chars.next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}
