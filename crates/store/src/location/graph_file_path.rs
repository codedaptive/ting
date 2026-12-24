use std::path::{Path, PathBuf};

pub fn graph_file_path(state_dir: &Path, identity: &str) -> PathBuf {
    state_dir.join("graphs").join(format!("{identity}.db"))
}
