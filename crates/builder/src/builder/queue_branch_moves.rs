use std::path::Path;

use super::branch_move_targets::branch_move_targets;
use super::branch_tips_now::branch_tips_now;
use super::chain_branches::chain_branches;
use super::moved_branch_parent::{moved_branch_parent, MovedBranchParent};
use super::parent_graph::parent_graph;
use super::pinned_branch_moves::pinned_branch_moves;
use super::root_from_nothing::root_from_nothing;
use super::service_shared::ServiceShared;
use crate::queue::published_graph;
use crate::GraphTarget;
use ::repo_state::{git_common_dir, outside_inputs_digest, try_commit_scope_digest, Revision, Vcs, VcsError};
use ::store::registry::RegistryState;

struct MovePass<'a> {
    registry: &'a RegistryState,
    vcs: &'a dyn Vcs,
    repository: &'a str,
    outside: &'a str,
    lineage: Vec<String>,
}

pub(super) fn queue_branch_moves(shared: &ServiceShared, folder: &Path, vcs: &dyn Vcs) {
    if ::repo_state::lineage_over_ceiling(vcs, folder).is_some() {
        return;
    }
    let Some(repository) = git_common_dir(vcs, folder).map(|dir| dir.to_string_lossy().into_owned()) else {
        return;
    };
    let registry = match shared.registry().read() {
        Ok(registry) => registry,
        Err(error) => return shared.log(&format!("could not read the graph registry for {}: {error}", folder.display())),
    };
    let read_through = Path::new(&repository);
    let mut branches: Vec<String> = registry
        .branches
        .iter()
        .filter(|newest| newest.repository == repository)
        .map(|newest| &newest.branch)
        .chain(registry.graphs.iter().filter(|graph| graph.repository == repository).flat_map(|graph| &graph.branches))
        .cloned()
        .collect();
    branches.sort();
    branches.dedup();
    let tips: Vec<_> = branch_tips_now(vcs, read_through, &branches)
        .into_iter()
        .map(|tip| (repository.clone(), tip))
        .collect();
    let outside = outside_inputs_digest(vcs, read_through);
    let pass = MovePass {
        registry: &registry,
        vcs,
        repository: &repository,
        outside: &outside,
        lineage: chain_branches(vcs, folder).unwrap_or_default(),
    };
    let pinned = pinned_branch_moves(&registry, &tips)
        .into_iter()
        .map(|(graph, branch, commit)| (branch, commit, graph.parent.as_deref()));
    let targets: Vec<(GraphTarget, bool)> = branch_move_targets(&registry, &tips)
        .into_iter()
        .map(|(newest, commit)| (newest.branch.as_str(), commit, newest.parent.as_deref()))
        .chain(pinned)
        .filter_map(|(branch, commit, parent)| {
            first_target(&pass, branch, &commit, parent)
                .map_err(|error| shared.log(&format!("could not prepare the graph of {branch} at {commit}: {error}")))
                .ok()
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
    let folder_root = folder.to_string_lossy();
    let mut refused = Vec::new();
    let mut state = shared.lock();
    for (target, from_nothing) in &targets {
        if state.graph_failed.contains(&target.key()) {
            continue;
        }
        if let Err(error) = state.queue.enqueue_graph(target, *from_nothing, &folder_root) {
            refused.push(format!("could not queue the graph of {} at {}: {error}", target.branch, target.commit));
        }
    }
    drop(state);
    shared.notify();
    refused.iter().for_each(|line| shared.log(line));
}

fn first_target(
    pass: &MovePass<'_>,
    branch: &str,
    commit: &str,
    recorded_parent: Option<&str>,
) -> Result<GraphTarget, String> {
    let dir = Path::new(pass.repository);
    let revision = Revision(commit.to_owned());
    let mut parent = None;
    if let Some(recorded) = recorded_parent {
        let below = parent_graph(pass.registry, recorded).map_err(|error| error.message().to_owned())?;
        let below_branch = pass
            .lineage
            .iter()
            .find(|name| below.branches.contains(name))
            .or_else(|| below.branches.first())
            .ok_or_else(|| format!("the parent graph {recorded} names no branch"))?;
        let base = base_with_tip(pass.vcs, dir, &revision, below_branch).map_err(|error| error.to_string())?;
        let moved_to = base.as_ref().filter(|base| base.0 != below.commit);
        let ahead = moved_to
            .map(|base| first_target(pass, below_branch, &base.0, below.parent.as_deref()))
            .transpose()?;
        let published = ahead
            .as_ref()
            .and_then(|target| published_graph(pass.registry, &target.key(), pass.outside))
            .and_then(|graph| graph.identity.as_deref());
        let base = base.as_ref().map(|base| base.0.as_str());
        parent = match (moved_branch_parent(recorded, &below.commit, base, published), ahead) {
            (MovedBranchParent::Use(identity), _) => Some(identity),
            (MovedBranchParent::WaitForParent, Some(ahead)) => return Ok(ahead),
            (MovedBranchParent::WaitForParent | MovedBranchParent::NoMergeBase, _) => {
                return Err(format!("it has no merge base with the tip of {below_branch}"));
            }
        };
    }
    Ok(GraphTarget {
        repository: pass.repository.to_owned(),
        dir: pass.repository.to_owned(),
        branch: branch.to_owned(),
        commit: commit.to_owned(),
        parent,
        scope_digest: try_commit_scope_digest(pass.vcs, dir, &revision).map_err(|error| error.to_string())?,
    })
}

fn base_with_tip(vcs: &dyn Vcs, dir: &Path, commit: &Revision, branch: &str) -> Result<Option<Revision>, VcsError> {
    match vcs.ref_value(dir, &format!("refs/heads/{branch}"))? {
        Some(tip) => vcs.merge_base(dir, commit, &tip),
        None => Ok(None),
    }
}
