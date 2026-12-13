//! `promote_edge_kind`: the edge kind a resolved reference becomes.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::ResolvedRef;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::Node;
use shared_model::NodeKind;
use shared_model::ReferenceKind;

use resolve_go_packages::is_go_type_kind;

/// What a bare Pascal call can typecast to.
fn is_pascal_cast_target(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::Class
            | NodeKind::Struct
            | NodeKind::Interface
            | NodeKind::Enum
            | NodeKind::TypeAlias
    )
}

/// The edge kind for a resolution (fork `createEdges`): the strategy's own `edge_kind`, else the reference's
/// (`function_ref` becomes `references`). Then `extends` becomes `implements` when a non-interface targets an
/// interface or protocol; a Go call to a type, and a bare Pascal call to a type (a typecast), become `references`;
/// and a call to a class, struct or union becomes `instantiates`.
pub(crate) fn promote_edge_kind(m: &ResolvedRef, ctx: &dyn ResolutionContext) -> EdgeKind {
    let mut kind = m.edge_kind.unwrap_or(match m.original.reference_kind {
        ReferenceKind::Edge(kind) => kind,
        ReferenceKind::FunctionRef => EdgeKind::References,
    });
    let target = || ctx.get_node_by_id(&m.target_node_id);
    let is_interface = |n: &Node| matches!(n.kind, NodeKind::Interface | NodeKind::Protocol);
    if kind == EdgeKind::Extends {
        let source = ctx.get_node_by_id(&m.original.from_node_id);
        if target().is_some_and(|t| is_interface(&t)) && source.is_some_and(|s| !is_interface(&s)) {
            kind = EdgeKind::Implements;
        }
    }
    let language = m.original.language;
    if kind == EdgeKind::Calls
        && language == Language::Go
        && target().is_some_and(|t| is_go_type_kind(t.kind))
    {
        kind = EdgeKind::References;
    }
    let bare = !m.original.reference_name.contains('.');
    if kind == EdgeKind::Calls
        && language == Language::Pascal
        && bare
        && target().is_some_and(|t| is_pascal_cast_target(t.kind))
    {
        kind = EdgeKind::References;
    }
    if kind == EdgeKind::Calls
        && target()
            .is_some_and(|t| matches!(t.kind, NodeKind::Class | NodeKind::Struct | NodeKind::Union))
    {
        kind = EdgeKind::Instantiates;
    }
    kind
}
