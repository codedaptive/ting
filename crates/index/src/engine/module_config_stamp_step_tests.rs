// codechi:test rit
//! Tests of `module_config_stamp_step`: nothing runs when disabled, a read error stops it, and a snapshot is written
//! only when it differs from the stored one or none is stored.

use super::module_config_stamp_step::module_config_stamp_step;
use ::store::StoreError;
use std::cell::{Cell, RefCell};

#[test]
fn zut_disabled_calls_nothing() {
    let reads = Cell::new(0);
    let snapshots = Cell::new(0);
    let writes = Cell::new(0);
    module_config_stamp_step(
        false,
        || {
            reads.set(reads.get() + 1);
            Ok(Some("old".into()))
        },
        |_| {
            snapshots.set(snapshots.get() + 1);
            "new".into()
        },
        |_| writes.set(writes.get() + 1),
    );
    assert_eq!(reads.get(), 0);
    assert_eq!(snapshots.get(), 0);
    assert_eq!(writes.get(), 0);
}

#[test]
fn zut_read_error_skips_snapshot_and_write() {
    let reads = Cell::new(0);
    let snapshots = Cell::new(0);
    let writes = Cell::new(0);
    module_config_stamp_step(
        true,
        || {
            reads.set(reads.get() + 1);
            Err(StoreError::NoIndex { path: "read-failure".into() })
        },
        |_| {
            snapshots.set(snapshots.get() + 1);
            "new".into()
        },
        |_| writes.set(writes.get() + 1),
    );
    assert_eq!(reads.get(), 1);
    assert_eq!(snapshots.get(), 0);
    assert_eq!(writes.get(), 0);
}

#[test]
fn zut_unmoved_snapshot_is_not_written() {
    let reads = Cell::new(0);
    let previous = RefCell::new(Vec::new());
    let writes = RefCell::new(Vec::new());
    module_config_stamp_step(
        true,
        || {
            reads.set(reads.get() + 1);
            Ok(Some("same".into()))
        },
        |prev| {
            previous.borrow_mut().push(prev.map(str::to_owned));
            "same".into()
        },
        |value| writes.borrow_mut().push(value.to_owned()),
    );
    assert_eq!(reads.get(), 1);
    assert_eq!(*previous.borrow(), vec![Some("same".to_owned())]);
    assert!(writes.borrow().is_empty());
}

#[test]
fn zut_moved_snapshot_is_written() {
    let reads = Cell::new(0);
    let previous = RefCell::new(Vec::new());
    let writes = RefCell::new(Vec::new());
    module_config_stamp_step(
        true,
        || {
            reads.set(reads.get() + 1);
            Ok(Some("old".into()))
        },
        |prev| {
            previous.borrow_mut().push(prev.map(str::to_owned));
            "new".into()
        },
        |value| writes.borrow_mut().push(value.to_owned()),
    );
    assert_eq!(reads.get(), 1);
    assert_eq!(*previous.borrow(), vec![Some("old".to_owned())]);
    assert_eq!(*writes.borrow(), vec!["new".to_owned()]);
}

#[test]
fn zut_nothing_stored_writes_snapshot() {
    let reads = Cell::new(0);
    let previous = RefCell::new(Vec::new());
    let writes = RefCell::new(Vec::new());
    module_config_stamp_step(
        true,
        || {
            reads.set(reads.get() + 1);
            Ok(None)
        },
        |prev| {
            previous.borrow_mut().push(prev.map(str::to_owned));
            "initial".into()
        },
        |value| writes.borrow_mut().push(value.to_owned()),
    );
    assert_eq!(reads.get(), 1);
    assert_eq!(*previous.borrow(), vec![None]);
    assert_eq!(*writes.borrow(), vec!["initial".to_owned()]);
}
