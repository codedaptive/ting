//! `swift_unresolved_type_member_edges`: `references` edges for Swift static calls whose member is external.

use std::collections::HashSet;

use serde_json::{json, Map};

use crate::is_swift_type_member_call::is_swift_type_member_call;
use resolve_type_memo::SwiftMemo;
use resolve_swift_types::SwiftTypes;
use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Edge;
use shared_model::EdgeKind;
use shared_model::Language;
use shared_model::NodeKind;
use shared_model::Provenance;
use shared_model::ReferenceKind;
use shared_model::Visibility;

/// `references` edges for Swift static calls whose member is external (fork `swiftUnresolvedTypeMemberEdges`):
/// `MyTool.main()` with `struct MyTool: ParsableCommand`. The member is the library's, so the call fails, but the
/// receiver is a project type the caller depends on. `refs` are final failures. A ref gets an edge to its receiver's
/// declaration when exactly one project declaration the caller's file can see fits the receiver as written
/// (`declaration_for` with `static_call_visible`); it is not another file's `private` type; it is not a `typealias`
/// (what an alias names is not indexed); and the project declares the member neither on the type nor on what it
/// inherits (`declares_member`). Every rule can only suppress an edge.
///
/// The edge carries no `refName` (an edge with one is turned back into a pending ref when its target is deleted, which
/// would duplicate the failed call still parked for the site), confidence 0.8 (below a qualified-name resolution's
/// 0.9: it names the type, not the member called) and `resolvedBy: swift-external-member`.
pub fn swift_unresolved_type_member_edges(
    refs: &[UnresolvedRef],
    ctx: &dyn ResolutionContext,
    memo: &SwiftMemo,
) -> Vec<Edge> {
    let t = SwiftTypes::new(ctx, memo);
    let mut edges = Vec::new();
    let mut seen = HashSet::new();
    for r in refs {
        if r.language != Language::Swift
            || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls)
            || !is_swift_type_member_call(&r.reference_name)
        {
            continue;
        }
        let Some((receiver, member)) = r.reference_name.rsplit_once('.') else {
            continue;
        };
        let type_name = receiver.rsplit('.').next().unwrap_or(receiver);
        let from = ctx.get_node_by_id(&r.from_node_id);
        let visible = |d: &shared_model::Node| t.static_call_visible(d, &r.file_path);
        let Some(decl) = t.declaration_for(type_name, receiver, r, from.as_ref(), Some(&visible))
        else {
            continue;
        };
        if decl.kind == NodeKind::TypeAlias
            || (decl.visibility == Some(Visibility::Private) && decl.file_path != r.file_path)
        {
            continue;
        }
        if t.declares_member(&decl, &t.type_path(&decl), member) {
            continue;
        }
        let key = (r.from_node_id.clone(), decl.id.clone(), r.line, r.column);
        if !seen.insert(key) {
            continue;
        }
        let mut metadata = Map::new();
        metadata.insert("resolvedBy".into(), json!("swift-external-member"));
        metadata.insert("confidence".into(), json!(0.8));
        edges.push(Edge {
            source: r.from_node_id.clone(),
            target: decl.id,
            kind: EdgeKind::References,
            metadata: Some(metadata),
            line: Some(r.line),
            column: Some(r.column),
            provenance: Some(Provenance::Heuristic),
        });
    }
    edges
}
