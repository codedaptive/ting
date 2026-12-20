// codechi:test zit
use super::git_worktree_root;
use crate::git::temp_dir;
use crate::git::fake_vcs::FakeVcs;
use crate::VcsError;

#[test]
fn none_on_any_vcs_error() {
    let dir = temp_dir("toplevel-none");
    for error in [VcsError::NotAWorkingCopy, VcsError::Unavailable, VcsError::Failed("denied".into())] {
        let vcs = FakeVcs { working_copy_root: Box::new(move |_| Err(error.clone())), ..FakeVcs::default() };
        assert_eq!(git_worktree_root(&vcs, &dir), None);
        assert_eq!(*vcs.calls.borrow(), vec![("working_copy_root", dir.to_path_buf())]);
    }
}
