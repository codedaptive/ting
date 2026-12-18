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
