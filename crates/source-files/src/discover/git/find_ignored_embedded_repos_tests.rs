// codechi:test zit
use std::fs;

use crate::discover::find_ignored_embedded_repos;
use ::shared::GitignoreRules;
use ccvcslib::GitVcs;

mod integration {
    use super::*;

    #[test]
    fn finds_only_opted_in_repos_under_ignored_folders() {
        let root = std::env::temp_dir().join(format!("tessera-ignored-embedded-{}", std::process::id()));
        for repo in ["repos/a", "repos/b"] {
            fs::create_dir_all(root.join(repo)).unwrap();
            shared::test_repo::git(&root.join(repo), &["init", "-q"]);
        }
        fs::write(root.join(".gitignore"), "/repos/\n").unwrap();
        shared::test_repo::git(&root, &["init", "-q"]);
        let vcs = GitVcs::default();
        assert!(find_ignored_embedded_repos(&vcs, &crate::DiskFileSource, &root, None, "", ".ccting").unwrap().is_empty());
        let child = GitignoreRules::from_lines(&["repos/a/"]);
        assert_eq!(
            find_ignored_embedded_repos(&vcs, &crate::DiskFileSource, &root, Some(&child), "", ".ccting").unwrap(),
            ["repos/a/"]
        );
        let parent = GitignoreRules::from_lines(&["repos/"]);
        let mut all = find_ignored_embedded_repos(&vcs, &crate::DiskFileSource, &root, Some(&parent), "", ".ccting").unwrap();
        all.sort();
        assert_eq!(all, ["repos/a/", "repos/b/"]);
        fs::remove_dir_all(&root).unwrap();
    }
}
