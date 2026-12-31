use super::{record_lock_wait::LOCK_WAIT, remove_record_and_layer::remove_record_and_layer, with_record_lock};
use shared::git::canonical_path;
use std::io;
use std::path::Path;

pub fn unregister_project(state_dir: &Path, root: &Path) -> io::Result<bool> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    with_record_lock(state_dir, &canonical, LOCK_WAIT, || remove_record_and_layer(state_dir, &canonical))
}
