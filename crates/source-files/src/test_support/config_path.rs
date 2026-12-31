use std::path::{Path, PathBuf};

use crate::PROJECT_CONFIG_FILENAME;

pub fn config_path(root: &Path) -> PathBuf {
    root.join(PROJECT_CONFIG_FILENAME)
}
