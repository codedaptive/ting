use std::path::{Path, PathBuf};

pub fn registry_file_path(state_dir: &Path) -> PathBuf {
    state_dir.join("ccting-graphs.db")
}
