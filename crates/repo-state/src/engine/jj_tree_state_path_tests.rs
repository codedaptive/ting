// codechi:test zut
use std::path::{Path, PathBuf};

use super::jj_tree_state_path::jj_tree_state_path;

#[test]
fn jj_tree_state_path_locates_the_working_copy_tree_state() {
    assert_eq!(jj_tree_state_path(Path::new("/w")), PathBuf::from("/w/.jj/working_copy/tree_state"));
}
