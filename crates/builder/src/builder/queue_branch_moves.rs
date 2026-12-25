use std::path::Path;

use super::branch_move_targets::branch_move_targets;
use super::branch_tips_now::branch_tips_now;
use super::published_graph::published_graph;
use super::root_from_nothing::root_from_nothing;
use super::service_shared::ServiceShared;
use crate::GraphTarget;
use ::repo_state::{commit_scope_digest, git_common_dir, outside_inputs_digest, Revision, Vcs};

pub(super) fn queue_branch_moves(shared: &ServiceShared, folder: &Path, vcs: &dyn Vcs) {
    let Some(repository) = git_common_dir(vcs, folder).map(|dir| dir.to_string_lossy().into_owned()) else {
        return;
    };
    let registry = match shared.registry.read() {
        Ok(registry) => registry,
        Err(error) => return shared.log(&format!("could not read the graph registry for {}: {error}", folder.display())),
    };
    let read_through = Path::new(&repository);
    let mut branches: Vec<String> = registry
        .branches
        .iter()
        .filter(|newest| newest.repository == repository)
        .map(|newest| newest.branch.clone())
        .collect();
    branches.sort();
    branches.dedup();
    let tips: Vec<_> = branch_tips_now(vcs, read_through, &branches)
        .into_iter()
        .map(|tip| (repository.clone(), tip))
        .collect();
    let outside = outside_inputs_digest(vcs, read_through);
    let targets: Vec<(GraphTarget, bool)> = branch_move_targets(&registry, &tips)
        .into_iter()
        .map(|(newest, commit)| GraphTarget {
            repository: repository.clone(),
            dir: repository.clone(),
            branch: newest.branch.clone(),
            scope_digest: commit_scope_digest(vcs, read_through, &Revision(commit.clone())),
            commit,
            parent: newest.parent.clone(),
        })
        .filter(|target| published_graph(&registry, &target.key(), &outside).is_none())
        .map(|target| {
            let from_nothing = root_from_nothing(&registry, &target);
            (target, from_nothing)
        })
        .collect();
    if targets.is_empty() {
        return;
    }
    let mut refused = Vec::new();
    let mut state = shared.lock();
    for (target, from_nothing) in &targets {
        if state.graph_failed.contains(&target.key()) {
            continue;
        }
        if let Err(error) = state.queue.enqueue_graph(target, *from_nothing) {
            refused.push(format!("could not queue the graph of {} at {}: {error}", target.branch, target.commit));
        }
    }
    drop(state);
    shared.notify();
    refused.iter().for_each(|line| shared.log(line));
}
