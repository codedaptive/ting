use std::path::Path;

use super::graph_need::GraphNeed;
use super::layer_graph_need::layer_graph_need;
use super::recorded_required_chain::recorded_required_chain;
use super::service_shared::ServiceShared;
use ::repo_state::{
    choose_required_chain, git_common_dir, outside_inputs_digest, try_commit_scope_digest, RequiredChain, Vcs, VcsError,
};

pub(super) fn layer_graph_wait(
    shared: &ServiceShared,
    vcs: &dyn Vcs,
    folder: &Path,
    index_folder: Option<&str>,
) -> GraphNeed {
    let state = match shared.read_registry() {
        Ok((_, state)) => state,
        Err(error) => {
            return GraphNeed::Unread(format!(
                "could not read the graph registry for {}: {error}",
                folder.display()
            ));
        }
    };
    let recorded = recorded_required_chain(&shared.options.state_dir, &state, vcs, folder, index_folder);
    let steps = match choose_required_chain(vcs, folder, recorded.as_ref()) {
        Ok(RequiredChain::Layers { steps, .. }) => steps,
        Ok(RequiredChain::Flat | RequiredChain::OwnLayer) | Err(VcsError::NotAWorkingCopy) => {
            return GraphNeed::Ready(Vec::new());
        }
        Err(error) => {
            return GraphNeed::Unread(format!("could not read the chain of {}: {error}", folder.display()));
        }
    };
    let Some(repository) = git_common_dir(vcs, folder).map(|dir| dir.to_string_lossy().into_owned()) else {
        return GraphNeed::Unread(format!("could not read the repository of {}", folder.display()));
    };
    let read_through = Path::new(&repository);
    let mut scoped = Vec::with_capacity(steps.len());
    for step in steps {
        let Some(branch) = step.branch else {
            return GraphNeed::Unread(format!("a step of the chain of {} names no branch", folder.display()));
        };
        match try_commit_scope_digest(vcs, read_through, &step.commit) {
            Ok(scope) => scoped.push((branch, step.commit.0, scope)),
            Err(error) => {
                return GraphNeed::Unread(format!("could not read the scope of {branch} at {}: {error}", step.commit.0));
            }
        }
    }
    layer_graph_need(&state, &repository, &repository, &outside_inputs_digest(vcs, read_through), &scoped)
}
