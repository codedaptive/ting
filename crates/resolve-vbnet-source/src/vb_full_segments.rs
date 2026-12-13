//! `vb_full_segments`: a VB.NET node's full qualified name, as segments.

use resolve_base_model::context::ResolutionContext;
use shared_model::Node;

use crate::read_vb_project_info::read_vb_project_info;

/// `n`'s full qualified name as lowercased segments: its project's root namespace, then its qualified name split at
/// `::` and `.` (fork `fullSegments`, vbnet-receivers.ts:677-680).
pub fn vb_full_segments(n: &Node, ctx: &dyn ResolutionContext) -> Vec<String> {
    let mut segments = read_vb_project_info(&n.file_path, ctx).root;
    segments.extend(n.qualified_name.to_lowercase().split("::").flat_map(|s| s.split('.')).map(str::to_string));
    segments
}
