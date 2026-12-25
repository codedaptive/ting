use std::path::Path;

use super::{layer_path, own_layer_folder};
use ::repo_state::Vcs;
use ::shared::git::canonical_path;

pub fn copy_in_applies(state_dir: &Path, vcs: &dyn Vcs, root: &Path) -> bool {
    let canonical = canonical_path(root);
    matches!(layer_path(state_dir, &canonical.to_string_lossy()).try_exists(), Ok(false))
        && !own_layer_folder(vcs, &canonical)
}
