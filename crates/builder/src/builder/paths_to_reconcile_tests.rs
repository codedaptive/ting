// codechi:test zut
use std::path::Path;

use super::paths_to_reconcile::paths_to_reconcile;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};

#[test]
fn paths_to_reconcile_joins_uncommitted_and_recorded_paths_inside_the_sparse_set() {
    for (name, listed, sparse, want) in [
        ("whole folder", true, false, Some(vec!["edited.rs", "outside/left.rs", "recorded.rs"])),
        ("sparse folder", true, true, Some(vec!["edited.rs", "recorded.rs"])),
        ("no list", false, false, None),
    ] {
        let vcs = FakeVcs {
            dirty_paths: Box::new(move |_| {
                if listed { Ok(vec!["edited.rs".into(), "outside/left.rs".into()]) } else { Err(VcsError::Unavailable) }
            }),
            is_sparse: Box::new(move |_| Ok(sparse)),
            working_copy_root: Box::new(|_| Ok("repo".into())),
            tracked_entries: Box::new(|_| {
                Ok(vec![TrackedEntry {
                    path: "outside/left.rs".into(),
                    kind: RevisionEntryKind::File,
                    state: WorkTreeState::LeftOut,
                }])
            }),
            ..Default::default()
        };
        let got = paths_to_reconcile(&vcs, Path::new("repo"), vec!["recorded.rs".into()]);
        assert_eq!(got, want.map(|paths| paths.into_iter().map(String::from).collect()), "{name}");
    }
}
