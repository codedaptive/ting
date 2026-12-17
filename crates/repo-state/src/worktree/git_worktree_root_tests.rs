// codechi:test zit
use super::git_worktree_root;
use crate::git::temp_dir;
use crate::git::fake_vcs::FakeVcs;
use crate::VcsError;

#[test]
fn reports_the_toplevel_canonical() {
    let dir = temp_dir("toplevel");
    std::fs::create_dir(dir.join("real")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(dir.join("real"), dir.join("link")).unwrap();
    let link = if cfg!(unix) { dir.join("link") } else { dir.join("real") };
    let vcs = FakeVcs { working_copy_root: Box::new(move |_| Ok(link.clone())), ..FakeVcs::default() };
    assert_eq!(git_worktree_root(&vcs, &dir), Some(dir.join("real")));
    assert_eq!(*vcs.calls.borrow(), vec![("working_copy_root", dir.to_path_buf())]);
}

#[test]
fn none_on_any_vcs_error() {
    let dir = temp_dir("toplevel-none");
    for error in [VcsError::NotAWorkingCopy, VcsError::Unavailable, VcsError::Failed("denied".into())] {
        let vcs = FakeVcs { working_copy_root: Box::new(move |_| Err(error.clone())), ..FakeVcs::default() };
        assert_eq!(git_worktree_root(&vcs, &dir), None);
        assert_eq!(*vcs.calls.borrow(), vec![("working_copy_root", dir.to_path_buf())]);
    }
}
