use ccvcslib::{Vcs, VcsError};
use vcs_fake::{Repository, Step};
use shared::test_repo::TempDir;
use repo_state_worktrees::{
    classify_nested_repository_vcs, nested_repository_below, NestedRepository, NestedVerdict,
};

#[test]
fn an_embedded_clone_below_the_index_root_is_nested_with_its_prefix() {
    let base = TempDir::new("nested-clone");
    let clone = base.join("vendor/lib");
    std::fs::create_dir_all(clone.join("src")).unwrap();
    let git = Repository::default();
    git.make_repository(&base).unwrap();
    git.make_repository(&clone).unwrap();
    let expected = NestedVerdict::Nested(NestedRepository {
        root: clone.clone(),
        rel_path: "vendor/lib".into(),
    });
    assert_eq!(
        classify_nested_repository_vcs(&git, &clone.join("src/missing.rs"), &base),
        expected
    );
}

#[test]
fn the_index_roots_own_tree_and_its_linked_worktrees_are_not_nested() {
    let base = TempDir::new("nested-own");
    let wt = base.join(".claude/worktrees/x");
    std::fs::create_dir_all(&wt).unwrap();
    let git = Repository::default();
    git.make_repository(&base).unwrap();
    git.apply(&base, Step::Link(&wt)).unwrap();
    assert_eq!(
        classify_nested_repository_vcs(&git, &base.join("src"), &base),
        NestedVerdict::NotNested
    );
    assert_eq!(
        classify_nested_repository_vcs(&git, &wt, &base),
        NestedVerdict::NotNested
    );
    // A repository at or above the index root (a sub-project with its own index) is not nested either.
    assert_eq!(
        classify_nested_repository_vcs(&git, &base, &base.join("packages/app")),
        NestedVerdict::NotNested
    );
}

#[test]
fn an_index_root_outside_any_repository_counts_as_nested() {
    let base = TempDir::new("nested-plain-index");
    let repo = base.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let git = Repository::default();
    git.make_repository(&repo).unwrap();
    let expected = NestedVerdict::Nested(NestedRepository {
        root: repo.clone(),
        rel_path: "repo".into(),
    });
    assert_eq!(classify_nested_repository_vcs(&git, &repo, &base), expected);
}

#[test]
fn git_failing_is_unknown_and_keeps_the_assumed_repository_only_on_the_index_side() {
    let base = TempDir::new("nested-unknown");
    let repo = base.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let silent = Repository::default();
    assert_eq!(
        classify_nested_repository_vcs(&silent, &repo, &base),
        NestedVerdict::Unknown { assumed_nested: None }
    );
    let index = base.path.clone();
    let git = Repository {
        shared_store: Some(Box::new(move |dir| {
            if dir == index { Err(VcsError::Unavailable) } else { Ok(dir.join(".git")) }
        })),
        ..Default::default()
    };
    git.make_repository(&repo).unwrap();
    let assumed = NestedRepository {
        root: repo.clone(),
        rel_path: "repo".into(),
    };
    assert_eq!(nested_repository_below(&git, &repo, &base), Some(assumed.clone()));
    assert_eq!(
        classify_nested_repository_vcs(&git, &repo, &base),
        NestedVerdict::Unknown {
            assumed_nested: Some(assumed)
        }
    );
}
