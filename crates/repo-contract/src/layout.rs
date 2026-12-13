//! The main checkout and a linked checkout share a store but have separate roots.

use repo_api::*;
use std::path::Path;

/// Check a file, a missing descendant in a linked tree and an unrelated directory.
pub fn paths<R: RepositoryPaths>(repo: &R, base: &Path) {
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
    assert!(matches!(repo.head_watch_paths(base), Err(RepoError::Failed(_))));
    for (path, root) in [(main.join("README.md"), &main), (linked.join("src/new/file"), &linked)] {
        assert_eq!(repo.working_copy_root(&path).as_ref(), Some(root));
        assert_eq!(repo.root_by_stat(&path).as_ref(), Some(root));
        assert_eq!(repo.common_dir(&path), Some(main.join(".git")));
    }
    assert_eq!(repo.working_copy_root(base), None);
    assert_eq!(repo.root_by_stat(base), None);
    assert_eq!(repo.common_dir(base), None);
}

/// Check both directions, the zero boundary and an invalid id.
pub fn distance<D: CommitDistance>(repo: &D, first: &str, next: &str) {
    assert_eq!(repo.distance(first, next), Some(1));
    assert_eq!(repo.distance(next, first), Some(1));
    assert_eq!(repo.distance(next, next), Some(0));
    assert_eq!(repo.distance("unknown", next), None);
}

/// Check the ordering and heads of sibling trees and reject a directory inside the repository as a store.
pub fn worktrees<W: Worktrees>(repo: &W, base: &Path, first: &str, next: &str) {
    let main = base.join("main");
    let linked = base.join("linked");
    let trees = vec![
        GitWorktreeEntry {
            path: main.clone(),
            head: Some(first.into()),
        },
        GitWorktreeEntry {
            path: linked.clone(),
            head: Some(next.into()),
        },
    ];
    assert_eq!(repo.worktrees(&linked.join("missing")), Some(trees));
    assert_eq!(repo.worktrees(base), None);
    assert_eq!(repo.roots_of_store(&main.join("src")), None);
    assert_eq!(repo.roots_of_store(&main.join(".git")), Some(vec![main, linked]));
}

/// Check nested, shared, unknown and missing repositories and all three listing verdicts.
pub fn layout<L: RepositoryLayout>(repo: &L, base: &Path) {
    let main = base.join("main");
    let linked = base.join("linked");
    let inner = main.join("inner");
    let store = main.join(".git");
    assert_eq!(
        repo.nested(&inner, &main),
        NestedVerdict::Nested(NestedRepository {
            root: inner.clone(),
            rel_path: "inner".into()
        })
    );
    assert_eq!(repo.nested(&main, &main), NestedVerdict::NotNested);
    assert_eq!(
        repo.nested(base, &main),
        NestedVerdict::Unknown { assumed_nested: None }
    );
    assert_eq!(
        repo.mismatch(&linked, &main),
        Some(WorktreeIndexMismatch {
            worktree_root: linked.clone(),
            index_root: main.clone()
        })
    );
    assert_eq!(repo.mismatch(&inner, &main), None);
    assert_eq!(repo.mismatch(&main, &main), None);
    let found = repo.locate(&linked, Some(base)).expect("linked checkout");
    assert!(found.from_git_file);
    // A linked administrative directory may name its store with a relative commondir.
    assert_eq!(found.common_dir, store);
    assert_eq!(
        repo.locate(&main, Some(&store)),
        Some(LocatedRepository {
            common_dir: store,
            from_git_file: false
        })
    );
    assert_eq!(repo.locate(&main, None), None);
    assert_eq!(repo.locate(&main, Some(base)), None);
    assert_eq!(
        repo.membership(&linked, std::slice::from_ref(&linked)),
        ListingVerdict::Listed
    );
    assert_eq!(repo.membership(&linked, &[]), ListingVerdict::NotListed);
    assert_eq!(
        repo.membership(&linked, &["relative".into()]),
        ListingVerdict::Unchecked
    );
}
