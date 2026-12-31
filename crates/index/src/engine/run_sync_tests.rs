// codechi:test zit

use super::engine_test_support::{built, hand_store, put};
use super::job_mark::JobMark;
use super::run_sync::run_sync;
use super::sync_framework_names::sync_framework_names;
use super::sync_framework_names_tests::TopNotRead;
use super::sync_framework_names_with::sync_framework_names_with;
use super::sync_run::SyncRun;
use super::sync_scope::SyncScope;
use crate::{IndexOptions, IndexPhase, NoSearchSink, sync_paths, FRAMEWORKS_AT_INDEX_KEY};
use ::repo_state::engine::sync_candidate::SyncCandidate;
use ::store::StoreError;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;
use watcher::ChangeSet;

const NOT_READ: &str =
    "frameworks not read: sparse membership not read; extracted with the frameworks recorded at the last index";

#[test]
fn zit_a_sync_warns_of_frameworks_not_read_only_when_the_top_is_unread() {
    for (row, recorded, unread, warns) in [
        ("sync-warning-recorded", Some(r#"["react"]"#), true, Some(true)),
        ("sync-warning-missing", None, true, None),
        ("sync-warning-readable", Some(r#"["react"]"#), false, Some(false)),
    ] {
        let (root, store) = hand_store(row, &[], &[]);
        put(&root, "app.js", "export function a() {}\n");
        if let Some(value) = recorded {
            store.set_metadata(FRAMEWORKS_AT_INDEX_KEY, value, 1).unwrap();
        }
        let options = IndexOptions::default();
        let run = SyncRun { root: &root, store: &store, options: &options, indexed_at: 2, cancel: None, started: Instant::now() };
        let scope = SyncScope {
            candidates: vec![SyncCandidate {
                path: "app.js".to_string(),
                tracked_hash: None,
                tracked_stat: None,
                never_parsed: false,
                in_scope: true,
            }],
            files_checked: 1,
            scanned: None,
            full: false,
            not_indexed: None,
        };
        let mark = JobMark::open(&store, 2, false, None).unwrap();
        let answer = run_sync(&run, scope, mark, &mut NoSearchSink, &mut |_| {}, |run, scanned, added, extracting| {
            if unread {
                sync_framework_names_with(&TopNotRead, run, scanned, added, extracting)
            } else {
                sync_framework_names(run, scanned, added, extracting)
            }
        });
        match warns {
            Some(warns) => {
                let result = answer.unwrap();
                assert_eq!(result.added, ["app.js"], "{row}");
                assert_eq!(result.warnings.contains(&NOT_READ.to_string()), warns, "{row}: {:?}", result.warnings);
            }
            None => assert!(matches!(answer, Err(StoreError::Unreadable { .. })), "{row}: {answer:?}"),
        }
    }
}

#[test]
fn cancellation_during_resolution_marks_the_sync_cut_short() {
    let (root, store) = built("stop-resolution", &[("a.rs", "pub fn a() {}\n")]);
    put(&root, "a.rs", "pub fn a() { b(); }\nfn b() {}\n");
    let cancel = AtomicBool::new(false);
    let result = sync_paths(
        &root,
        &store,
        &ChangeSet { changed: vec!["a.rs".into()], ..ChangeSet::default() },
        &IndexOptions::default(),
        None,
        &mut NoSearchSink,
        &mut |progress| {
            if matches!(progress.phase, IndexPhase::Resolving) {
                cancel.store(true, Ordering::SeqCst);
            }
        },
        Some(&cancel),
    ).unwrap();
    assert_eq!((result.cancelled, result.success), (true, false));
    assert!(result.extraction.cancelled);
}
