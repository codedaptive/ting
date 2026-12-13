//! `in_set`: whether a node lies inside the deleted set (server spec rule 61). Tested through
//! find_orphaned_by_tests.rs.

use tool_orphans_graph::inside_of;
use tool_orphans_graph::RunState;
use tool_orphans_graph::Span;
use tool_orphans_model::OrphanNode;

/// Whether the node `id`, in `path` with `span`, is a set member or inside one (`orphans`' own-span test,
/// `inside_of`, against each member).
pub(super) fn in_set(st: &RunState<'_>, set: &[OrphanNode], id: &str, path: &str, span: &Span) -> bool {
    set.iter().any(|member| inside_of(st, member, id, path, span))
}
