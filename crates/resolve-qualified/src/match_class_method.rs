//! `match_class_method`: resolve `Receiver.method` or `Receiver::method` through the class named `Receiver`.

use resolve_rank::ends_at_scope_boundary;
use resolve_rank::prefer_call_site_file;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::same_language_family;
use resolve_base_model::types::ResolvedBy;
use resolve_base_model::types::ResolvedRef;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;
use shared_model::NodeKind;

fn is_method_owner(n: &Node) -> bool {
    matches!(
        n.kind,
        NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Union
            | NodeKind::Interface
            | NodeKind::Trait
    )
}

/// The written name split into the receiver and the method at its last `::` or `.`; the receiver must be one bare
/// identifier-like word.
fn split_receiver(name: &str) -> Option<(&str, &str)> {
    let at = name
        .rfind("::")
        .map(|i| (i, 2))
        .or_else(|| name.rfind('.').map(|i| (i, 1)))?;
    let (receiver, method) = (&name[..at.0], &name[at.0 + at.1..]);
    let bare = !receiver.is_empty() && !receiver.contains("::") && !receiver.contains('.');
    (bare && !method.is_empty()).then_some((receiver, method))
}

/// Resolves `Receiver.method` where a class, struct, interface, union or trait named `Receiver` exists and a method
/// named `method` has a qualified name ending in `Receiver::method` (the same language family as the reference; the
/// call site's own file first). Confidence 0.85 (fork name-matcher.ts:25161, the class-receiver strategy's own-method
/// case).
pub fn match_class_method(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let (receiver, method) = split_receiver(&r.reference_name)?;
    if !ctx.get_nodes_by_name(receiver).iter().any(is_method_owner) {
        return None;
    }
    let tail = format!("{receiver}::{method}");
    let methods: Vec<Node> = ctx
        .get_nodes_by_name(method)
        .into_iter()
        .filter(|n| n.kind == NodeKind::Method && same_language_family(n.language, r.language))
        .filter(|n| ends_at_scope_boundary(&n.qualified_name, &tail))
        .collect();
    let chosen = prefer_call_site_file(methods, &r.file_path)
        .into_iter()
        .next()?;
    Some(ResolvedRef::new(
        r,
        &chosen.id,
        0.85,
        ResolvedBy::QualifiedName,
    ))
}
