// codechi:test zit
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use super::engine_test_support::hand_store;
use super::sync_run::SyncRun;
use crate::IndexOptions;

#[test]
fn follows_the_flag_and_is_false_without_one() {
    let (_dir, store) = hand_store("sync-run-cancelled", &[], &[]);
    let options = IndexOptions::default();
    let flag = AtomicBool::new(false);
    let (root, started) = (Path::new("/r"), Instant::now());
    let run = SyncRun { root, store: &store, options: &options, indexed_at: 1, cancel: Some(&flag), started };
    assert!(!run.cancelled());
    flag.store(true, Ordering::SeqCst);
    assert!(run.cancelled());
    let free = SyncRun { cancel: None, ..run };
    assert!(!free.cancelled());
}
