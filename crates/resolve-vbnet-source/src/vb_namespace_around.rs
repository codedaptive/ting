//! `vb_namespace_around`: the namespace a line of a VB.NET file is in.

use resolve_base_model::context::ResolutionContext;
use shared_model::NodeKind;

use crate::read_vb_project_info::read_vb_project_info;
use crate::vb_nodes_by_qualified_name::vb_nodes_by_qualified_name;
use crate::vb_types_around::vb_types_around;

/// The namespace `line` of `file` is in, as lowercased full segments: the project's root namespace, then, when the
/// outermost type around the line has a `::` in its qualified name and the part before the first one is a namespace
/// node of the file (case aside), that part split at `.` (fork `namespaceAround`, vbnet-receivers.ts:877-886).
pub(crate) fn vb_namespace_around(file: &str, line: u32, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut segments = read_vb_project_info(file, ctx).root;
    let Some(outer) = vb_types_around(file, line, ctx).pop() else {
        return segments;
    };
    let Some(cut) = outer.qualified_name.find("::") else {
        return segments;
    };
    let head = outer.qualified_name[..cut].to_lowercase();
    let is_namespace = vb_nodes_by_qualified_name(file, ctx)
        .get(&head)
        .is_some_and(|nodes| nodes.iter().any(|n| n.kind == NodeKind::Namespace));
    if is_namespace {
        segments.extend(head.split('.').map(str::to_string));
    }
    segments
}
