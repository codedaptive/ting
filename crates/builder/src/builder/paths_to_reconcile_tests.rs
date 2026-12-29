// codechi:test zut
use std::path::Path;

use super::paths_to_reconcile::paths_to_reconcile;
use ::repo_state::git::fake_vcs::FakeVcs;
use ::repo_state::{RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};

#[test]
fn paths_to_reconcile_joins_uncommitted_and_recorded_paths_inside_the_sparse_set() {
    for (name, listed, sparse, top_readable, has_left_out, want) in [
        ("whole folder", true, Some(false), true, true, Some(vec!["edited.rs", "outside/left.rs", "recorded.rs"])),
        ("sparse folder", true, Some(true), true, true, Some(vec!["edited.rs", "recorded.rs"])),
        ("no list", false, Some(false), true, true, None),
        ("sparse folder with failed top", true, Some(true), false, true, None),
        ("unknown sparseness with failed top", true, None, false, true, None),
        ("sparse folder with readable top and nothing left out", true, Some(true), true, false, Some(vec!["edited.rs", "outside/left.rs", "recorded.rs"])),
        ("whole folder with failed top", true, Some(false), false, true, Some(vec!["edited.rs", "outside/left.rs", "recorded.rs"])),
    ] {
        let vcs = FakeVcs {
            dirty_paths: Box::new(move |_| {
                if listed { Ok(vec!["edited.rs".into(), "outside/left.rs".into()]) } else { Err(VcsError::Unavailable) }
            }),
            is_sparse: Box::new(move |_| sparse.ok_or(VcsError::Unavailable)),
            working_copy_root: Box::new(move |_| {
                if top_readable { Ok("repo".into()) } else { Err(VcsError::Failed("top failed".into())) }
            }),
            tracked_entries: Box::new(move |_| {
                Ok(if has_left_out {
                    vec![TrackedEntry {
                        path: "outside/left.rs".into(),
                        kind: RevisionEntryKind::File,
                        state: WorkTreeState::LeftOut,
                    }]
                } else {
                    vec![]
                })
            }),
            ..Default::default()
        };
        let got = paths_to_reconcile(&vcs, Path::new("repo"), vec!["recorded.rs".into()]);
        assert_eq!(got, want.map(|paths| paths.into_iter().map(String::from).collect()), "{name}");
    }
}
