// codechi:test zit
use super::levels_in_layered_checkout::levels_in_layered_checkout;
use ::shared::test_repo::{git, TempDir};
use std::path::Path;

#[test]
fn levels_in_layered_checkout_bounds_only_a_checkout_with_layers() {
    let tmp = TempDir::new("levels-in-layered-checkout");
    let (layered, one_level) = (tmp.join("layered"), tmp.join("one-level"));
    for repo in [&layered, &one_level] {
        std::fs::create_dir(repo).unwrap();
        git(repo, &["init", "-q", "-b", "main"]);
        git(repo, &["config", "ccvcslib.trunk", "main"]);
        git(repo, &["commit", "-q", "--allow-empty", "-m", "base"]);
    }
    git(&layered, &["checkout", "-q", "-b", "child"]);
    git(&layered, &["config", "branch.child.ccvcslibparent", "main"]);
    for (case, start, expected) in [
        ("layered root", layered.clone(), 1),
        ("two folders below a layered root", layered.join("src/app"), 3),
        ("one-level repository", one_level, usize::MAX),
        ("no repository", Path::new("/").to_path_buf(), usize::MAX),
    ] {
        assert_eq!(levels_in_layered_checkout(&start), expected, "{case}");
    }
}
