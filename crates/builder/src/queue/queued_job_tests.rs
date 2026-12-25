// codechi:test zut
use super::{JobKind, QueuedJob};

#[test]
fn reads_legacy_cold_builds() {
    let row = r#"{"kind":"cold-build","root":"/a","size":"small"}"#;
    let job: QueuedJob = serde_json::from_str(row).unwrap();
    assert_eq!((job.kind, job.root.as_str()), (JobKind::ColdBuild, "/a"));
}

#[test]
fn a_graph_target_is_written_with_the_job_and_left_out_when_there_is_none() {
    let plain = super::queue_test_support::job("x", JobKind::Sync, "/a");
    let graph = super::queue_test_support::graph_job(
        "y",
        JobKind::PrepareGraph,
        super::queue_test_support::graph_target("/w", "main", "c1", Some("p")),
    );
    for (label, job, written_has_graph) in [("plain", plain, false), ("graph", graph, true)] {
        let written = serde_json::to_string(&job).unwrap();
        assert_eq!(written.contains("\"graph\""), written_has_graph, "{label}: {written}");
        let read: QueuedJob = serde_json::from_str(&written).unwrap();
        assert_eq!(read, QueuedJob { id: String::new(), ..job }, "{label}");
    }
    let legacy: QueuedJob = serde_json::from_str(r#"{"kind":"sync","root":"/a"}"#).unwrap();
    assert_eq!(legacy.graph, None);
}
