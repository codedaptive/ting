// codechi:test rit
//! Tests of `unregister_project`: real record files in a temp dir.

use super::root_string::root_string;
use super::{record_path, unregister_project};
use repo_state::git::temp_dir;
use std::fs;

mod integration {
    use super::*;

    #[test]
    fn zit_unregister_propagates_error_for_directory_at_record_path() {
        let tree = temp_dir("registry-remove-directory");
        let path = record_path(&tree, &root_string(&tree));
        fs::create_dir_all(&path).unwrap();
        assert!(unregister_project(&tree, &tree).is_err());
        assert!(path.is_dir());
    }
}
