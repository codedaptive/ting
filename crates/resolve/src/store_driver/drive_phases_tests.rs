// codechi:test rit
//! `drive_phases`: prerequisites drain before other references, each phase restarts its cursor at 0, the batch size
//! is the limit (at least 1), each non-empty batch is delivered once, a batch with no last row id ends its phase, and
//! the first error stops the walk.

use super::drive_phases::drive_phases;
use ::shared::{EdgeKind, Language, UnresolvedReference};
use ::store::StoreError;
use std::collections::VecDeque;
use std::ops::ControlFlow;

fn reference(row_id: Option<i64>) -> UnresolvedReference {
    UnresolvedReference {
        from_node_id: "nobody".into(),
        reference_name: "name".into(),
        reference_kind: EdgeKind::Calls.into(),
        line: 1,
        column: 0,
        file_path: Some("a.ts".into()),
        language: Some(Language::Typescript),
        candidates: None,
        row_id,
        ..Default::default()
    }
}

fn batch(ids: &[Option<i64>]) -> Vec<UnresolvedReference> {
    ids.iter().copied().map(reference).collect()
}

fn row_ids(rows: &[UnresolvedReference]) -> Vec<Option<i64>> {
    rows.iter().map(|row| row.row_id).collect()
}

#[test]
fn drive_phases_drains_prerequisites_before_other_references() {
    let mut batches = VecDeque::from([
        batch(&[Some(3)]),
        batch(&[Some(7)]),
        vec![],
        batch(&[Some(20)]),
        vec![],
    ]);
    let mut calls = Vec::new();
    let result = drive_phases(
        4,
        &mut |after, limit, prereq| {
            calls.push((after, limit, prereq));
            Ok(batches.pop_front().expect("unexpected next call"))
        },
        &mut |_| Ok(ControlFlow::Continue(())),
    );
    assert!(matches!(result, Ok(ControlFlow::Continue(()))));
    assert_eq!(calls, [(0, 4, true), (3, 4, true), (7, 4, true), (0, 4, false), (20, 4, false)]);
}

#[test]
fn drive_phases_cursors_use_last_row_and_restart_for_each_phase() {
    let mut batches = VecDeque::from([
        batch(&[Some(3), Some(7)]),
        batch(&[Some(20)]),
        vec![],
        batch(&[Some(3), Some(20)]),
        vec![],
    ]);
    let mut calls = Vec::new();
    let result = drive_phases(
        2,
        &mut |after, _, prereq| {
            calls.push((after, prereq));
            Ok(batches.pop_front().expect("unexpected next call"))
        },
        &mut |_| Ok(ControlFlow::Continue(())),
    );
    assert!(matches!(result, Ok(ControlFlow::Continue(()))));
    assert_eq!(calls, [(0, true), (7, true), (20, true), (0, false), (20, false)]);
}

#[test]
fn drive_phases_uses_batch_size_as_limit_with_a_minimum_of_one() {
    for (size, expected) in [(5, 5), (0, 1)] {
        let mut calls = Vec::new();
        let result = drive_phases(
            size,
            &mut |after, limit, prereq| {
                calls.push((after, limit, prereq));
                Ok(vec![])
            },
            &mut |_| Ok(ControlFlow::Continue(())),
        );
        assert!(matches!(result, Ok(ControlFlow::Continue(()))));
        assert_eq!(calls, [(0, expected, true), (0, expected, false)]);
    }
}

#[test]
fn drive_phases_delivers_each_nonempty_batch_once_in_order() {
    let mut batches = VecDeque::from([
        batch(&[Some(3), Some(7)]),
        batch(&[Some(20)]),
        vec![],
        batch(&[Some(4), Some(8)]),
        vec![],
    ]);
    let mut delivered = Vec::new();
    let result = drive_phases(
        2,
        &mut |_, _, _| Ok(batches.pop_front().expect("unexpected next call")),
        &mut |rows| {
            delivered.push(row_ids(rows));
            Ok(ControlFlow::Continue(()))
        },
    );
    assert!(matches!(result, Ok(ControlFlow::Continue(()))));
    assert_eq!(delivered, [vec![Some(3), Some(7)], vec![Some(20)], vec![Some(4), Some(8)]]);
}

#[test]
fn drive_phases_skips_batch_with_missing_last_id_and_continues_next_phase() {
    let mut batches = VecDeque::from([
        batch(&[Some(3), None]),
        batch(&[Some(20)]),
        vec![],
    ]);
    let mut calls = Vec::new();
    let mut delivered = Vec::new();
    let result = drive_phases(
        2,
        &mut |after, limit, prereq| {
            calls.push((after, limit, prereq));
            Ok(batches.pop_front().expect("unexpected next call"))
        },
        &mut |rows| {
            delivered.push(row_ids(rows));
            Ok(ControlFlow::Continue(()))
        },
    );
    assert!(matches!(result, Ok(ControlFlow::Continue(()))));
    assert_eq!(calls, [(0, 2, true), (0, 2, false), (20, 2, false)]);
    assert_eq!(delivered, [vec![Some(20)]]);
}

#[test]
fn drive_phases_returns_next_error_after_delivering_earlier_batches() {
    let mut batches = VecDeque::from([
        Ok(batch(&[Some(3), Some(7)])),
        Ok(batch(&[Some(20)])),
        Err(StoreError::ReadOnly),
    ]);
    let mut calls = Vec::new();
    let mut delivered = Vec::new();
    let result = drive_phases(
        2,
        &mut |after, limit, prereq| {
            calls.push((after, limit, prereq));
            batches.pop_front().expect("unexpected next call")
        },
        &mut |rows| {
            delivered.push(row_ids(rows));
            Ok(ControlFlow::Continue(()))
        },
    );
    assert!(matches!(result, Err(StoreError::ReadOnly)));
    assert_eq!(calls, [(0, 2, true), (7, 2, true), (20, 2, true)]);
    assert_eq!(delivered, [vec![Some(3), Some(7)], vec![Some(20)]]);
}

#[test]
fn drive_phases_returns_each_error_without_fetching_again() {
    let mut calls = Vec::new();
    let mut delivered = Vec::new();
    let result = drive_phases(
        2,
        &mut |after, limit, prereq| {
            calls.push((after, limit, prereq));
            Ok(batch(&[Some(3), Some(7)]))
        },
        &mut |rows| {
            delivered.push(row_ids(rows));
            Err(StoreError::ReadOnly)
        },
    );
    assert!(matches!(result, Err(StoreError::ReadOnly)));
    assert_eq!(calls, [(0, 2, true)]);
    assert_eq!(delivered, [vec![Some(3), Some(7)]]);
}

#[test]
fn drive_phases_break_stops_before_the_next_read() {
    let mut calls = Vec::new();
    let mut delivered = Vec::new();
    let result = drive_phases(
        2,
        &mut |after, limit, prereq| {
            calls.push((after, limit, prereq));
            Ok(batch(&[Some(3), Some(7)]))
        },
        &mut |rows| {
            delivered.push(row_ids(rows));
            Ok(ControlFlow::Break(()))
        },
    );
    assert!(matches!(result, Ok(ControlFlow::Break(()))));
    assert_eq!(calls, [(0, 2, true)]);
    assert_eq!(delivered, [vec![Some(3), Some(7)]]);
}
