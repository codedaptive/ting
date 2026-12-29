use super::{current_generation::current_generation, own_layer_key_in};
use crate::projects::StatusLineageRow;
use ::repo_state::{choose_required_chain, commit_scope_digest, git_common_dir, read_folder_lineage};
use ::repo_state::{FolderLineage, RequiredChain, RequiredStep, Revision, Vcs};
use ::store::registry::{lineage_read, LineageStep, RegistryState, StoreState};
use std::cell::LazyCell;
use std::path::{Path, PathBuf};

pub fn status_lineage_rows(
    vcs: &dyn Vcs,
    state: &RegistryState,
    root: &Path,
    folder: Option<&str>,
) -> Option<Vec<StatusLineageRow>> {
    let FolderLineage::Layers(mut levels) = read_folder_lineage(vcs, root).ok()? else {
        return Some(Vec::new());
    };
    levels.pop();
    let key = own_layer_key_in(root, folder);
    let pins = current_generation(state, &key).map_or(&[][..], |record| record.pins.as_slice());
    let required = LazyCell::new(|| required_steps(vcs, root));
    let mut parent = None;
    let mut rows = Vec::with_capacity(levels.len());
    for (position, level) in levels.into_iter().enumerate() {
        let pinned = level.branch.as_deref().and_then(|branch| {
            ::builder::recorded_pinned_graph(state, pins, branch, parent.as_deref())
        });
        let branch = level.branch.unwrap_or_default();
        let (step, identity) = match pinned {
            Some(graph) => (
                LineageStep {
                    repository: graph.repository.clone(),
                    branch,
                    parent,
                    scope_digest: graph.scope_digest.clone(),
                },
                graph.identity.clone(),
            ),
            None => match &*required {
                Some((common, steps)) => {
                    let commit = steps.get(position).map(|step| &step.commit);
                    unpinned_step(vcs, state, common, commit, branch, parent)
                }
                None => (
                    LineageStep {
                        repository: String::new(),
                        branch,
                        parent,
                        scope_digest: String::new(),
                    },
                    None,
                ),
            },
        };
        let graphs = lineage_read(state, Some(&key), std::slice::from_ref(&step)).pop()?;
        rows.push(StatusLineageRow { step, graphs });
        parent = identity;
    }
    Some(rows)
}

fn required_steps(vcs: &dyn Vcs, root: &Path) -> Option<(PathBuf, Vec<RequiredStep>)> {
    let common = git_common_dir(vcs, root)?;
    let steps = match choose_required_chain(vcs, root, None) {
        Ok(RequiredChain::Layers { steps, .. }) => steps,
        _ => Vec::new(),
    };
    Some((common, steps))
}

fn unpinned_step(
    vcs: &dyn Vcs,
    state: &RegistryState,
    common: &Path,
    commit: Option<&Revision>,
    branch: String,
    parent: Option<String>,
) -> (LineageStep, Option<String>) {
    let step = LineageStep {
        repository: common.to_string_lossy().into_owned(),
        branch,
        parent,
        scope_digest: commit.map_or_else(String::new, |commit| {
            commit_scope_digest(vcs, common, commit)
        }),
    };
    let identity = commit.and_then(|commit| {
        state
            .graphs
            .iter()
            .filter(|graph| {
                graph.state == StoreState::Published
                    && graph.repository == step.repository
                    && graph.commit == commit.0
                    && graph.parent == step.parent
                    && graph.scope_digest == step.scope_digest
            })
            .max_by_key(|graph| graph.graph_id)?
            .identity
            .clone()
    });
    (step, identity)
}
