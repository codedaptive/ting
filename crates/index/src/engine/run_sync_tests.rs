// codechi:test zit

use super::engine_test_support::{built, put};
use crate::{IndexOptions, IndexPhase, NoSearchSink, sync_paths};
use std::sync::atomic::{AtomicBool, Ordering};
use watcher::ChangeSet;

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
