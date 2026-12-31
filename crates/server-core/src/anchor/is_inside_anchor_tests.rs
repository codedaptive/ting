// codechi:test rit
use super::{is_inside_anchor, resolve_repo_anchor};
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;

#[test]
fn in_a_repository_inside_means_the_same_git_common_dir() {
    let tmp = TempDir::new("inside-repo");
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let other = init_repo(&tmp.join("other"));
    let nested = init_repo(&repo.join("vendor/nested"));
    let anchor = resolve_repo_anchor(&repo);
    assert!(is_inside_anchor(&anchor, &repo));
    assert!(is_inside_anchor(&anchor, &repo.join("src/not-yet")));
    assert!(is_inside_anchor(&anchor, &wt));
    assert!(!is_inside_anchor(&anchor, &other));
    assert!(!is_inside_anchor(&anchor, &nested));
    assert!(!is_inside_anchor(&anchor, &tmp.path));
}

#[test]
fn outside_git_inside_means_the_launch_directory_and_its_subtree() {
    let tmp = TempDir::new("inside-plain");
    let launch = tmp.join("workspace");
    std::fs::create_dir_all(launch.join("svc-a")).unwrap();
    std::fs::create_dir(tmp.join("workspace-sibling")).unwrap();
    let anchor = resolve_repo_anchor(&launch);
    assert!(is_inside_anchor(&anchor, &launch.join("svc-a")));
    assert!(is_inside_anchor(&anchor, &launch.join("svc-b/not-yet")));
    assert!(!is_inside_anchor(&anchor, &tmp.join("workspace-sibling")));
    assert!(!is_inside_anchor(&anchor, &tmp.path));
}
