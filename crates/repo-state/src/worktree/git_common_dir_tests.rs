// codechi:test rit
use super::git_common_dir;
use crate::git::temp_dir;
use crate::git::fake_vcs::FakeVcs;
use crate::VcsError;

#[test]
fn the_shared_git_folder_is_resolved_against_the_asked_directory() {
    let dir = temp_dir("git-common-dir");
    std::fs::create_dir(dir.join(".git")).unwrap();
    let vcs = FakeVcs { shared_store: Box::new(|dir| Ok(dir.join(".git"))), ..FakeVcs::default() };
    assert_eq!(git_common_dir(&vcs, &dir), Some(dir.join(".git")));
    assert_eq!(*vcs.calls.borrow(), vec![("shared_store", dir.to_path_buf())]);
}

#[test]
fn errors_have_no_common_directory() {
    let dir = temp_dir("git-common-dir-error");
    for error in [VcsError::NotAWorkingCopy, VcsError::Unavailable, VcsError::Failed("denied".into())] {
        let vcs = FakeVcs { shared_store: Box::new(move |_| Err(error.clone())), ..FakeVcs::default() };
        assert_eq!(git_common_dir(&vcs, &dir), None);
        assert_eq!(*vcs.calls.borrow(), vec![("shared_store", dir.to_path_buf())]);
    }
}
