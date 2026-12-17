// codechi:test rit
use shared::git::git_common_dir;
use shared::test_repo::{add_worktree, init_repo, TempDir};

#[test]
fn a_checkout_and_its_linked_worktree_share_the_common_dir() {
    let tmp = TempDir::new("gcd-share");
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let expected = Some(repo.join(".git"));
    assert_eq!(git_common_dir(&repo), expected);
    assert_eq!(git_common_dir(&repo.join("src/deep")), expected);
    assert_eq!(git_common_dir(&wt), expected);
}

#[test]
fn a_nested_repository_has_its_own() {
    let tmp = TempDir::new("gcd-nested");
    let repo = init_repo(&tmp.join("repo"));
    let nested = init_repo(&repo.join("vendor/nested"));
    assert_eq!(git_common_dir(&nested), Some(nested.join(".git")));
}

#[test]
fn outside_git_is_none() {
    let tmp = TempDir::new("gcd-plain");
    assert_eq!(git_common_dir(&tmp.path), None);
}
