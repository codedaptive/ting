//! The override matching of `build_type_hierarchy`.

use std::collections::HashMap;

use ::shared_model::EdgeKind;
use ::shared_model::Node;
use ::shared_model::NodeKind;
use graph_reader::GraphReader;

use super::hierarchy_entry::HierarchyEntry;
use super::override_match::OverrideMatch;

/// Member kinds an override can be declared on.
const OVERRIDABLE_KINDS: [NodeKind; 4] = [
    NodeKind::Method,
    NodeKind::Function,
    NodeKind::Property,
    NodeKind::Field,
];

/// Ancestors whose members are read when matching overrides.
const MAX_OVERRIDE_ANCESTORS: usize = 12;

/// Members of `focus` whose name a member of one of its nearest `MAX_OVERRIDE_ANCESTORS` ancestors also declares,
/// matched against the nearest such ancestor. A name match inside a chain the graph already links, blind to
/// signatures: claiming the wrong overload is worse than naming which type also declares the name.
pub(super) fn match_overrides(
    reader: &dyn GraphReader,
    focus: &Node,
    ancestors: &[HierarchyEntry],
) -> Vec<OverrideMatch> {
    let mut result: Vec<OverrideMatch> = Vec::new();
    if ancestors.is_empty() {
        return result;
    }
    let own = members_of(reader, &[focus.id.clone()]);
    if own.is_empty() {
        return result;
    }
    let chain = &ancestors[..ancestors.len().min(MAX_OVERRIDE_ANCESTORS)];
    let chain_ids: Vec<String> = chain.iter().map(|a| a.node.id.clone()).collect();
    let base = members_of(reader, &chain_ids);
    // `chain` is nearest first and `members_of` keeps that order, so the first member of a name is the nearest.
    let mut by_name: HashMap<&str, (&Node, &str)> = HashMap::new();
    for (member, owner) in &base {
        by_name
            .entry(member.name.as_str())
            .or_insert((member, owner.as_str()));
    }
    for (member, _) in &own {
        if !OVERRIDABLE_KINDS.contains(&member.kind) {
            continue;
        }
        let Some(&(base_member, owner_id)) = by_name.get(member.name.as_str()) else {
            continue;
        };
        if base_member.id == member.id {
            continue;
        }
        let Some(owner) = chain.iter().find(|a| a.node.id == owner_id) else {
            continue;
        };
        let found = OverrideMatch {
            member_id: member.id.clone(),
            base_id: base_member.id.clone(),
            base_type_id: owner.node.id.clone(),
            base_type_name: owner.node.name.clone(),
            relation: owner.relation,
        };
        match result.iter_mut().find(|m| m.member_id == found.member_id) {
            Some(slot) => *slot = found,
            None => result.push(found),
        }
    }
    result
}

/// Direct `contains` children of `containers` with their container's id, in the containers' order, then by start
/// line.
fn members_of(reader: &dyn GraphReader, containers: &[String]) -> Vec<(Node, String)> {
    let edges = reader.outgoing_edges_from(containers, &[EdgeKind::Contains]);
    if edges.is_empty() {
        return Vec::new();
    }
    let ids: Vec<String> = edges.iter().map(|e| e.target.clone()).collect();
    let nodes = reader.nodes_by_ids(&ids);
    let rank = |id: &str| containers.iter().position(|c| c == id).unwrap_or(0);
    let mut out: Vec<(Node, String)> = edges
        .iter()
        .filter_map(|e| nodes.get(&e.target).map(|n| (n.clone(), e.source.clone())))
        .collect();
    out.sort_by(|a, b| {
        rank(&a.1)
            .cmp(&rank(&b.1))
            .then(a.0.start_line.cmp(&b.0.start_line))
    });
    out
}
