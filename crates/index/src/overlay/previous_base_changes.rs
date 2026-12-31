use std::collections::BTreeSet;
use std::path::Path;

use super::base_changed_paths::base_changed_paths;
use super::layer_base_commit_key::LAYER_BASE_COMMIT_KEY;
use super::layer_base_from::layer_base_from;
use super::OverlayError;
use crate::INDEXED_AT_COMMIT_KEY;
use ::repo_state::{Revision, Vcs};
use ::store::Store;

pub(super) fn previous_base_changes(
    handle: &Store,
    vcs: &dyn Vcs,
    folder: &Path,
    base: &Revision,
) -> Result<BTreeSet<String>, OverlayError> {
    let own = |key| handle.own_metadata(key).map_err(OverlayError::Store);
    let recorded = layer_base_from(own(LAYER_BASE_COMMIT_KEY)?, own(INDEXED_AT_COMMIT_KEY)?);
    base_changed_paths(vcs, folder, recorded.as_deref(), base).map_err(OverlayError::Vcs)
}
