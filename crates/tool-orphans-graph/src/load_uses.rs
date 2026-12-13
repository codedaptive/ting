//! `load_uses`: the Swift type groups and the incoming uses of everything checked (fork orphans.ts `findOrphans`,
//! "same-named type groups" and "counted uses").

use super::load_ancestors::load_ancestors;
use super::run_state::RunState;
use super::swift_group::swift_group;
use super::type_kinds::TYPE_KINDS;
use tool_orphans_model::OrphanNode;
use std::collections::HashSet;
use store::StoreError;

/// Edge kinds that are never a use: a container holding a symbol, a module exporting it.
const NOT_A_USE: [&str; 2] = ["contains", "exports"];

/// Loads the same-named type nodes of every Swift type that may group (added types and containing types), then the
/// incoming uses of the added symbols and of those groups' nodes in one read, `contains` and `exports` edges dropped,
/// and the `contains` ancestry of every use's source. Needs `load_containers` first.
pub(super) fn load_uses(st: &mut RunState<'_>, added: &[OrphanNode]) -> Result<(), StoreError> {
    let mut needing: Vec<OrphanNode> = added.iter().filter(|n| TYPE_KINDS.contains(&n.kind.as_str())).cloned().collect();
    for s in added {
        needing.extend(st.containing.get(&s.id).cloned().unwrap_or_default());
    }
    let mut keys: Vec<String> = Vec::new();
    for t in needing.iter().filter(|t| t.language == "swift") {
        if !keys.contains(&t.name) {
            keys.push(t.name.clone());
        }
    }
    if !keys.is_empty() {
        for t in st.store.types_named(&keys, &TYPE_KINDS)? {
            st.nodes.entry(t.id.clone()).or_insert_with(|| t.clone());
            st.groups.entry((t.language.clone(), t.name.clone())).or_default().push(t);
        }
    }
    let mut targets: Vec<String> = added.iter().map(|n| n.id.clone()).collect();
    let mut seen: HashSet<String> = targets.iter().cloned().collect();
    for t in &needing {
        for g in swift_group(st, t) {
            if seen.insert(g.id.clone()) {
                targets.push(g.id);
            }
        }
    }
    for u in st.store.incoming_uses(&targets)? {
        if !NOT_A_USE.contains(&u.kind.as_str()) {
            st.uses.entry(u.target.clone()).or_default().push(u);
        }
    }
    let sources: Vec<String> = st.uses.values().flatten().map(|u| u.source.clone()).collect();
    load_ancestors(st, &sources)
}
