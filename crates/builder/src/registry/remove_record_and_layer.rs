use super::{record_path, removal_outcome::removal_outcome, store_layer::store_layer};
use std::io;
use std::path::Path;

pub(super) fn remove_record_and_layer(state_dir: &Path, canonical_root: &str) -> io::Result<bool> {
    let removed = removal_outcome(std::fs::remove_file(record_path(state_dir, canonical_root)))?;
    store_layer(state_dir, canonical_root, None)?;
    Ok(removed)
}
