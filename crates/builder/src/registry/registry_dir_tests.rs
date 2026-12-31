// codechi:test zut
use super::registry_dir;
use std::path::{Path, PathBuf};

#[test]
fn registry_dir_is_projects_under_state_dir() {
    assert_eq!(registry_dir(Path::new("/state")), PathBuf::from("/state/projects"));
}
