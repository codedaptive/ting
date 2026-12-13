//! The main checkout and a linked checkout share a store but have separate roots.

use ccvcslib::{Revision, Vcs, VcsError, WorktreeLink};
use std::path::Path;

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
    for root in [&main, &linked] {
        assert_eq!(repo.working_copy_root(root).as_ref(), Ok(root));
        assert_eq!(repo.shared_store(root), Ok(main.join(".git")));
    }
    assert_eq!(repo.working_copy_root(base), Err(VcsError::NotAWorkingCopy));
    assert_eq!(repo.shared_store(base), Err(VcsError::NotAWorkingCopy));
}

pub(super) fn worktrees(repo: &impl Vcs, base: &Path, first: &Revision, next: &Revision) {
    let main = base.join("main");
    let linked = base.join("linked");
    let trees = repo.sibling_working_copies(&linked).unwrap();
    assert_eq!(trees.len(), 2);
    assert_eq!((&trees[0].root, trees[0].revision.as_ref()), (&main, Some(first)));
    assert_eq!((&trees[1].root, trees[1].revision.as_ref()), (&linked, Some(next)));
    assert_eq!(trees[1].branch.as_deref(), Some("refs/heads/linked"));
}
