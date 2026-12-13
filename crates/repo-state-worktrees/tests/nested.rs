use std::path::{Path, PathBuf};

use repo_state_git::git::fake_vcs::FakeVcs;
use repo_state_git::git::temp_dir;
use repo_state_git::VcsError;
use repo_state_worktrees::{
    classify_nested_repository_vcs, nested_repository_below, NestedRepository, NestedVerdict,
};

fn fake(
    trees: Vec<(PathBuf, Result<PathBuf, VcsError>)>,
    index: Option<(PathBuf, Result<PathBuf, VcsError>)>,
) -> FakeVcs {
    let roots = trees.clone();
    FakeVcs {
        working_copy_root: Box::new(move |cwd| {
            roots
                .iter()
                .find(|(root, _)| cwd.starts_with(root))
                .map(|(root, _)| root.clone())
                .ok_or(VcsError::NotAWorkingCopy)
        }),
        shared_store: Box::new(move |cwd| {
            if let Some((root, answer)) = &index {
                if cwd == root {
                    return answer.clone();
                }
            }
            trees
                .iter()
                .find(|(root, _)| cwd.starts_with(root))
                .map(|(_, common)| common.clone())
                .unwrap_or(Err(VcsError::NotAWorkingCopy))
        }),
        ..FakeVcs::default()
    }
}

fn dir_answer(p: &Path) -> Result<PathBuf, VcsError> {
    std::fs::create_dir_all(p).unwrap();
    Ok(p.to_path_buf())
}

#[test]
fn an_embedded_clone_below_the_index_root_is_nested_with_its_prefix() {
    let base = temp_dir("nested-clone");
    let clone = base.join("vendor/lib");
    std::fs::create_dir_all(clone.join("src")).unwrap();
    let git = fake(
        vec![
            (clone.clone(), dir_answer(&clone.join(".git"))),
            (base.clone(), dir_answer(&base.join(".git"))),
        ],
        None,
    );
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
    let base = temp_dir("nested-own");
    let wt = base.join(".claude/worktrees/x");
    std::fs::create_dir_all(&wt).unwrap();
    let common = dir_answer(&base.join(".git"));
    let git = fake(vec![(wt.clone(), common.clone()), (base.clone(), common)], None);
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
    let base = temp_dir("nested-plain-index");
    let repo = base.join("repo");
    let git = fake(vec![(repo.clone(), dir_answer(&repo.join(".git")))], None);
    let expected = NestedVerdict::Nested(NestedRepository {
        root: repo.clone(),
        rel_path: "repo".into(),
    });
    assert_eq!(classify_nested_repository_vcs(&git, &repo, &base), expected);
}

#[test]
fn git_failing_is_unknown_and_keeps_the_assumed_repository_only_on_the_index_side() {
    let base = temp_dir("nested-unknown");
    let repo = base.join("repo");
    std::fs::create_dir_all(&repo).unwrap();
    let silent = FakeVcs::default();
    assert_eq!(
        classify_nested_repository_vcs(&silent, &repo, &base),
        NestedVerdict::Unknown { assumed_nested: None }
    );
    let git = fake(
        vec![(repo.clone(), dir_answer(&repo.join(".git")))],
        Some((base.to_path_buf(), Err(VcsError::Unavailable))),
    );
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
