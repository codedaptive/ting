// codechi:test zit
//! The public index directory path uses the same live naming policy as the database path.

use super::{database_path, index_dir};
use crate::test_dir::TestDir;

#[test]
fn shares_the_existing_database_paths_directory_without_creating_it() {
    let root = TestDir::new("directory-path");
    let actual = index_dir(root.path());
    assert_eq!(Some(actual.as_path()), database_path(root.path()).parent());
    assert!(!actual.exists());
}
