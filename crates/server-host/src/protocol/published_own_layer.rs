use crate::engine::Engine;
use ::shared::git::canonical_path;
use std::path::{Path, PathBuf};

pub(super) fn published_own_layer(
    engine: &Engine,
    start: &Path,
    exact: bool,
    own_layer_built: &dyn Fn(&Path) -> Option<bool>,
) -> Option<PathBuf> {
    let root = engine.vcs_root(start).filter(|root| !exact || canonical_path(root) == canonical_path(start))?;
    (own_layer_built(&root) == Some(true)).then_some(root)
}
