use repo_state_git::*;
use shared_paths::canonical_path;
use shared::test_repo::{add_worktree, git as run_git, init_repo, TempDir};

#[test]
fn list_worktrees_carries_heads_and_measures_distance_from_a_missing_subdirectory() {
    let tmp = TempDir::new("sibling-list");
    let repo = init_repo(&tmp.join("repo"));
    let linked = tmp.join("linked");
    add_worktree(&repo, &linked);
    run_git(&linked, &["commit", "--allow-empty", "-m", "ahead"]);
    let vcs = GitVcs::default();
    let missing = linked.join("src/missing");
    let trees = list_git_worktrees(&vcs, &missing).unwrap();
    assert_eq!(trees.len(), 2);
    assert_eq!(trees[0].path, canonical_path(&repo));
    assert_eq!(trees[1].path, canonical_path(&linked));
    let distance = GitCommitDistance {
        vcs: &vcs,
        dir: missing,
    };
    assert_eq!(
        distance.distance(trees[0].head.as_ref().unwrap(), trees[1].head.as_ref().unwrap()),
        Some(1)
    );
    assert_eq!(distance.distance("missing", "unknown"), None);
    assert_eq!(list_git_worktrees(&vcs, &tmp.path), None);
}

#[test]
fn the_common_directory_must_be_its_own_store() {
    let tmp = TempDir::new("store-list");
    let repo = init_repo(&tmp.join("repo"));
    let vcs = GitVcs::default();
    let roots = list_worktrees_of_common_dir(&vcs, &repo.join(".git")).unwrap();
    assert_eq!(roots.len(), 1);
    assert_eq!(canonical_path(&roots[0]), canonical_path(&repo));
    assert_eq!(list_worktrees_of_common_dir(&vcs, &repo.join("src")), None);
}
