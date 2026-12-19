use super::{layers_dir, record_path};
use std::path::{Path, PathBuf};

pub fn layer_path(state_dir: &Path, canonical_root: &str) -> PathBuf {
    let record = record_path(state_dir, canonical_root);
    let mut path = layers_dir(state_dir);
    path.extend(record.file_name());
    path
}
