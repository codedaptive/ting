// codechi:test rit
use super::{resolve_repo_anchor, RepoAnchor};
use ::shared::test_repo::add_worktree;
use ::shared::test_repo::init_repo;
use ::shared::test_repo::TempDir;

#[test]
fn a_launch_in_a_repository_subdirectory_anchors_on_the_root_and_the_common_dir() {
    let tmp = TempDir::new("anchor-sub");
    let repo = init_repo(&tmp.join("repo"));
    let anchor = resolve_repo_anchor(&repo.join("src/deep"));
    assert_eq!(anchor.launch_dir, repo.join("src/deep"));
    assert_eq!(anchor.root, repo);
    assert_eq!(anchor.common_dir, Some(repo.join(".git")));
}

#[test]
fn a_linked_worktree_has_its_own_root_and_the_main_checkouts_common_dir() {
    let tmp = TempDir::new("anchor-wt");
    let repo = init_repo(&tmp.join("repo"));
    let wt = tmp.join("wt");
    add_worktree(&repo, &wt);
    let anchor = resolve_repo_anchor(&wt);
    assert_eq!(anchor.root, wt);
    assert_eq!(anchor.common_dir, Some(repo.join(".git")));
}

#[test]
fn a_launch_outside_any_repository_is_its_own_root_with_no_common_dir() {
    let tmp = TempDir::new("anchor-plain");
    let dir = tmp.join("plain");
    std::fs::create_dir(&dir).unwrap();
    let anchor = resolve_repo_anchor(&dir);
    assert_eq!(
        anchor,
        RepoAnchor {
            launch_dir: dir.clone(),
            root: dir,
            common_dir: None
        }
    );
}

#[cfg(unix)]
#[test]
fn reports_the_realpath_of_a_launch_directory_given_through_a_link() {
    let tmp = TempDir::new("anchor-link");
    let dir = tmp.join("plain");
    std::fs::create_dir(&dir).unwrap();
    std::os::unix::fs::symlink(&dir, tmp.join("link")).unwrap();
    let anchor = resolve_repo_anchor(&tmp.join("link"));
    assert_eq!(anchor.launch_dir, dir);
    assert_eq!(anchor.root, dir);
}
