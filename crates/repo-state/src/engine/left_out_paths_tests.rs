// codechi:test zut
use std::collections::HashSet;
use std::path::Path;

use super::left_out_paths::left_out_paths;
use crate::fake_vcs::FakeVcs;
use ::vcs::WorkTreeState::{CheckedOut, LeftOut, Missing};
use ::vcs::{RevisionEntryKind, TrackedEntry, VcsError};

#[test]
fn left_out_paths_keeps_only_excluded_entries_under_the_index_root() {
    for (root, available, expected) in [
        ("repo", true, vec!["src/nested/a.rs", "src2/b.rs"]),
        ("repo", false, vec![]),
        ("repo/src", true, vec!["nested/a.rs"]),
        ("outside", true, vec![]),
    ] {
        let vcs = FakeVcs {
            working_copy_root: Box::new(|_| Ok("repo".into())),
            is_sparse: Box::new(|_| Ok(false)),
            tracked_entries: Box::new(move |_| {
                if !available {
                    return Err(VcsError::Unavailable);
                }
                Ok([
                    ("src/nested/a.rs", LeftOut),
                    ("src2/b.rs", LeftOut),
                    ("src/c.rs", CheckedOut),
                    ("src/d.rs", Missing),
                ]
                .into_iter()
                .map(|(path, state)| TrackedEntry {
                    path: path.into(),
                    kind: RevisionEntryKind::File,
                    state,
                })
                .collect())
            }),
            ..Default::default()
        };
        assert_eq!(
            left_out_paths(&vcs, Path::new(root)),
            expected.into_iter().map(String::from).collect::<HashSet<_>>(),
            "{root}, available={available}"
        );
    }
}

#[test]
fn left_out_paths_checks_patterns_only_for_dirty_checked_out_entries_in_sparse_folders() {
    for (row, sparse, dirty, excluded, expected) in [
        ("dirty outside", true, true, true, vec!["zone.rs"]),
        ("clean outside", true, false, true, vec![]),
        ("dirty inside", true, true, false, vec![]),
        ("whole folder", false, true, true, vec![]),
    ] {
        let vcs = FakeVcs {
            working_copy_root: Box::new(|_| Ok("repo".into())),
            is_sparse: Box::new(move |_| Ok(sparse)),
            dirty_paths: Box::new(move |_| Ok(if dirty { vec!["zone.rs".into()] } else { vec![] })),
            tracked_entries: Box::new(|_| {
                Ok(vec![TrackedEntry {
                    path: "inside/zone.rs".into(),
                    kind: RevisionEntryKind::File,
                    state: CheckedOut,
                }])
            }),
            sparse_leaves_out: Box::new(move |top, path| {
                assert!(sparse && dirty, "{row}");
                assert!(top.ends_with("repo"), "{row}");
                assert_eq!(path, "inside/zone.rs", "{row}");
                Ok(excluded)
            }),
            ..Default::default()
        };
        assert_eq!(
            left_out_paths(&vcs, Path::new("repo/inside")),
            expected.into_iter().map(String::from).collect::<HashSet<_>>(),
            "{row}"
        );
    }
}
