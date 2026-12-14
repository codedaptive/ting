//! `conforming_types`: the types whose conformances count for a member (fork orphans.ts `conformingTypes`).

use super::run_state::RunState;
use super::swift_group::swift_group;
use tool_orphans_model::OrphanNode;
use super::member_kinds::MEMBER_KINDS;
use std::collections::{HashMap, HashSet};
use graph_data::GraphError;

/// `s`'s containing types (via `contains`) and, for a Swift type, every node of its Swift group: each once, in
/// first-seen order.
pub fn conforming_types(st: &mut RunState<'_>, s: &OrphanNode) -> Vec<OrphanNode> {
    let mut out: Vec<OrphanNode> = Vec::new();
    for t in st.containing.get(&s.id).cloned().unwrap_or_default() {
        let joined = if t.language == "swift" { swift_group(st, &t) } else { Vec::new() };
        for node in std::iter::once(t).chain(joined) {
            if !out.iter().any(|seen| seen.id == node.id) {
                out.push(node);
            }
        }
    }
    out
}

/// The external conformances, by type id, of the conforming types of every method or function in `nodes`, read in
/// one `external_conformances` batch over those type ids, each once.
pub fn external_by_type(
    st: &mut RunState<'_>,
    nodes: &[OrphanNode],
) -> Result<HashMap<String, Vec<String>>, GraphError> {
    let mut member_types = Vec::new();
    let mut seen = HashSet::new();
    for s in nodes.iter().filter(|s| MEMBER_KINDS.contains(&s.kind.as_str())) {
        member_types.extend(conforming_types(st, s).into_iter().map(|t| t.id).filter(|id| seen.insert(id.clone())));
    }
    st.store.external_conformances(&member_types)
}
