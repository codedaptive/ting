use super::graph_need::GraphNeed;
use super::published_graph::published_graph;
use super::root_from_nothing::root_from_nothing;
use crate::{GraphKey, GraphTarget};
use ::store::registry::RegistryState;

pub(super) fn layer_graph_need(
    state: &RegistryState,
    repository: &str,
    dir: &str,
    outside_inputs_digest: &str,
    steps: &[(String, String, String)],
) -> GraphNeed {
    let mut identities: Vec<String> = Vec::with_capacity(steps.len());
    for (branch, commit, scope_digest) in steps {
        let key = GraphKey {
            repository: repository.to_owned(),
            commit: commit.clone(),
            parent: identities.last().cloned(),
            scope_digest: scope_digest.clone(),
        };
        match published_graph(state, &key, outside_inputs_digest).and_then(|graph| graph.identity.clone()) {
            Some(identity) => identities.push(identity),
            None => {
                let target = GraphTarget {
                    repository: key.repository,
                    dir: dir.to_owned(),
                    branch: branch.clone(),
                    commit: key.commit,
                    parent: key.parent,
                    scope_digest: key.scope_digest,
                };
                let from_nothing = root_from_nothing(state, &target);
                return GraphNeed::Prepare(target, from_nothing);
            }
        }
    }
    GraphNeed::Ready(identities)
}
