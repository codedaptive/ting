use std::path::Path;

use super::graph_need::GraphNeed;
use super::layer_graph_wait::layer_graph_wait;
use super::open_own_view::open_own_view;
use super::own_layer_key::own_layer_key;
use super::service_shared::ServiceShared;
use ::index::INDEXED_AT_COMMIT_KEY;
use ::repo_state::{scope_digest, Vcs, LAYER_SCOPE_DIGEST_KEY};
use ::store::registry::StoreState;

pub(super) fn own_layer_fresh(
    shared: &ServiceShared,
    vcs: &dyn Vcs,
    root: &Path,
    index_folder: Option<&str>,
) -> bool {
    let Ok(registry) = shared.registry.read() else {
        return false;
    };
    let key = own_layer_key(root, index_folder);
    let Some(current) = registry.own_layers.iter().find(|layer| layer.key == key).and_then(|layer| {
        layer.generations.iter().find(|generation| {
            Some(generation.generation) == layer.current_generation && generation.state == StoreState::Published
        })
    }) else {
        return false;
    };
    let GraphNeed::Ready(identities) = layer_graph_wait(shared, vcs, root, index_folder) else {
        return false;
    };
    if !identities.iter().rev().eq(&current.pins) {
        return false;
    }
    let Some(Ok(view)) = open_own_view(&shared.options.state_dir, &registry, vcs, root, index_folder) else {
        return false;
    };
    let Ok(head) = vcs.revision(root) else {
        return false;
    };
    let recorded = |key: &str| view.own_metadata(key).ok().flatten();
    recorded(INDEXED_AT_COMMIT_KEY) == Some(head.0)
        && recorded(LAYER_SCOPE_DIGEST_KEY) == Some(scope_digest(vcs, root))
}
