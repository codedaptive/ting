// codechi:test zit
use std::fs;

use crate::discover::list_ignored_dirs;
use ccvcslib::GitVcs;

#[cfg(test)]
mod integration {
    use super::*;

    #[test]
    fn lists_the_repos_ignored_folders_and_nothing_outside_git() {
        let root = std::env::temp_dir().join(format!("tessera-list-ignored-{}", std::process::id()));
        fs::create_dir_all(root.join("repo/repos/a")).unwrap();
        fs::write(root.join("repo/repos/a/a.ts"), "x").unwrap();
        fs::write(root.join("repo/.gitignore"), "/repos/\n").unwrap();
        shared::test_repo::git(&root.join("repo"), &["init", "-q"]);
        assert_eq!(list_ignored_dirs(&GitVcs::default(), &root.join("repo")).unwrap(), ["repos/"]);
        fs::remove_dir_all(&root).unwrap();
    }
}
