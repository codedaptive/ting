use std::path::Path;

use super::{
    indexed_dirty_paths, try_scope_digest, LayerScope, INDEXED_DIRTY_PATHS_KEY, LAYER_SCOPE_DIGEST_KEY,
};
use crate::{Revision, Vcs};
use ::store::schema::INDEXED_AT_COMMIT_KEY;
use ::store::{IndexCompletion, StateRead, Store, StoreError};

pub fn read_layer_scope(
    store: &Store,
    vcs: &dyn Vcs,
    root: &Path,
) -> Result<Option<LayerScope>, StoreError> {
    let StateRead::Read { states, .. } = store.read_one_state(|_| Ok(()))? else {
        return Ok(None);
    };
    if states.len() < 2 || store.own_completion()? != IndexCompletion::Complete {
        return Ok(None);
    }
    let Some(recorded) = store.own_metadata(INDEXED_AT_COMMIT_KEY)?.filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if store.own_metadata(INDEXED_DIRTY_PATHS_KEY)?.is_none() {
        return Ok(None);
    }
    let Some(previous) = indexed_dirty_paths(store, &recorded)? else {
        return Ok(None);
    };
    let Some(digest) = store.own_metadata(LAYER_SCOPE_DIGEST_KEY)?.filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if !try_scope_digest(vcs, root).is_ok_and(|current| current == digest) {
        return Ok(None);
    }
    Ok(Some(LayerScope {
        recorded: Revision(recorded),
        previous,
        held: store.held_paths()?,
    }))
}
