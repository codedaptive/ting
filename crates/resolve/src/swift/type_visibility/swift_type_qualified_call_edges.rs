use std::collections::HashSet;

use super::is_swift_type_member_call::is_swift_type_member_call;
use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::type_name_position::type_name_position;
use crate::type_reference_edge::type_reference_edge;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use ::shared::{Edge, EdgeKind, Language, Node, NodeKind, ReferenceKind, Visibility};

fn type_receiver(o: &UnresolvedRef) -> Option<(&str, &str)> {
    if o.language != Language::Swift
        || o.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
        || !is_swift_type_member_call(&o.reference_name)
    {
        return None;
    }
    let (receiver, _) = o.reference_name.rsplit_once('.')?;
    Some((receiver.rsplit('.').next()?, receiver))
}

pub fn swift_type_qualified_call_edges(
    resolved: &[ResolvedRef],
    ctx: &dyn ResolutionContext,
    memo: &SwiftMemo,
) -> Vec<Edge> {
    let t = SwiftTypes::new(ctx, memo);
    let mut edges = Vec::new();
    let mut seen = HashSet::new();
    for r in resolved {
        let o = &r.original;
        let Some((name, written)) = type_receiver(o) else {
            continue;
        };
        let from = ctx.get_node_by_id(&o.from_node_id);
        let visible = |d: &Node| t.static_call_visible(d, &o.file_path);
        let Some(decl) = t.declaration_for(name, written, o, from.as_ref(), Some(&visible))
        else {
            continue;
        };
        if decl.id == r.target_node_id
            || decl.id == o.from_node_id
            || decl.kind == NodeKind::TypeAlias
            || (decl.visibility == Some(Visibility::Private) && decl.file_path != o.file_path)
        {
            continue;
        }
        if seen.insert((&o.from_node_id, decl.id.clone(), o.line, o.column)) {
            let (line, column) = type_name_position(o, written, ".", ctx);
            edges.push(type_reference_edge(r, &decl.id, line, column));
        }
    }
    edges
}
