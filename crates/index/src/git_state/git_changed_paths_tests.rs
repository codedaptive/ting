// codechi:test rit
use std::path::Path;

use super::git_changed_paths;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::VcsError;

#[test]
fn preserves_the_paths_and_their_order() {
    let vcs = FakeVcs {
        dirty_paths: Box::new(|_| Ok(vec!["z.rs".into(), "a.rs".into(), "z.rs".into()])),
        ..FakeVcs::default()
    };
    assert_eq!(git_changed_paths(&vcs, Path::new("/r")), Some(vec!["z.rs".into(), "a.rs".into(), "z.rs".into()]));
    let clean = FakeVcs { dirty_paths: Box::new(|_| Ok(vec![])), ..FakeVcs::default() };
    assert_eq!(git_changed_paths(&clean, Path::new("/r")), Some(vec![]));
}

#[test]
fn an_error_has_no_answer() {
    let vcs = FakeVcs { dirty_paths: Box::new(|_| Err(VcsError::Failed("oops".into()))), ..FakeVcs::default() };
    assert_eq!(git_changed_paths(&vcs, Path::new("/r")), None);
}

#[test]
fn asks_for_the_requested_root() {
    let vcs = FakeVcs::default();
    assert_eq!(git_changed_paths(&vcs, Path::new("/r/sub")), None);
    assert_eq!(*vcs.calls.borrow(), vec![("dirty_paths", Path::new("/r/sub").to_path_buf())]);
}
