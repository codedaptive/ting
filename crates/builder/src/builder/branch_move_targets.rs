use ::store::registry::{BranchNewest, BranchTip, RegistryState};

pub(super) fn branch_move_targets<'a>(
    state: &'a RegistryState,
    tips: &[(String, BranchTip)],
) -> Vec<(&'a BranchNewest, String)> {
    state
        .branches
        .iter()
        .filter_map(|newest| {
            let (_, tip) = tips
                .iter()
                .find(|(repository, tip)| *repository == newest.repository && tip.branch == newest.branch)?;
            let graph = state.graphs.iter().find(|graph| graph.identity.as_deref() == Some(newest.identity.as_str()))?;
            (graph.commit != tip.commit).then(|| (newest, tip.commit.clone()))
        })
        .collect()
}
