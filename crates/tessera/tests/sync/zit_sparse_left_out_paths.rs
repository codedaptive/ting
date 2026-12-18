// codechi:test zit

use std::collections::HashSet;

use ::repo_state::{left_out_paths, GitVcs};

use crate::support::{git, temp_tree, write};

#[test]
fn zit_sparse_folder_left_out_paths_are_the_paths_outside_its_cone() {
    let tree = temp_tree("sparse-left-out-paths");
    let folder = tree.root.join("repo");
    write(&folder, "inside/held.rs", "pub fn held() {}\n");
    write(&folder, "outside/left.rs", "pub fn left() {}\n");
    write(&folder, "outside/nested/also.rs", "pub fn also() {}\n");
    write(&folder, "root.rs", "pub fn root() {}\n");
    git(&folder, &["init", "-q"]);
    git(&folder, &["add", "."]);
    git(&folder, &["commit", "-q", "-m", "fixture"]);
    git(&folder, &["sparse-checkout", "set", "--cone", "inside"]);
    assert!(folder.join("inside/held.rs").is_file());
    assert!(folder.join("root.rs").is_file());
    assert!(!folder.join("outside/left.rs").exists());
    assert_eq!(
        left_out_paths(&GitVcs::default(), &folder),
        HashSet::from(["outside/left.rs".to_owned(), "outside/nested/also.rs".to_owned()]),
        "spec 26-28: only tracked paths outside the cone are left out"
    );
}
