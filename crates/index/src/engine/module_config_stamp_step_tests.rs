// codechi:test rit
//! Tests of `module_config_stamp_step`: nothing runs without the step's snapshot, a read error stops it, the finish
//! resolves the step's own snapshot once and takes none of its own, and the result is written only when it differs
//! from the stored one or none is stored.

use super::module_config_stamp_step::module_config_stamp_step;
use ::store::StoreError;
use std::cell::{Cell, RefCell};

const STEP_SNAPSHOT: &str = r#"{"Cargo.toml":"from-the-step"}"#;

#[test]
fn zut_disabled_calls_nothing() {
    let reads = Cell::new(0);
    let snapshots = Cell::new(0);
    let writes = Cell::new(0);
    module_config_stamp_step(
        None,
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
        Some(STEP_SNAPSHOT),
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
    let resolved = RefCell::new(Vec::new());
    let writes = RefCell::new(Vec::new());
    module_config_stamp_step(
        Some(STEP_SNAPSHOT),
        || {
            reads.set(reads.get() + 1);
            Ok(Some("same".into()))
        },
        |base| {
            resolved.borrow_mut().push(base.to_owned());
            "same".into()
        },
        |value| writes.borrow_mut().push(value.to_owned()),
    );
    assert_eq!(reads.get(), 1);
    assert_eq!(*resolved.borrow(), vec![STEP_SNAPSHOT.to_owned()]);
    assert!(writes.borrow().is_empty());
}

#[test]
fn zut_moved_snapshot_is_written() {
    let reads = Cell::new(0);
    let resolved = RefCell::new(Vec::new());
    let writes = RefCell::new(Vec::new());
    module_config_stamp_step(
        Some(STEP_SNAPSHOT),
        || {
            reads.set(reads.get() + 1);
            Ok(Some("old".into()))
        },
        |base| {
            resolved.borrow_mut().push(base.to_owned());
            "new".into()
        },
        |value| writes.borrow_mut().push(value.to_owned()),
    );
    assert_eq!(reads.get(), 1);
    assert_eq!(*resolved.borrow(), vec![STEP_SNAPSHOT.to_owned()], "the step's snapshot, resolved once");
    assert_eq!(*writes.borrow(), vec!["new".to_owned()]);
}

#[test]
fn zut_nothing_stored_writes_snapshot() {
    let reads = Cell::new(0);
    let resolved = RefCell::new(Vec::new());
    let writes = RefCell::new(Vec::new());
    module_config_stamp_step(
        Some(STEP_SNAPSHOT),
        || {
            reads.set(reads.get() + 1);
            Ok(None)
        },
        |base| {
            resolved.borrow_mut().push(base.to_owned());
            "initial".into()
        },
        |value| writes.borrow_mut().push(value.to_owned()),
    );
    assert_eq!(reads.get(), 1);
    assert_eq!(*resolved.borrow(), vec![STEP_SNAPSHOT.to_owned()]);
    assert_eq!(*writes.borrow(), vec!["initial".to_owned()]);
}
