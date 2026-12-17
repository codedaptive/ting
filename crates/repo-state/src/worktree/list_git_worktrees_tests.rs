// codechi:test zit
use super::{list_git_worktrees, GitWorktreeEntry};
use crate::git::temp_dir;
use crate::git::fake_vcs::{sibling, FakeVcs};
use crate::{Revision, VcsError};

#[test]
fn canonicalizes_each_root_and_carries_heads_in_order() {
    let dir = temp_dir("worktree-list");
    std::fs::create_dir(dir.join("main")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(dir.join("main"), dir.join("link")).unwrap();
    let main = if cfg!(unix) { dir.join("link") } else { dir.join("main") };
    let bare = dir.join("bare.git");
    let gone = dir.join("gone");
    let vcs = FakeVcs { sibling_working_copies: Box::new(move |_| Ok(vec![
        sibling(bare.clone(), None),
        sibling(main.clone(), Some(Revision("1111aaaa".into()))),
        sibling(gone.clone(), Some(Revision("2222bbbb".into()))),
    ])), ..FakeVcs::default() };
    assert_eq!(list_git_worktrees(&vcs, &dir.join("main/src/missing")), Some(vec![
        GitWorktreeEntry { path: dir.join("bare.git"), head: None },
        GitWorktreeEntry { path: dir.join("main"), head: Some("1111aaaa".into()) },
        GitWorktreeEntry { path: dir.join("gone"), head: Some("2222bbbb".into()) },
    ]));
    assert_eq!(*vcs.calls.borrow(), vec![("sibling_working_copies", dir.join("main"))]);
}

#[test]
fn none_on_any_vcs_error() {
    let dir = temp_dir("worktree-list-none");
    for error in [VcsError::NotAWorkingCopy, VcsError::Unavailable, VcsError::Failed("denied".into())] {
        let vcs = FakeVcs { sibling_working_copies: Box::new(move |_| Err(error.clone())), ..FakeVcs::default() };
        assert_eq!(list_git_worktrees(&vcs, &dir), None);
        assert_eq!(*vcs.calls.borrow(), vec![("sibling_working_copies", dir.to_path_buf())]);
    }
}
