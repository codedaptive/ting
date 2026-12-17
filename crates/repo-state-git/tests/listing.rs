use repo_state_git::*;
use ccvcslib::{Vcs, VcsError};
use shared_paths::canonical_path;
use shared::test_support::TempDir;
use vcs_fake::Repository;
use vcs_steps::Step;

#[test]
fn listing_from_a_missing_subdirectory_keeps_both_heads() {
    let tmp = TempDir::new("sibling-list");
    let repo = tmp.join("repo");
    let vcs = Repository::default();
    vcs.make_repository(&repo).unwrap();
    let linked = tmp.join("linked");
    std::fs::create_dir(&linked).unwrap();
    let first = vcs.commit_index(&repo, "a", "a@b", "initial").unwrap();
    vcs.apply(&repo, Step::Link(&linked)).unwrap();
    let next = vcs.commit_index(&linked, "a", "a@b", "ahead").unwrap();
    let missing = linked.join("src/missing");
    let trees = list_git_worktrees(&vcs, &missing).unwrap();
    assert_eq!(trees.len(), 2);
    assert_eq!(trees[0].root, canonical_path(&repo));
    assert_eq!(trees[1].root, canonical_path(&linked));
    assert_eq!(trees[0].revision, Some(first));
    assert_eq!(trees[1].revision, Some(next));
    assert_eq!(trees[1].branch.as_deref(), Some("refs/heads/linked"));
    assert_eq!(list_worktrees_of_common_dir(&vcs, &repo.join(".git")), Some(vec![repo, linked]));
    assert_eq!(list_git_worktrees(&vcs, &tmp.path), None);
}

#[test]
fn the_common_directory_must_be_its_own_store() {
    let tmp = TempDir::new("store-list");
    let repo = tmp.join("repo");
    let vcs = Repository::default();
    vcs.make_repository(&repo).unwrap();
    let roots = list_worktrees_of_common_dir(&vcs, &repo.join(".git")).unwrap();
    assert_eq!(roots.len(), 1);
    assert_eq!(canonical_path(&roots[0]), canonical_path(&repo));
    assert_eq!(list_worktrees_of_common_dir(&vcs, &repo.join("src")), None);
}

#[test]
fn missing_and_empty_listings_are_distinct() {
    let dir = TempDir::new("list-failure");
    let absent = Repository::default();
    assert_eq!(list_git_worktrees(&absent, &dir), None);
    assert_eq!(list_worktrees_of_common_dir(&absent, &dir), None);
    let git = Repository::default();
    git.make_repository(&dir).unwrap();
    let store = dir.join(".git");
    git.apply(&store, Step::Fail("sibling_working_copies", VcsError::Unavailable)).unwrap();
    assert_eq!(list_worktrees_of_common_dir(&git, &store), None);
    let empty = Repository::default();
    empty.make_repository(&dir).unwrap();
    empty.apply(&dir, Step::Bare).unwrap();
    assert_eq!(list_worktrees_of_common_dir(&empty, &store), Some(vec![]));
}

#[test]
fn a_prunable_checkout_retains_its_path_without_a_head() {
    let dir = TempDir::new("listing-prunable");
    let gone = dir.join("gone");
    let vcs = Repository::default();
    vcs.make_repository(&dir).unwrap();
    let head = vcs.commit_index(&dir, "a", "a@b", "initial").unwrap();
    vcs.apply(&dir, Step::Link(&gone)).unwrap();
    vcs.apply(&gone, Step::RemoveCheckout).unwrap();
    let listing = list_git_worktrees(&vcs, &dir).unwrap();
    assert_eq!(listing[1].root, gone);
    assert_eq!(listing[1].revision, None);
    assert_eq!(listing[0].revision, Some(head));
}
