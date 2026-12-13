//! `prefer_vb_project`: nodes ordered by how near a reference they are declared.

use resolve_base_model::context::ResolutionContext;
use resolve_base_model::types::UnresolvedRef;
use shared_model::Node;

use crate::same_vb_project::same_vb_project;

/// `nodes` with those in the reference's own file first, then those in its VB.NET project, then the rest, each group
/// in its given order (fork `preferVbProject`, vbnet-receivers.ts:934-946).
pub fn prefer_vb_project(nodes: Vec<Node>, r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Vec<Node> {
    if nodes.len() < 2 {
        return nodes;
    }
    let (file, others): (Vec<Node>, Vec<Node>) = nodes.into_iter().partition(|n| n.file_path == r.file_path);
    let (project, rest): (Vec<Node>, Vec<Node>) =
        others.into_iter().partition(|n| same_vb_project(&n.file_path, &r.file_path, ctx));
    file.into_iter().chain(project).chain(rest).collect()
}
