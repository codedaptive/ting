// codechi:test zut
use std::path::{Path, PathBuf};

use super::temp_dir;

#[test]
fn a_folder_borrows_as_a_path_and_clones_only_its_path() {
    let dir = temp_dir("cleanup-deref");
    let path: &Path = &dir;
    let copied: PathBuf = dir.clone();
    assert_eq!(copied, path);
    assert!(dir.is_dir());
}
