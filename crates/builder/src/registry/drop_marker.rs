use std::path::{Path, PathBuf};

pub(crate) fn drop_marker(state_dir: &Path, root: &Path) -> PathBuf {
    super::layer_path(state_dir, &root.to_string_lossy()).with_extension("drop-index")
}
