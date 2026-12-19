use std::path::{Path, PathBuf};

pub(crate) fn layers_dir(state_dir: &Path) -> PathBuf {
    state_dir.join("project-layers")
}
