use super::{OverlayError, LAYER_SCOPE_DIGEST_KEY};
use crate::engine::scope_digest;
use crate::INDEXED_DIRTY_PATHS_KEY;
use ::repo_state::Vcs;
use std::path::Path;
use ::store::LayeredStore;

pub(super) fn can_reuse(
    layer: &LayeredStore,
    vcs: &dyn Vcs,
    folder: &Path,
) -> Result<bool, OverlayError> {
    let own = |key| layer.own_metadata(key).map_err(OverlayError::Store);
    if own(INDEXED_DIRTY_PATHS_KEY)?.is_none() {
        return Ok(false);
    }
    if !own(LAYER_SCOPE_DIGEST_KEY)?
        .is_some_and(|digest| !digest.is_empty() && digest == scope_digest(vcs, folder))
    {
        return Ok(false);
    }
    Ok(true)
}
