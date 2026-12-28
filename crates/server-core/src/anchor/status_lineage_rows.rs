use super::{current_generation::current_generation, own_layer_key_in};
use crate::projects::StatusLineageRow;
use ::repo_state::{choose_required_chain, commit_scope_digest, git_common_dir, read_folder_lineage};
use ::repo_state::{FolderLineage, RequiredChain, Vcs};
use ::store::registry::{lineage_read, LineageStep, RegistryState};
use std::path::Path;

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
    let mut parent = None;
    let mut rows = Vec::with_capacity(levels.len());
    for level in levels {
        let Some(branch) = level.branch else { break };
        let pinned = ::builder::recorded_pinned_graph(state, pins, &branch, parent.as_deref());
        let step = match pinned {
            Some(graph) => LineageStep {
                repository: graph.repository.clone(),
                branch,
                parent,
                scope_digest: graph.scope_digest.clone(),
            },
            None => {
                let Some(step) = required_step(vcs, root, branch, parent) else { break };
                step
            }
        };
        let graphs = lineage_read(state, Some(&key), std::slice::from_ref(&step)).pop()?;
        rows.push(StatusLineageRow { step, graphs });
        parent = pinned.and_then(|graph| graph.identity.clone());
        if parent.is_none() {
            break;
        }
    }
    Some(rows)
}

fn required_step(vcs: &dyn Vcs, root: &Path, branch: String, parent: Option<String>) -> Option<LineageStep> {
    let common = git_common_dir(vcs, root)?;
    let RequiredChain::Layers { steps, .. } = choose_required_chain(vcs, root, None).ok()? else {
        return None;
    };
    let required = steps.iter().find(|step| step.branch.as_ref() == Some(&branch))?;
    Some(LineageStep {
        repository: common.to_string_lossy().into_owned(),
        scope_digest: commit_scope_digest(vcs, &common, &required.commit),
        branch,
        parent,
    })
}
