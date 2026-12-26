use std::collections::HashSet;

use ::store::registry::{BranchTip, GraphRecord, RegistryState};

pub(super) fn pinned_branch_moves<'a>(
    state: &'a RegistryState,
    tips: &[(String, BranchTip)],
) -> Vec<(&'a GraphRecord, &'a str, String)> {
    let pinned: HashSet<&str> = state
        .own_layers
        .iter()
        .flat_map(|layer| {
            layer.generations.iter().filter(move |generation| Some(generation.generation) == layer.current_generation)
        })
        .flat_map(|generation| generation.pins.iter().map(String::as_str))
        .collect();
    state
        .graphs
        .iter()
        .filter(|graph| graph.identity.as_deref().is_some_and(|identity| pinned.contains(identity)))
        .flat_map(|graph| graph.branches.iter().map(move |branch| (graph, branch.as_str())))
        .filter(|(graph, branch)| {
            !state.branches.iter().any(|newest| newest.repository == graph.repository && newest.branch == *branch)
        })
        .filter_map(|(graph, branch)| {
            let (_, tip) = tips
                .iter()
                .find(|(repository, tip)| *repository == graph.repository && tip.branch == branch)?;
            (graph.commit != tip.commit).then(|| (graph, branch, tip.commit.clone()))
        })
        .collect()
}
