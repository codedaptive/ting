// codechi:test rit
use super::common_dir_answer::CommonDirAnswer;
use crate::git::temp_dir;
use crate::git::fake_vcs::FakeVcs;
use crate::VcsError;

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
