// codechi:test rit
use std::path::Path;

use super::is_git_repo_vcs;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::VcsError;

#[test]
fn working_copy_root_success_means_repository() {
    let vcs = FakeVcs { working_copy_root: Box::new(|_| Ok("/repo".into())), ..FakeVcs::default() };
    assert!(is_git_repo_vcs(&vcs, Path::new("/repo/sub")));
}

#[test]
fn not_a_working_copy_means_not_a_repository() {
    let vcs = FakeVcs { working_copy_root: Box::new(|_| Err(VcsError::NotAWorkingCopy)), ..FakeVcs::default() };
    assert!(!is_git_repo_vcs(&vcs, Path::new("/repo")));
}

#[test]
fn unavailable_means_not_a_repository() {
    assert!(!is_git_repo_vcs(&FakeVcs::default(), Path::new("/repo")));
}

#[test]
fn failed_means_not_a_repository() {
    let vcs = FakeVcs { working_copy_root: Box::new(|_| Err(VcsError::Failed("failed".into()))), ..FakeVcs::default() };
    assert!(!is_git_repo_vcs(&vcs, Path::new("/repo")));
}

#[test]
fn asks_for_the_requested_directory() {
    let vcs = FakeVcs::default();
    assert!(!is_git_repo_vcs(&vcs, Path::new("/repo/sub")));
    assert_eq!(*vcs.calls.borrow(), vec![("working_copy_root", Path::new("/repo/sub").to_path_buf())]);
}
