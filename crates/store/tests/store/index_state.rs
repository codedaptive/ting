// codechi:test zit
//! An index's state over real files (server spec rules 52, 54 and 56): the write count a finished job raises and the
//! incomplete mark it clears, on an index and on an overlay; and `read_one_state`, which runs a read again while a
//! write commits on another connection, gives up after `STATE_READ_TRIES` tries, and names the state it read.

use std::cell::Cell;

use ::store::{
    IndexCompletion, IndexLayer, LayeredStore, StateRead, Store, StoreBatch, StoreError,
    STATE_READ_TRIES,
};

use crate::rows::{file, node};
use crate::temp_dir::TempDir;

/// A job's time, milliseconds since the epoch.
const AT: i64 = 1_700_000_000_000;

/// One finished job adding node `id` in file `<id>.rs`.
fn finish_adding(store: &Store, id: &str) -> Result<u64, StoreError> {
    let nodes = [node(id, id, &format!("{id}.rs"), 1)];
    let files = [file(&format!("{id}.rs"), id)];
    let batch = StoreBatch { nodes: &nodes, files: &files, ..StoreBatch::default() };
    store.begin_index_job(AT)?;
    Ok(store.finish_index_job(&batch, &[], AT)?.1)
}

#[test]
fn zit_an_index_written_before_the_rule_is_unrecorded_until_a_job_finishes() {
    let dir = TempDir::new("index-state-unrecorded");
    let store = Store::open_writer(&dir.index()).unwrap();
    let nodes = [node("old", "old", "old.rs", 1)];
    store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Unrecorded);
    assert_eq!(store.write_count().unwrap(), 0);
    finish_adding(&store, "a").unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), 1);
}

#[test]
fn zit_a_finished_job_clears_the_mark_and_raises_the_count_by_one() {
    let dir = TempDir::new("index-state-finish");
    let store = Store::open_writer(&dir.index()).unwrap();
    store.begin_index_job(AT).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    let (_, count) = store.finish_index_job(&StoreBatch::default(), &[], AT).unwrap();
    assert_eq!(count, 1);
    assert_eq!(store.completion().unwrap(), IndexCompletion::Complete);
    assert_eq!(store.write_count().unwrap(), 1);
    assert_eq!(finish_adding(&store, "b").unwrap(), 2);
    assert_eq!(store.write_count().unwrap(), 2);
}

#[test]
fn zit_a_job_cut_short_leaves_the_mark_and_the_count() {
    let dir = TempDir::new("index-state-cut-short");
    let store = Store::open_writer(&dir.index()).unwrap();
    finish_adding(&store, "a").unwrap();
    store.begin_index_job(AT).unwrap();
    let nodes = [node("b", "b", "b.rs", 1)];
    store.write_batch(&StoreBatch { nodes: &nodes, ..StoreBatch::default() }).unwrap();
    drop(store);
    let store = Store::open_writer(&dir.index()).unwrap();
    assert_eq!(store.completion().unwrap(), IndexCompletion::Incomplete);
    assert_eq!(store.write_count().unwrap(), 1);
}

#[test]
fn zit_the_overlay_count_moves_without_the_base_count() {
    let dir = TempDir::new("index-state-overlay-count");
    let base = Store::open_writer(&dir.index()).unwrap();
    finish_adding(&base, "a").unwrap();
    let layer = LayeredStore::create(&dir.join("overlay.db"), Box::new(base)).unwrap();
    layer.begin_index_job(AT).unwrap();
    layer.finish_index_job(&StoreBatch::default(), &[], AT).unwrap();
    assert_eq!(layer.write_count().unwrap(), 1);
    drop(layer);
    assert_eq!(Store::open_reader(&dir.index()).unwrap().write_count().unwrap(), 1);
}

fn overlay_over_one_job(label: &str) -> (TempDir, std::path::PathBuf) {
    let dir = TempDir::new(label);
    let base = Store::open_writer(&dir.index()).unwrap();
    finish_adding(&base, "base").unwrap();
    let overlay = dir.join("overlay.db");
    let layer = LayeredStore::create(&overlay, Box::new(base)).unwrap();
    for _ in 0..2 {
        layer.begin_index_job(AT).unwrap();
        layer.finish_index_job(&StoreBatch::default(), &[], AT).unwrap();
    }
    (dir, overlay)
}

#[test]
fn zit_layer_write_count_answers_an_overlay_whose_base_is_missing() {
    let (dir, overlay) = overlay_over_one_job("layer-write-count-base-missing");
    let base = dir.index();
    for suffix in ["", "-wal", "-shm"] {
        let file = std::path::PathBuf::from(format!("{}{suffix}", base.display()));
        if file.exists() {
            std::fs::remove_file(file).unwrap();
        }
    }
    assert!(!base.exists());
    let before = std::fs::read(&overlay).unwrap();
    assert_eq!(Store::layer_write_count(&overlay).unwrap(), 2);
    assert!(std::fs::read(&overlay).unwrap() == before, "the probe changed the overlay file");
}

#[test]
fn zit_layer_write_count_answers_an_overlay_whose_base_is_locked() {
    let (dir, overlay) = overlay_over_one_job("layer-write-count-base-locked");
    let lock = rusqlite::Connection::open(dir.index()).unwrap();
    lock.busy_timeout(std::time::Duration::ZERO).unwrap();
    lock.execute_batch("PRAGMA locking_mode=EXCLUSIVE; BEGIN EXCLUSIVE").unwrap();
    assert_eq!(Store::layer_write_count(&overlay).unwrap(), 2);
    lock.execute_batch("COMMIT").unwrap();
}

#[test]
fn zit_layer_write_count_answers_a_plain_index() {
    let dir = TempDir::new("layer-write-count-plain");
    let store = Store::open_writer(&dir.index()).unwrap();
    finish_adding(&store, "a").unwrap();
    finish_adding(&store, "b").unwrap();
    drop(store);
    assert_eq!(Store::layer_write_count(&dir.index()).unwrap(), 2);
}

#[test]
fn zit_read_one_state_reads_again_after_a_write_on_another_connection() {
    let dir = TempDir::new("index-state-bracket");
    let writer = Store::open_writer(&dir.index()).unwrap();
    finish_adding(&writer, "a").unwrap();
    let reader = Store::open_reader(&dir.index()).unwrap();
    let calls = Cell::new(0);
    let read = |store: &Store| -> Result<Option<String>, StoreError> {
        calls.set(calls.get() + 1);
        let seen = store.node_by_id("b")?.map(|found| found.id);
        if calls.get() == 1 {
            finish_adding(&writer, "b")?;
        }
        Ok(seen)
    };
    let StateRead::Read { value, states } = reader.read_one_state(read).unwrap() else {
        panic!("a write committed once must settle on the second try");
    };
    assert_eq!(value.as_deref(), Some("b"));
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].writes, 2);
    assert_eq!(states[0].completion, IndexCompletion::Complete);
    assert_eq!(states[0].layer, reader.layer_id());
    assert_eq!(calls.get(), 2);
    calls.set(0);
    let StateRead::Read { value, .. } =
        reader.read_one_state(|store: &Store| { calls.set(calls.get() + 1); store.write_count() }).unwrap()
    else {
        panic!("no write ran, so the read settles");
    };
    assert_eq!(value, 2);
    assert_eq!(calls.get(), 1);
}

#[test]
fn zit_read_one_state_gives_up_when_every_try_sees_a_write() {
    let dir = TempDir::new("index-state-unsettled");
    let writer = Store::open_writer(&dir.index()).unwrap();
    let reader = Store::open_reader(&dir.index()).unwrap();
    let calls = Cell::new(0);
    let read = |_: &Store| {
        calls.set(calls.get() + 1);
        finish_adding(&writer, &format!("n{}", calls.get()))
    };
    let StateRead::Unsettled { states } = reader.read_one_state(read).unwrap() else {
        panic!("a write on every try never settles");
    };
    assert_eq!(calls.get(), STATE_READ_TRIES);
    assert_eq!(states.len(), 1);
    assert_eq!(states[0].writes, 3);
}
