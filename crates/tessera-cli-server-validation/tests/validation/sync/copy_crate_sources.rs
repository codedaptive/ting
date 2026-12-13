//! `copy_crate_sources`: a copy of each workspace crate's `src/` folder for the sync measurements.

use std::fs;
use std::path::Path;

/// Copies each workspace crate's `src/` folder to `to/<crate>/src` for the measurements.
pub fn copy_crate_sources(to: &Path) {
    for entry in fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()).unwrap() {
        let entry = entry.unwrap();
        let src = entry.path().join("src");
        if src.is_dir() {
            copy_tree(&src, &to.join(entry.file_name()).join("src"));
        }
    }
}

/// Copies the folder `from` to `to`, recursively.
fn copy_tree(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_tree(&entry.path(), &target);
        } else {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}
