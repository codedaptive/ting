//! Resolve an encoded Vapor handler without guessing across unrelated owners.

use crate::enclosing_type::enclosing_type;
use crate::named_handler::named_handler;
use crate::one_owners_method::one_owners_method;
use crate::one_owners_method::owner_of;
use ::resolve_base_model::context::ResolutionContext;
use ::resolve_base_model::types::UnresolvedRef;
use ::shared_model::Language;
use ::shared_model::Node;
use ::shared_model::NodeKind;

fn bare_handler(
    method: &str,
    r: &UnresolvedRef,
    callables: &[Node],
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let Some(owner) = enclosing_type(&r.file_path, r.line, r.line, None, ctx) else {
        let functions: Vec<Node> = callables
            .iter()
            .filter(|node| node.kind == NodeKind::Function)
            .cloned()
            .collect();
        let same_file: Vec<Node> = functions
            .iter()
            .filter(|node| node.file_path == r.file_path)
            .cloned()
            .collect();
        if !same_file.is_empty() {
            return one_owners_method(&same_file, owner_of, ctx);
        }
        return (functions.len() == 1).then(|| functions[0].id.clone());
    };
    let own: Vec<Node> = callables
        .iter()
        .filter(|node| {
            node.file_path == r.file_path
                && node.start_line >= owner.start_line
                && node.end_line <= owner.end_line
        })
        .cloned()
        .collect();
    if !own.is_empty() {
        return one_owners_method(&own, owner_of, ctx);
    }
    named_handler(
        &owner.qualified_name.replace("::", "."),
        method,
        callables,
        ctx,
    )
}

pub(crate) fn resolve_vapor_handler(
    type_path: Option<&str>,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<String> {
    let callables: Vec<Node> = ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|node| {
            matches!(node.kind, NodeKind::Method | NodeKind::Function)
                && node.language == Language::Swift
        })
        .collect();
    match type_path {
        Some(owner) => named_handler(owner, method, &callables, ctx),
        None => bare_handler(method, r, &callables, ctx),
    }
}
