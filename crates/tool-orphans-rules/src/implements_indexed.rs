//! `implements_indexed`: the indexed-conformance check (fork orphans.ts `implementsIndexed`), and `indexed_holder`,
//! the type it found.

use tool_orphans_graph::cached_nodes;
use tool_orphans_graph::file_parse;
use tool_orphans_graph::RunState;
use tool_orphans_model::OrphanNode;
use std::collections::{BTreeSet, HashSet};
use graph_data::GraphError;

/// How many `implements` / `extends` hops the check follows; a longer chain is not followed past it. A cycle needs no
/// bound: each type is visited once.
const CONFORMANCE_DEPTH: usize = 5;

/// Whether `indexed_holder` finds a type holding `s.name`: the yes or no the implementation rules need.
pub(super) fn implements_indexed(st: &mut RunState<'_>, s: &OrphanNode, starts: &[OrphanNode]) -> Result<bool, GraphError> {
    Ok(indexed_holder(st, s, starts)?.is_some())
}

/// The first type reached from `starts` over `implements` / `extends` edges, within `CONFORMANCE_DEPTH` hops, that
/// holds an indexed member named `s.name`, or is a Swift protocol whose parsed body declares a requirement of that
/// name; `None` when no such type is reached. A Swift protocol with no parse, or no declaration at its position,
/// proves nothing. Reach names the member it holds (`orphans::reach`).
pub fn indexed_holder(
    st: &mut RunState<'_>,
    s: &OrphanNode,
    starts: &[OrphanNode],
) -> Result<Option<OrphanNode>, GraphError> {
    let mut seen: HashSet<String> = starts.iter().map(|t| t.id.clone()).collect();
    let mut frontier: Vec<String> = starts.iter().map(|t| t.id.clone()).collect();
    for _ in 0..CONFORMANCE_DEPTH {
        if frontier.is_empty() {
            break;
        }
        load_conformances(st, &frontier)?;
        let mut next = Vec::new();
        for id in &frontier {
            for target in st.conformances.get(id).into_iter().flatten() {
                if seen.insert(target.clone()) {
                    next.push(target.clone());
                }
            }
        }
        if next.is_empty() {
            return Ok(None);
        }
        load_members(st, &next)?;
        for t in cached_nodes(st, &next)? {
            if st.members.get(&t.id).is_some_and(|names| names.contains(&s.name)) {
                return Ok(Some(t));
            }
            if is_swift_protocol(&t) && protocol_requirements(st, &t).is_some_and(|names| names.contains(&s.name)) {
                return Ok(Some(t));
            }
        }
        frontier = next;
    }
    Ok(None)
}

fn load_conformances(st: &mut RunState<'_>, ids: &[String]) -> Result<(), GraphError> {
    let missing: Vec<String> = ids.iter().filter(|id| !st.conformances.contains_key(*id)).cloned().collect();
    if missing.is_empty() {
        return Ok(());
    }
    let mut got = st.store.conformances(&missing)?;
    for id in missing {
        let targets = got.remove(&id).unwrap_or_default();
        st.conformances.insert(id, targets);
    }
    Ok(())
}

fn load_members(st: &mut RunState<'_>, ids: &[String]) -> Result<(), GraphError> {
    let missing: Vec<String> = ids.iter().filter(|id| !st.members.contains_key(*id)).cloned().collect();
    if missing.is_empty() {
        return Ok(());
    }
    let mut got = st.store.member_names(&missing)?;
    for id in missing {
        let names = got.remove(&id).unwrap_or_default();
        st.members.insert(id, names);
    }
    Ok(())
}

/// A Swift protocol (an `interface` or `protocol` node of language swift): its function requirements are not nodes.
fn is_swift_protocol(t: &OrphanNode) -> bool {
    t.language == "swift" && (t.kind == "interface" || t.kind == "protocol")
}

/// The requirement names the protocol's body declares in the Swift parse, or `None` when that parse, or the
/// declaration in it, is unavailable.
fn protocol_requirements(st: &mut RunState<'_>, t: &OrphanNode) -> Option<BTreeSet<String>> {
    let row = t.start_line.checked_sub(1)?;
    let parse = file_parse(st, "swift", &t.path)?;
    let decls = parse.decls_at(row, Some(t.start_column), &t.name);
    decls.into_iter().find_map(|d| d.requirements.clone())
}
