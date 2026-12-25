use std::path::Path;

use super::graph_need::GraphNeed;
use super::layer_graph_need::layer_graph_need;
use super::service_shared::ServiceShared;
use ::repo_state::{choose_required_chain, commit_scope_digest, git_common_dir, outside_inputs_digest, RequiredChain, Vcs};

pub(super) fn layer_graph_wait(shared: &ServiceShared, vcs: &dyn Vcs, folder: &Path) -> GraphNeed {
    let Ok(RequiredChain::Layers { steps, .. }) = choose_required_chain(vcs, folder, None) else {
        return GraphNeed::Ready;
    };
    let Some(repository) = git_common_dir(vcs, folder).map(|dir| dir.to_string_lossy().into_owned()) else {
        return GraphNeed::Ready;
    };
    let read_through = Path::new(&repository);
    let Some(steps) = steps
        .into_iter()
        .map(|step| {
            let scope = commit_scope_digest(vcs, read_through, &step.commit);
            Some((step.branch?, step.commit.0, scope))
        })
        .collect::<Option<Vec<_>>>()
    else {
        return GraphNeed::Ready;
    };
    match shared.registry.read() {
        Ok(state) => {
            let outside = outside_inputs_digest(vcs, read_through);
            layer_graph_need(&state, &repository, &repository, &outside, &steps)
        }
        Err(error) => {
            shared.log(&format!("could not read the graph registry for {}: {error}", folder.display()));
            GraphNeed::Ready
        }
    }
}
