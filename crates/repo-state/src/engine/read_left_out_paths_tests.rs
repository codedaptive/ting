// codechi:test zut
use std::collections::HashSet;
use std::path::Path;

use super::read_left_out_paths::read_left_out_paths;
use crate::fake_vcs::FakeVcs;
use ::vcs::{ConfigScope, ConfigSetting, RevisionEntryKind, TrackedEntry, VcsError, WorkTreeState};

#[test]
fn read_left_out_paths_reads_entries_only_under_a_known_top() {
    for (row, top, sparse, expected, reads) in [
        ("failed top", Err(VcsError::Failed("top failed".into())), Ok(false), None, false),
        ("no working copy", Err(VcsError::NotAWorkingCopy), Ok(false), Some(HashSet::new()), false),
        ("readable top", Ok("repo".into()), Ok(false), Some(HashSet::from(["outside.rs".to_owned()])), true),
        ("sparse read failed", Ok("repo".into()), Err(VcsError::Failed("sparse failed".into())), None, true),
        ("plain folder", Ok("repo".into()), Err(VcsError::NotAWorkingCopy), Some(HashSet::from(["outside.rs".to_owned()])), true),
    ] {
        let vcs = FakeVcs {
            working_copy_root: Box::new(move |_| top.clone()),
            is_sparse: Box::new(move |_| sparse.clone()),
            tracked_entries: Box::new(|_| {
                Ok(vec![TrackedEntry {
                    path: "outside.rs".into(),
                    kind: RevisionEntryKind::File,
                    state: WorkTreeState::LeftOut,
                }])
            }),
            ..Default::default()
        };
        assert_eq!(read_left_out_paths(&vcs, Path::new("repo")), expected, "{row}");
        assert_eq!(
            vcs.calls.borrow().iter().any(|(name, _)| {
                ["is_sparse", "dirty_paths", "tracked_entries", "sparse_leaves_out"].contains(name)
            }),
            reads,
            "{row}"
        );
    }

    for (row, config, expected) in [
        ("covering checkout", Some("true"), HashSet::from(["outside.rs".to_owned()])),
        ("disabled with leftover patterns", Some("false"), HashSet::new()),
        ("plain checkout", None, HashSet::new()),
    ] {
        let vcs = FakeVcs {
            working_copy_root: Box::new(|_| Ok("repo".into())),
            is_sparse: Box::new(|_| Ok(false)),
            config_origin: Box::new(move |_, _| Ok(config.map(|value| ConfigSetting {
                value: value.into(),
                scope: ConfigScope::Local,
                origin: "/repo/.git/config".into(),
            }))),
            tracked_entries: Box::new(|_| Ok(vec![TrackedEntry {
                path: "outside.rs".into(),
                kind: RevisionEntryKind::File,
                state: WorkTreeState::CheckedOut,
            }])),
            dirty_paths: Box::new(|_| Ok(vec!["outside.rs".into()])),
            sparse_leaves_out: Box::new(|_, path| Ok(path == "outside.rs")),
            ..Default::default()
        };
        assert_eq!(read_left_out_paths(&vcs, Path::new("repo")), Some(expected), "{row}");
    }

    for row in ["tracked entries", "dirty paths", "sparse leaves out", "config"] {
        let vcs = FakeVcs {
            working_copy_root: Box::new(|_| Ok("repo".into())),
            is_sparse: Box::new(move |_| Ok(row != "config")),
            config_origin: Box::new(|_, _| Err(VcsError::Failed("config failed".into()))),
            tracked_entries: Box::new(move |_| {
                if row == "tracked entries" {
                    Err(VcsError::Failed("tracked entries failed".into()))
                } else {
                    Ok(vec![TrackedEntry {
                        path: "outside.rs".into(),
                        kind: RevisionEntryKind::File,
                        state: WorkTreeState::CheckedOut,
                    }])
                }
            }),
            dirty_paths: Box::new(move |_| {
                if row == "dirty paths" {
                    Err(VcsError::Failed("dirty paths failed".into()))
                } else {
                    Ok(vec!["outside.rs".into()])
                }
            }),
            sparse_leaves_out: Box::new(|_, _| Err(VcsError::Failed("sparse check failed".into()))),
            ..Default::default()
        };
        assert_eq!(read_left_out_paths(&vcs, Path::new("repo")), None, "{row}");
        if row == "config" {
            assert_eq!(
                vcs.calls.borrow().iter().map(|(name, _)| *name).collect::<Vec<_>>(),
                vec!["working_copy_root", "is_sparse", "config_origin"],
                "{row}"
            );
        }
    }
}
