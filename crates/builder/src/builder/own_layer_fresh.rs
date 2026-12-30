use std::path::Path;

use super::current_generation::current_generation;
use super::graph_need::GraphNeed;
use super::layer_graph_wait::layer_graph_wait;
use super::open_own_view::open_own_view;
use super::own_generation_inputs::own_generation_inputs;
use super::own_layer_key::own_layer_key;
use super::paths_to_reconcile::paths_to_reconcile;
use super::same_shape::same_shape;
use super::service_shared::ServiceShared;
use crate::folder::index_folder as data_folder;
use ::index::overlay::{can_reuse, folder_is_sparse, FolderSparseness, REQUIRED_CHAIN_KEY};
use ::index::INDEXED_AT_COMMIT_KEY;
use ::repo_state::{
    choose_required_chain, count_pending_changes, indexed_dirty_paths, PendingChangeCounts, RequiredChain, Vcs,
};
use ::store::identity::RecordedIdentity;
use ::store::registry::StoreState;
use ::store::{LayeredStore, Store, StoreError};
use ::watcher::project_index::project_scan_config_in;

pub(super) fn own_layer_fresh(
    shared: &ServiceShared,
    vcs: &dyn Vcs,
    root: &Path,
    index_folder: Option<&str>,
) -> bool {
    let Ok((_, registry)) = shared.read_registry() else {
        return false;
    };
    let key = own_layer_key(root, data_folder(index_folder).as_deref());
    let Some(current) =
        current_generation(&registry, &key).filter(|generation| generation.state == StoreState::Published)
    else {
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
    if !at_head(&view, vcs, root)
        || !chain_shape_kept(&view, vcs, root)
        || !can_reuse(&view, vcs, root).is_ok_and(|reusable| reusable)
    {
        return false;
    }
    let store = view.into_store();
    sparse_set_kept(&store, vcs, root)
        && working_copy_reconciled(&store, vcs, root, &key.index_folder).is_ok_and(|reconciled| reconciled)
}

fn chain_shape_kept(view: &LayeredStore, vcs: &dyn Vcs, root: &Path) -> bool {
    let record = view.own_metadata(REQUIRED_CHAIN_KEY).ok().flatten();
    record.as_deref().and_then(RequiredChain::from_record).is_some_and(|recorded| {
        choose_required_chain(vcs, root, Some(&recorded)).is_ok_and(|chain| same_shape(&recorded, &chain))
    })
}

fn at_head(view: &LayeredStore, vcs: &dyn Vcs, root: &Path) -> bool {
    let recorded = view.own_metadata(INDEXED_AT_COMMIT_KEY).ok().flatten();
    vcs.revision(root).is_ok_and(|head| recorded == Some(head.0))
}

fn sparse_set_kept(store: &Store, vcs: &dyn Vcs, root: &Path) -> bool {
    let Ok(Some(RecordedIdentity::Own { inputs, .. })) = store.recorded_identity() else {
        return false;
    };
    let read = match folder_is_sparse(vcs, root) {
        FolderSparseness::Whole => true,
        FolderSparseness::Sparse => vcs.sparse_patterns(root).is_ok(),
        FolderSparseness::Unknown => false,
    };
    read && own_generation_inputs(vcs, root).is_ok_and(|now| now.sparse_membership == inputs.sparse_membership)
}

fn working_copy_reconciled(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
    index_folder: &str,
) -> Result<bool, StoreError> {
    let head = store.own_metadata(INDEXED_AT_COMMIT_KEY)?.unwrap_or_default();
    let paths = indexed_dirty_paths(store, &head)?.and_then(|recorded| paths_to_reconcile(vcs, root, recorded));
    count_pending_changes(root, store, &project_scan_config_in(root, index_folder), paths.as_deref())
        .map(|changes| changes == PendingChangeCounts::default())
}
