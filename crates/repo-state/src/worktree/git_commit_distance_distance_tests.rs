// codechi:test zit
use super::{CommitDistance, GitCommitDistance};
use crate::git::temp_dir;
use crate::git::fake_vcs::FakeVcs;
use crate::{Revision, VcsError};

#[test]
fn passes_revisions_to_vcs_in_the_nearest_existing_directory() {
    let dir = temp_dir("distance");
    let vcs = FakeVcs { revision_distance: Box::new(|_, a, b| {
        assert_eq!(a, &Revision("HEAD".into()));
        assert_eq!(b, &Revision("main~1".into()));
        Ok(7)
    }), ..FakeVcs::default() };
    let distance = GitCommitDistance { vcs: &vcs, dir: dir.join("missing/path") };
    assert_eq!(distance.distance("HEAD", "main~1"), Some(7));
    assert_eq!(*vcs.calls.borrow(), vec![("revision_distance", dir.to_path_buf())]);
}

#[test]
fn vcs_errors_have_no_distance() {
    let dir = temp_dir("distance-fail");
    for error in [VcsError::NotAWorkingCopy, VcsError::Unavailable, VcsError::Failed("bad revision".into())] {
        let vcs = FakeVcs { revision_distance: Box::new(move |_, _, _| Err(error.clone())), ..FakeVcs::default() };
        assert_eq!(GitCommitDistance { vcs: &vcs, dir: dir.to_path_buf() }.distance("abcd", "ef01"), None);
        assert_eq!(*vcs.calls.borrow(), vec![("revision_distance", dir.to_path_buf())]);
    }
}
