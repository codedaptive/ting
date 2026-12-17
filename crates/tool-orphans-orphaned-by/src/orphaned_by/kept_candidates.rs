//! `kept_candidates`: the candidates every use of which the set holds and that `orphans` would not exclude (server
//! spec rule 61, its first three conditions). Tested through find_orphaned_by_tests.rs.

use tool_orphans_graph::counted_uses;
use tool_orphans_rules::exclusion;
use tool_orphans_rules::Exclusion;
use tool_orphans_graph::external_by_type;
use tool_orphans_graph::RunState;
use tool_orphans_graph::Span;
use tool_orphans_model::{IncomingUse, OrphanNode};
use super::in_set::in_set;
use graph_data::GraphError;

/// The `candidates`, in order, that are neither in the set nor inside it, have at least one counted use
/// (`counted_uses`) with every one inside the set, and that `exclusion` keeps: not a test, an entry point or an
/// implementation, nor a constructor whose containing type still has a counted use outside the set.
pub(super) fn kept_candidates(
    st: &mut RunState<'_>,
    set: &[OrphanNode],
    candidates: &[OrphanNode],
) -> Result<Vec<OrphanNode>, GraphError> {
    let external = external_by_type(st, candidates)?;
    let mut kept = Vec::new();
    for c in candidates {
        let own = Span { start_line: c.start_line, start_column: c.start_column, end_line: c.end_line, end_column: c.end_column };
        if in_set(st, set, &c.id, &c.path, &own) {
            continue;
        }
        // Rule 61's "no counted use outside the set is a guess" holds whenever this test passes: there is none.
        let uses = counted_uses(st, c);
        if uses.is_empty() || !uses.iter().all(|u| use_in_set(st, set, u)) {
            continue;
        }
        let keep = match exclusion(st, c, &external)? {
            Exclusion::Kept(_) => true,
            Exclusion::Constructor => !container_used_outside(st, set, c),
            Exclusion::Test | Exclusion::Entry | Exclusion::Implementation => false,
        };
        if keep {
            kept.push(c.clone());
        }
    }
    Ok(kept)
}

/// Whether the use's source lies inside the set.
fn use_in_set(st: &RunState<'_>, set: &[OrphanNode], u: &IncomingUse) -> bool {
    let span = Span { start_line: u.source_start, start_column: u.source_start_column, end_line: u.source_end, end_column: u.source_end_column };
    in_set(st, set, &u.source, &u.source_path, &span)
}

/// Whether one of `c`'s containing types has a counted use from outside the set: the type is still used once the set
/// is gone.
fn container_used_outside(st: &mut RunState<'_>, set: &[OrphanNode], c: &OrphanNode) -> bool {
    let types = st.containing.get(&c.id).cloned().unwrap_or_default();
    types.iter().any(|t| counted_uses(st, t).iter().any(|u| !use_in_set(st, set, u)))
}
