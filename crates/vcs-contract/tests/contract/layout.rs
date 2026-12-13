//! The main checkout and a linked checkout share a store but have separate roots.

use ccvcslib::{Revision, Vcs, VcsError, WorktreeLink};
use repo_state_git::{list_git_worktrees, list_worktrees_of_common_dir};
use repo_state_worktrees::*;
use vcs_worktree::{common_dir, root_by_stat, working_copy_root};
use std::path::Path;

/// Check a file, a missing descendant in a linked tree and an unrelated directory.
pub(super) fn paths(repo: &impl Vcs, base: &Path) {
    let main = base.join("main");
    let linked = base.join("linked");
    assert_eq!(repo.worktree_link(base), Ok(WorktreeLink::Absent));
    assert_eq!(repo.worktree_link(&main), Ok(WorktreeLink::Folder));
    assert_eq!(repo.worktree_link(&base.join("broken")), Ok(WorktreeLink::Unknown));
    assert_eq!(
        repo.worktree_link(&linked),
        Ok(WorktreeLink::Linked {
            admin: main.join(".git/worktrees/linked"),
            common: Some(main.join(".git"))
        })
    );
    let watched = repo.head_watch_paths(&main).unwrap();
    assert!(
        watched.contains(&main.join(".git/HEAD")) || watched.contains(&main.join(".git/reftable/tables.list"))
    );
    assert!(matches!(repo.head_watch_paths(base), Err(VcsError::Failed(_))));
    for (path, root) in [(main.join("README.md"), &main), (linked.join("src/new/file"), &linked)] {
        assert_eq!(working_copy_root(repo, &path).as_ref(), Some(root));
        assert_eq!(root_by_stat(repo, &path).as_ref(), Some(root));
        assert_eq!(common_dir(repo, &path), Some(main.join(".git")));
    }
    assert_eq!(working_copy_root(repo, base), None);
    assert_eq!(root_by_stat(repo, base), None);
    assert_eq!(common_dir(repo, base), None);
}

pub(super) fn worktrees(repo: &impl Vcs, base: &Path, first: &Revision, next: &Revision) {
    let main = base.join("main");
    let linked = base.join("linked");
    let trees = list_git_worktrees(repo, &linked.join("missing")).unwrap();
    assert_eq!(trees.len(), 2);
    assert_eq!((&trees[0].root, trees[0].revision.as_ref()), (&main, Some(first)));
    assert_eq!((&trees[1].root, trees[1].revision.as_ref()), (&linked, Some(next)));
    assert_eq!(trees[1].branch.as_deref(), Some("refs/heads/linked"));
    assert_eq!(list_git_worktrees(repo, base), None);
    assert_eq!(list_worktrees_of_common_dir(repo, &main.join("src")), None);
    assert_eq!(list_worktrees_of_common_dir(repo, &main.join(".git")), Some(vec![main, linked]));
}

/// Check nested, shared, unknown and missing repositories and all three listing verdicts.
pub(super) fn layout(repo: &impl Vcs, base: &Path) {
    let main = base.join("main");
    let linked = base.join("linked");
    let inner = main.join("inner");
    let store = main.join(".git");
    assert_eq!(classify_nested_repository_vcs(repo, &main, base),
        NestedVerdict::Nested(NestedRepository { root: main.clone(), rel_path: "main".into() }));
    assert_eq!(nested_repository_below(repo, &inner, &main).unwrap().root, inner);
    assert_eq!(nested_repository_below(repo, &main, &main), None);
    assert_eq!(nested_repository_below(repo, base, &main), None);
    assert_eq!(
        classify_nested_repository_vcs(repo, &inner, &main),
        NestedVerdict::Nested(NestedRepository {
            root: inner.clone(),
            rel_path: "inner".into()
        })
    );
    assert_eq!(classify_nested_repository_vcs(repo, &main, &main), NestedVerdict::NotNested);
    assert_eq!(
        classify_nested_repository_vcs(repo, base, &main),
        NestedVerdict::Unknown { assumed_nested: None }
    );
    assert_eq!(
        detect_worktree_index_mismatch(repo, &linked, &main),
        Some(WorktreeIndexMismatch {
            worktree_root: linked.clone(),
            index_root: main.clone()
        })
    );
    assert_eq!(detect_worktree_index_mismatch(repo, &inner, &main), None);
    assert_eq!(detect_worktree_index_mismatch(repo, &main, &main), None);
    let found = locate_repository(repo, &linked, Some(base)).expect("linked checkout");
    assert!(found.from_git_file);
    // A linked administrative directory may name its store with a relative commondir.
    assert_eq!(found.common_dir, store);
    assert_eq!(
        locate_repository(repo, &main, Some(&store)),
        Some(LocatedRepository {
            common_dir: store,
            from_git_file: false
        })
    );
    assert_eq!(locate_repository(repo, &main, None), None);
    assert_eq!(locate_repository(repo, &main, Some(base)), None);
    assert_eq!(
        worktree_in_listing(&linked, std::slice::from_ref(&linked)),
        ListingVerdict::Listed
    );
    assert_eq!(worktree_in_listing(&linked, &[]), ListingVerdict::NotListed);
    assert_eq!(
        worktree_in_listing(&linked, &["relative".into()]),
        ListingVerdict::Unchecked
    );
}

pub(super) fn index_failure(repo: &impl Vcs, broken: &Path) {
    let root = broken.join("inner");
    let assumed = NestedRepository { root: root.clone(), rel_path: "inner".into() };
    assert_eq!(classify_nested_repository_vcs(repo, &root, broken),
        NestedVerdict::Unknown { assumed_nested: Some(assumed.clone()) });
    assert_eq!(nested_repository_below(repo, &root, broken), Some(assumed));
}
