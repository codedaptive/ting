use ccvcslib::{Vcs, VcsError};
use vcs_fake::Repository;
use vcs_steps::Step;
use shared::test_support::TempDir;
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
    assert_eq!(nested_repository_below(&git, &clone, &base).unwrap().root, clone);
    assert_eq!(nested_repository_below(&git, &base, &base), None);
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
    assert_eq!(nested_repository_below(&Repository::default(), &base, &repo), None);
    for error in [
        VcsError::Unavailable,
        VcsError::Stopped { stop: ccvcslib::Stop::DeadlinePassed, locks_left: vec![] },
        VcsError::Stopped { stop: ccvcslib::Stop::Cancelled, locks_left: vec![] },
    ] {
        let silent = Repository::default();
        silent.make_repository(&repo).unwrap();
        silent.apply(&repo, Step::Fail("working_copy_root", error)).unwrap();
        assert_eq!(classify_nested_repository_vcs(&silent, &repo, &base),
            NestedVerdict::Unknown { assumed_nested: None });
    }
    let git = Repository::default();
    git.apply(&base, Step::Fail("shared_store", VcsError::Unavailable)).unwrap();
    git.make_repository(&repo).unwrap();
    let assumed = NestedRepository {
        root: repo.clone(),
        rel_path: "repo".into(),
    };
    let broken = Repository::default();
    broken.apply(&base, Step::BrokenMarker).unwrap();
    broken.make_repository(&repo).unwrap();
    assert_eq!(nested_repository_below(&broken, &repo, &base), Some(assumed.clone()));
    assert_eq!(nested_repository_below(&git, &repo, &base), Some(assumed.clone()));
    assert_eq!(
        classify_nested_repository_vcs(&git, &repo, &base),
        NestedVerdict::Unknown {
            assumed_nested: Some(assumed)
        }
    );
}
