// codechi:test zit
use std::path::Path;

use super::root_has_fewer_files_than;
use crate::git::fake_vcs::FakeVcs;
use crate::git::WorkingCopyFiles;

#[test]
fn only_tracked_files_decide_when_vcs_answers() {
    let root = Path::new("repo");
    for (tracked, untracked, expected) in [
        (vec!["a", "b"], vec![], true),
        (vec!["a", "b", "c"], vec![], false),
        (vec!["a", "b"], vec!["c", "d"], true),
    ] {
        let vcs = FakeVcs {
            files: Box::new(move |_| {
                Ok(WorkingCopyFiles {
                    tracked: tracked.iter().copied().map(Into::into).collect(),
                    nested: vec![],
                    untracked: untracked.iter().copied().map(Into::into).collect(),
                })
            }),
            ..FakeVcs::default()
        };
        assert_eq!(root_has_fewer_files_than(&vcs, root, 3), expected);
        assert_eq!(*vcs.calls.borrow(), vec![("files", root.to_path_buf())]);
    }
}
