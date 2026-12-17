// codechi:test zit
use queuekit::HLC;

use super::kit_job::kit_job;
use super::queue_test_support::job;
use super::{JobKind, MAINTENANCE_ROOT};

#[test]
fn a_job_is_its_id_the_builder_stream_the_stamp_and_its_json() {
    let mut watch = job("0123", JobKind::WatchSync, "/r");
    watch.paths = vec!["src/a.rs".into()];
    watch.attempt = 2;
    let stamp = HLC { physical_time: 7, logical_count: 3, node_id: 1 };
    let row = kit_job(&watch, stamp).unwrap();
    assert_eq!(row.id.0, "0123");
    assert_eq!(row.stream_id.0, "ccting-builder");
    assert_eq!((row.submitted_at.physical_time, row.submitted_at.logical_count), (7, 3));
    let payload: serde_json::Value = serde_json::from_slice(&row.payload).unwrap();
    assert_eq!(
        payload,
        serde_json::json!({"kind": "watch-sync", "root": "/r", "paths": ["src/a.rs"], "attempt": 2, "not_before_ms": 0})
    );
    assert!(payload.get("id").is_none(), "the id is the row's, not the payload's");
}

#[test]
fn the_kit_priority_labels_the_class() {
    let stamp = || HLC { physical_time: 1, logical_count: 0, node_id: 1 };
    let sync = kit_job(&job("a", JobKind::Sync, "/r"), stamp()).unwrap().priority;
    let cold = kit_job(&job("b", JobKind::ColdBuild, "/r"), stamp()).unwrap().priority;
    assert!(sync < cold, "lower is first in QueueKit's spec");
}

#[test]
fn a_maintenance_job_is_labelled_priority_ninety() {
    let stamp = || HLC { physical_time: 1, logical_count: 0, node_id: 1 };
    for kind in [
        JobKind::MaintainCleanUp,
        JobKind::MaintainTruncateWal,
        JobKind::MaintainRemoveGone,
        JobKind::MaintainPins,
    ] {
        assert_eq!(kit_job(&job("m", kind, MAINTENANCE_ROOT), stamp()).unwrap().priority, 90, "{kind:?}");
    }
    let cold = kit_job(&job("b", JobKind::ColdBuild, "/r"), stamp()).unwrap().priority;
    assert!(cold < 90, "maintenance is labelled after the COLD class");
}
