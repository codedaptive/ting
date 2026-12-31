// codechi:test zut
use std::collections::HashSet;
use std::path::Path;

use super::folder_sparseness::FolderSparseness::{Sparse, Unknown, Whole};
use super::read_sparse_membership::read_sparse_membership;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};

#[test]
fn read_sparse_membership_reads_entries_only_for_sparse_folders() {
    for (row, answer, top_fails, entries_fail, empty, expected, paths, reads_entries) in [
        ("whole", Some(false), false, false, false, Whole, HashSet::new(), false),
        ("sparse", Some(true), false, false, false, Sparse, HashSet::from(["outside.rs".to_owned()]), true),
        ("sparse, no left out entries", Some(true), false, false, true, Whole, HashSet::new(), true),
        ("sparse, entries unreadable", Some(true), false, true, false, Unknown, HashSet::new(), true),
        ("sparse, top unreadable", Some(true), true, false, false, Unknown, HashSet::new(), false),
        ("unknown", None, false, false, false, Unknown, HashSet::new(), false),
    ] {
        let vcs = FakeVcs {
            is_sparse: Box::new(move |_| answer.ok_or(VcsError::Unavailable)),
            dirty_paths: Box::new(|_| Ok(vec![])),
            working_copy_root: Box::new(move |root| {
                if top_fails {
                    return Err(VcsError::Failed("top failed".into()));
                }
                Ok(root.to_path_buf())
            }),
            tracked_entries: Box::new(move |_| {
                if entries_fail {
                    return Err(VcsError::Unavailable);
                }
                Ok(if empty {
                    vec![]
                } else {
                    vec![TrackedEntry {
                        path: "outside.rs".into(),
                        kind: RevisionEntryKind::File,
                        state: WorkTreeState::LeftOut,
                    }]
                })
            }),
            ..FakeVcs::default()
        };
        let membership = read_sparse_membership(&vcs, Path::new("layer"));
        assert_eq!(membership.count_sparseness(), expected, "{row}");
        assert_eq!(membership.left_out, paths, "{row}");
        assert_eq!(
            vcs.calls.borrow().iter().any(|(name, _)| *name == "tracked_entries"),
            reads_entries,
            "{row}"
        );
        if top_fails {
            assert_eq!(membership.holds("x"), None, "{row}");
        }
    }
}

#[test]
fn holds_checks_patterns_for_checked_out_entries() {
    for (row, other_left_out, outside, expected) in [
        ("outside patterns", true, Some(true), Some(false)),
        ("outside patterns, no skipped entries", false, Some(true), Some(false)),
        ("inside patterns", false, Some(false), Some(true)),
        ("no membership answer", false, None, None),
    ] {
        let vcs = FakeVcs {
            is_sparse: Box::new(|_| Ok(true)),
            dirty_paths: Box::new(|_| Ok(vec![])),
            working_copy_root: Box::new(|root| Ok(root.to_path_buf())),
            tracked_entries: Box::new(move |_| {
                let mut entries = vec![TrackedEntry {
                    path: "inside/zone.rs".into(),
                    kind: RevisionEntryKind::File,
                    state: WorkTreeState::CheckedOut,
                }];
                if other_left_out {
                    entries.push(TrackedEntry {
                        path: "inside/other.rs".into(),
                        kind: RevisionEntryKind::File,
                        state: WorkTreeState::LeftOut,
                    });
                }
                Ok(entries)
            }),
            ..FakeVcs::default()
        };
        let mut membership = read_sparse_membership(&vcs, Path::new("layer"));
        membership.sparse_leaves_out = Box::new(move |path| {
            assert_eq!(path, "inside/zone.rs");
            outside
        });
        assert_eq!(membership.holds("inside/zone.rs"), expected, "{row}");
    }
}
