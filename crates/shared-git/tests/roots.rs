use shared::test_repo::TempDir;

#[test]
fn a_linked_worktree_has_its_own_root_and_shares_the_repository_store() {
    use shared::test_repo::{add_worktree, init_repo};
    use shared_git::default_vcs;
    use vcs_worktree::{common_dir, working_copy_root};
    let tmp = TempDir::new("git-linked");
    let repo = init_repo(&tmp.join("main"));
    let wt = tmp.join("linked");
    add_worktree(&repo, &wt);
    let missing = wt.join("src/missing/file");
    assert_eq!(working_copy_root(&default_vcs(), &missing), Some(wt));
    assert_eq!(common_dir(&default_vcs(), &missing), Some(repo.join(".git")));
    assert_eq!(working_copy_root(&default_vcs(), &tmp.path), None);
}
