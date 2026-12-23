// codechi:test zut
use std::collections::HashSet;
use std::path::Path;

use super::folder_sparseness::FolderSparseness::{Sparse, Unknown, Whole};
use super::read_sparse_membership::read_sparse_membership;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};

#[test]
fn read_sparse_membership_reads_entries_only_for_sparse_folders() {
    for (row, answer, entries_fail, expected, paths, reads_entries) in [
        ("whole", Some(false), false, Whole, HashSet::new(), false),
        ("sparse", Some(true), false, Sparse, HashSet::from(["outside.rs".to_owned()]), true),
        ("sparse, entries unreadable", Some(true), true, Unknown, HashSet::new(), true),
        ("unknown", None, false, Unknown, HashSet::new(), false),
    ] {
        let vcs = FakeVcs {
            is_sparse: Box::new(move |_| answer.ok_or(VcsError::Unavailable)),
            working_copy_root: Box::new(|root| Ok(root.to_path_buf())),
            tracked_entries: Box::new(move |_| {
                if entries_fail {
                    return Err(VcsError::Unavailable);
                }
                Ok(vec![TrackedEntry {
                    path: "outside.rs".into(),
                    kind: RevisionEntryKind::File,
                    state: WorkTreeState::LeftOut,
                }])
            }),
            ..FakeVcs::default()
        };
        let membership = read_sparse_membership(&vcs, Path::new("layer"));
        assert_eq!(membership.sparseness, expected, "{row}");
        assert_eq!(membership.left_out, paths, "{row}");
        assert_eq!(
            vcs.calls.borrow().iter().any(|(name, _)| *name == "tracked_entries"),
            reads_entries,
            "{row}"
        );
    }
}
