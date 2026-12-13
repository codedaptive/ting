//! `names_method_owner`: is some node of a name one that can own methods?

use resolve_base_model::context::ResolutionContext;
use shared_model::Language;
use shared_model::NodeKind;

/// Whether a class, struct, union or interface, or a Scala `object`, is named `name` (fork `isMethodOwnerKind` over
/// `getNodesByName`; `method_call`'s `is_method_owner_kind` is private to that module).
pub(crate) fn names_method_owner(name: &str, ctx: &dyn ResolutionContext) -> bool {
    ctx.get_nodes_by_name(name).iter().any(|n| {
        matches!(n.kind, NodeKind::Class | NodeKind::Struct | NodeKind::Union | NodeKind::Interface)
            || (n.language == Language::Scala && n.kind == NodeKind::Module)
    })
}
