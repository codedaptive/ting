use std::path::{Path, PathBuf};

use super::sidecar_path::sidecar_path;

pub fn seed_staged_search_path(staged: &Path, tier: &str) -> PathBuf {
    sidecar_path(staged, &format!("-search{tier}.db"))
}
