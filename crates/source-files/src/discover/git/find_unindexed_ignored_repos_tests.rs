// codechi:test rit
use std::fs;

use crate::discover::find_unindexed_ignored_repos;
use crate::discover::ScanConfig;

#[test]
#[ignore = "real temp dir"]
fn names_the_ignored_repos_not_opted_in() {
    let root = std::env::temp_dir().join(format!("tessera-unindexed-{}", std::process::id()));
    for repo in ["repos/a", "repos/b", "node_modules/dep"] {
        fs::create_dir_all(root.join(repo)).unwrap();
        shared::test_repo::git(&root.join(repo), &["init", "-q"]);
    }
    fs::write(root.join(".gitignore"), "/repos/\nnode_modules\n").unwrap();
    shared::test_repo::git(&root, &["init", "-q"]);
    let mut all = find_unindexed_ignored_repos(&root, &ScanConfig::default());
    all.sort();
    assert_eq!(all, ["repos/a/", "repos/b/"]);
    let config = ScanConfig { include_ignored: vec!["repos/a/".into()], ..Default::default() };
    assert_eq!(find_unindexed_ignored_repos(&root, &config), ["repos/b/"]);
    fs::remove_dir_all(&root).unwrap();
}
