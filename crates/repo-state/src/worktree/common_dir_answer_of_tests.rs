// codechi:test rit
use std::path::Path;

use super::common_dir_answer::CommonDirAnswer;
use crate::git::temp_dir;
use crate::git::fake_vcs::FakeVcs;
use crate::VcsError;

/// A `Vcs` whose store is `.git` in the asked folder, joined onto it as `Vcs::shared_store` answers.
fn dot_git_store() -> FakeVcs {
    FakeVcs { shared_store: Box::new(|dir| Ok(dir.join(".git"))), ..FakeVcs::default() }
}

#[test]
fn the_store_of_an_absolute_folder_is_its_canonical_answer() {
    let dir = temp_dir("common-absolute");
    std::fs::create_dir(dir.join(".git")).unwrap();
    let vcs = dot_git_store();
    assert_eq!(CommonDirAnswer::of(&vcs, &dir), CommonDirAnswer::Dir(dir.join(".git")));
    assert_eq!(*vcs.calls.borrow(), vec![("shared_store", dir.to_path_buf())]);
}

#[test]
fn the_store_of_a_relative_folder_is_not_joined_onto_it_a_second_time() {
    let dir = Path::new("sync-unit-common-relative-absent");
    let vcs = dot_git_store();
    let expected = std::env::current_dir().unwrap().join("sync-unit-common-relative-absent/.git");
    assert_eq!(CommonDirAnswer::of(&vcs, dir), CommonDirAnswer::Dir(expected));
    assert_eq!(*vcs.calls.borrow(), vec![("shared_store", dir.to_path_buf())]);
}

#[test]
fn only_not_a_working_copy_means_not_a_repository() {
    let dir = temp_dir("common-kinds");
    for (error, expected) in [
        (VcsError::NotAWorkingCopy, CommonDirAnswer::NotARepository),
        (VcsError::Unavailable, CommonDirAnswer::Failed),
        (VcsError::Failed("denied".into()), CommonDirAnswer::Failed),
    ] {
        let vcs = FakeVcs { shared_store: Box::new(move |_| Err(error.clone())), ..FakeVcs::default() };
        assert_eq!(CommonDirAnswer::of(&vcs, &dir), expected);
        assert_eq!(*vcs.calls.borrow(), vec![("shared_store", dir.to_path_buf())]);
    }
}
