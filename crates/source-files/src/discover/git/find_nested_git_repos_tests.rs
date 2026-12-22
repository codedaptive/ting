// codechi:test zut
use std::fs;

use crate::discover::find_nested_git_repos;
use ccvcslib::GitVcs;

mod integration {
    use super::*;

    #[test]
    #[ignore = "real temp dir"]
    fn finds_repos_within_the_depth_cap_and_outside_default_ignored_folders() {
        let root = std::env::temp_dir().join(format!("tessera-nested-repos-{}", std::process::id()));
        for dir in ["d/a/.git", "d/a/inner/.git", "d/x/y/b/.git", "d/node_modules/dep/.git", "d/1/2/3/4/5/.git"] {
            fs::create_dir_all(root.join(dir)).unwrap();
        }
        let mut found = find_nested_git_repos(&GitVcs::default(), &crate::DiskFileSource, &root.join("d"), "d/", ".ccting");
        found.sort();
        assert_eq!(found, ["d/a/", "d/x/y/b/"]);
        fs::remove_dir_all(&root).unwrap();
    }
}
