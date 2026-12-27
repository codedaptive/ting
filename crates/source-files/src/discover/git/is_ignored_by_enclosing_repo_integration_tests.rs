// codechi:test zit
use std::fs;

use crate::discover::is_ignored_by_enclosing_repo;
use ccvcslib::GitVcs;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn is_true_only_for_a_folder_its_repo_ignores() {
        let root = std::env::temp_dir().join(format!("tessera-enclosing-{}", std::process::id()));
        fs::create_dir_all(root.join("child")).unwrap();
        fs::create_dir_all(root.join("kept")).unwrap();
        fs::write(root.join(".gitignore"), "/child/\n").unwrap();
        shared::test_repo::git(&root, &["init", "-q"]);
        assert!(is_ignored_by_enclosing_repo(&GitVcs::default(), &root.join("child")));
        assert!(!is_ignored_by_enclosing_repo(&GitVcs::default(), &root.join("kept")));
        fs::remove_dir_all(&root).unwrap();
    }
}
