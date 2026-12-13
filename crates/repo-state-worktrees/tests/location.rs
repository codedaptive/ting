use repo_state_git::GitVcs;
use repo_state_worktrees::{locate_repository, LocatedRepository};
use shared_paths::canonical_path;
use shared::test_repo::{add_worktree, init_repo, TempDir};

#[test]
fn a_linked_checkout_identifies_its_repository_even_with_a_different_record() {
    let tmp = TempDir::new("linked-repo");
    let repo = init_repo(&tmp.join("repo"));
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    let vcs = GitVcs::default();
    let found = locate_repository(&vcs, &linked, Some(&tmp.path)).unwrap();
    assert!(found.from_git_file);
    assert_eq!(canonical_path(&found.common_dir), canonical_path(&repo.join(".git")));
}

#[test]
fn only_an_absent_or_plain_checkout_can_fall_back_to_a_verified_record() {
    let tmp = TempDir::new("recorded-repo");
    let repo = init_repo(&tmp.join("repo"));
    let common = repo.join(".git");
    let gone = tmp.join("gone");
    let vcs = GitVcs::default();
    assert_eq!(
        locate_repository(&vcs, &gone, Some(&common)),
        Some(LocatedRepository {
            common_dir: common.clone(),
            from_git_file: false
        })
    );
    assert_eq!(locate_repository(&vcs, &gone, Some(&repo.join("src"))), None);
    std::fs::create_dir(&gone).unwrap();
    std::fs::write(gone.join(".git"), "malformed").unwrap();
    assert_eq!(locate_repository(&vcs, &gone, Some(&common)), None);
}
