use std::path::PathBuf;

use repo_state_git::git::fake_vcs::FakeVcs;
use repo_state_git::git::temp_dir;
use repo_state_git::VcsError;
use repo_state_worktrees::{detect_worktree_index_mismatch, WorktreeIndexMismatch};

/// `trees` are (working-tree root, common dir) pairs, innermost first.
fn fake(trees: Vec<(PathBuf, PathBuf)>) -> FakeVcs {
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
            trees
                .iter()
                .find(|(root, _)| cwd.starts_with(root))
                .map(|(_, common)| common.clone())
                .ok_or(VcsError::NotAWorkingCopy)
        }),
        ..FakeVcs::default()
    }
}

struct Layout {
    base: repo_state_git::git::test_dir::TestDir,
    main: PathBuf,
    worktree: PathBuf,
}

/// A main checkout with a linked worktree inside it (`.claude/worktrees/x`), both sharing `main/.git`.
fn layout(name: &str) -> Layout {
    let base = temp_dir(name);
    let main = base.join("main");
    let worktree = main.join(".claude/worktrees/x");
    std::fs::create_dir_all(main.join(".git")).unwrap();
    std::fs::create_dir_all(main.join("src")).unwrap();
    std::fs::create_dir_all(&worktree).unwrap();
    Layout { base, main, worktree }
}

#[test]
fn flags_a_worktree_borrowing_the_main_checkout_index() {
    let l = layout("mismatch-borrow");
    let git = fake(vec![
        (l.worktree.clone(), l.main.join(".git")),
        (l.main.clone(), l.main.join(".git")),
    ]);
    let found = detect_worktree_index_mismatch(&git, &l.worktree, &l.main);
    assert_eq!(
        found,
        Some(WorktreeIndexMismatch {
            worktree_root: l.worktree.clone(),
            index_root: l.main.clone()
        })
    );
}

#[test]
fn nothing_when_the_index_is_in_the_same_tree_or_a_subfolder_of_it() {
    let l = layout("mismatch-same");
    let git = fake(vec![
        (l.worktree.clone(), l.main.join(".git")),
        (l.main.clone(), l.main.join(".git")),
    ]);
    assert_eq!(detect_worktree_index_mismatch(&git, &l.worktree, &l.worktree), None);
    assert_eq!(detect_worktree_index_mismatch(&git, &l.main.join("src"), &l.main), None);
}

#[test]
fn nothing_outside_a_repository_or_for_a_plain_index_folder() {
    let l = layout("mismatch-plain");
    let git = fake(vec![(l.main.clone(), l.main.join(".git"))]);
    assert_eq!(detect_worktree_index_mismatch(&git, &l.base, &l.main), None);
    // The base folder holds an index but is no working-tree root: an ancestor, not a borrowed tree.
    assert_eq!(detect_worktree_index_mismatch(&git, &l.main, &l.base), None);
    // A subfolder of the tree is not its root either.
    assert_eq!(detect_worktree_index_mismatch(&git, &l.main, &l.main.join("src")), None);
}

#[test]
fn nothing_for_a_nested_repository_the_parent_index_covers() {
    let l = layout("mismatch-nested");
    let nested = l.main.join("vendor/lib");
    std::fs::create_dir_all(nested.join(".git")).unwrap();
    let git = fake(vec![
        (nested.clone(), nested.join(".git")),
        (l.main.clone(), l.main.join(".git")),
    ]);
    assert_eq!(detect_worktree_index_mismatch(&git, &nested, &l.main), None);
}

#[test]
fn still_flags_when_a_common_dir_is_unknown() {
    let l = layout("mismatch-unknown-common");
    let wt = l.worktree.clone();
    let main = l.main.clone();
    let git = FakeVcs {
        working_copy_root: Box::new(move |cwd| Ok(if cwd.starts_with(&wt) { wt.clone() } else { main.clone() })),
        ..FakeVcs::default()
    };
    assert!(detect_worktree_index_mismatch(&git, &l.worktree, &l.main).is_some());
}
