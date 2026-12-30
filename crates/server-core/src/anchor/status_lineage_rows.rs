use super::{current_generation::current_generation, own_layer_key_in};
use crate::projects::{StatusLineageRow, StatusLineageRowGraph};
use ::repo_state::{choose_required_chain, commit_scope_digest_with_facts, commit_scope_rules};
use ::repo_state::{git_common_dir, read_folder_lineage};
use ::repo_state::{FolderLineage, RequiredChain, RequiredStep, Revision, Vcs};
use ::store::registry::{lineage_read, LineageGraph, LineageStep, RegistryState};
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
        let (repository, scope_digest, identity) = match pinned {
            Some(graph) => (
                graph.repository.clone(),
                Some(graph.scope_digest.clone()),
                graph.identity.clone(),
            ),
            None => match &*required {
                Some((common, rules, outside, steps)) => {
                    let commit = steps.get(position).map(|step| &step.commit);
                    unpinned_key(vcs, state, common, rules, outside, commit, parent.as_deref())
                }
                None => (String::new(), None, None),
            },
        };
        let step = LineageStep {
            repository,
            branch: level.branch.clone().unwrap_or_default(),
            parent,
            scope_digest: scope_digest.clone().unwrap_or_default(),
        };
        let graphs = lineage_read(state, Some(&key), std::slice::from_ref(&step)).pop()?;
        rows.push(StatusLineageRow {
            branch: level.branch,
            parent: step.parent,
            scope_digest,
            newest: graphs.newest.map(|graph| row_graph(state, graph)),
            in_progress: graphs.in_progress.map(|graph| row_graph(state, graph)),
            pinned: graphs.pinned.map(|graph| row_graph(state, graph)),
        });
        parent = identity;
    }
    Some(rows)
}

fn required_steps(vcs: &dyn Vcs, root: &Path) -> Option<(PathBuf, String, String, Vec<RequiredStep>)> {
    let common = git_common_dir(vcs, root)?;
    let rules = commit_scope_rules(vcs, &common).ok()?;
    let outside = ::repo_state::outside_inputs_digest(vcs, &common);
    let steps = match choose_required_chain(vcs, root, None) {
        Ok(RequiredChain::Layers { steps, .. }) => steps,
        _ => Vec::new(),
    };
    Some((common, rules, outside, steps))
}

fn unpinned_key(
    vcs: &dyn Vcs,
    state: &RegistryState,
    common: &Path,
    rules: &str,
    outside: &str,
    commit: Option<&Revision>,
    parent: Option<&str>,
) -> (String, Option<String>, Option<String>) {
    let repository = common.to_string_lossy().into_owned();
    let scope_digest = commit.map(|commit| {
        commit_scope_digest_with_facts(rules, |name| {
            vcs.file_bytes_at_revision(common, commit, name).ok().flatten()
        })
    });
    let identity = commit
        .zip(scope_digest.as_deref())
        .and_then(|(commit, scope_digest)| {
            let key = ::builder::GraphKey {
                repository: repository.clone(),
                commit: commit.0.clone(),
                parent: parent.map(str::to_owned),
                scope_digest: scope_digest.to_owned(),
            };
            ::builder::published_graph(state, &key, outside)?
                .identity
                .clone()
        });
    (repository, scope_digest, identity)
}

fn row_graph(state: &RegistryState, graph: LineageGraph) -> StatusLineageRowGraph {
    StatusLineageRowGraph {
        identity: state
            .graphs
            .iter()
            .find(|record| record.graph_id == graph.graph_id)
            .and_then(|record| record.identity.clone()),
        commit: graph.commit,
        state: graph.state,
    }
}
